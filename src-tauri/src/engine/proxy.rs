use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProxyProgress {
    pub asset_id: String,
    pub progress: f64, // 0.0 to 1.0
    pub completed: bool,
    pub proxy_path: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ProxyConfig {
    pub target_height: u32,
    pub crf: u32,
    pub intra_only: bool,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            target_height: 540,
            crf: 22,
            intra_only: true, // -g 1: Every frame is an I-frame for instant random seeks
        }
    }
}

pub struct ProxyGenerator {
    cache_dir: PathBuf,
    config: ProxyConfig,
}

impl Default for ProxyGenerator {
    fn default() -> Self {
        let cache_dir = std::env::temp_dir().join("spacebar").join("proxies");
        let _ = std::fs::create_dir_all(&cache_dir);
        Self {
            cache_dir,
            config: ProxyConfig::default(),
        }
    }
}

impl ProxyGenerator {
    pub fn new(cache_dir: PathBuf, config: ProxyConfig) -> Self {
        let _ = std::fs::create_dir_all(&cache_dir);
        Self { cache_dir, config }
    }

    pub fn get_proxy_path(&self, asset_id: &str) -> PathBuf {
        self.cache_dir.join(format!("{}_proxy_540p.mp4", asset_id))
    }

    /// Synchronously or sequentially generates an intra-frame proxy file, invoking a progress callback.
    pub fn generate_proxy<F>(
        &self,
        asset_id: &str,
        source_path: &str,
        duration_seconds: f64,
        mut progress_cb: F,
    ) -> Result<String, String>
    where
        F: FnMut(ProxyProgress) + Send + 'static,
    {
        let source = Path::new(source_path);
        if !source.exists() {
            let err = format!("Source media does not exist: {}", source_path);
            progress_cb(ProxyProgress {
                asset_id: asset_id.to_string(),
                progress: 0.0,
                completed: false,
                proxy_path: None,
                error: Some(err.clone()),
            });
            return Err(err);
        }

        let out_path = self.get_proxy_path(asset_id);
        let out_path_str = out_path.to_string_lossy().to_string();

        let total_us = (duration_seconds.max(0.1) * 1_000_000.0) as u64;

        let scale_filter = format!("scale=-2:min(ih\\,{})", self.config.target_height);
        let mut args = vec![
            "-y".to_string(),
            "-i".to_string(),
            source_path.to_string(),
            "-vf".to_string(),
            scale_filter,
            "-c:v".to_string(),
            "libx264".to_string(),
            "-preset".to_string(),
            "ultrafast".to_string(),
            "-tune".to_string(),
            "fastdecode".to_string(),
        ];

        if self.config.intra_only {
            args.extend([
                "-g".to_string(),
                "1".to_string(),
                "-keyint_min".to_string(),
                "1".to_string(),
            ]);
        }

        args.extend([
            "-crf".to_string(),
            self.config.crf.to_string(),
            "-c:a".to_string(),
            "aac".to_string(),
            "-b:a".to_string(),
            "128k".to_string(),
            "-progress".to_string(),
            "pipe:1".to_string(),
            out_path_str.clone(),
        ]);

        let mut child = Command::new("ffmpeg")
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn ffmpeg: {}", e))?;

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().flatten() {
                if line.starts_with("out_time_us=") {
                    if let Ok(us) = line["out_time_us=".len()..].trim().parse::<u64>() {
                        let prog = (us as f64 / total_us as f64).clamp(0.0, 0.99);
                        progress_cb(ProxyProgress {
                            asset_id: asset_id.to_string(),
                            progress: prog,
                            completed: false,
                            proxy_path: None,
                            error: None,
                        });
                    }
                } else if line.starts_with("progress=end") {
                    break;
                }
            }
        }

        let status = child
            .wait()
            .map_err(|e| format!("Failed waiting for ffmpeg: {}", e))?;

        if !status.success() {
            let err = format!("ffmpeg proxy generation failed with status {}", status);
            progress_cb(ProxyProgress {
                asset_id: asset_id.to_string(),
                progress: 0.0,
                completed: false,
                proxy_path: None,
                error: Some(err.clone()),
            });
            return Err(err);
        }

        progress_cb(ProxyProgress {
            asset_id: asset_id.to_string(),
            progress: 1.0,
            completed: true,
            proxy_path: Some(out_path_str.clone()),
            error: None,
        });

        Ok(out_path_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn test_proxy_generation() {
        let sample = "../samples/test_video.mp4";
        if Path::new(sample).exists() {
            let temp_dir = std::env::temp_dir().join("spacebar_test_proxies");
            let generator = ProxyGenerator::new(temp_dir.clone(), ProxyConfig::default());
            let progress_reports = Arc::new(Mutex::new(Vec::new()));
            let pr_clone = progress_reports.clone();

            let res = generator.generate_proxy("test-asset-01", sample, 5.0, move |p| {
                pr_clone.lock().unwrap().push(p);
            });

            assert!(res.is_ok(), "Proxy generation failed: {:?}", res);
            let proxy_path = res.unwrap();
            assert!(Path::new(&proxy_path).exists(), "Proxy file does not exist");

            let reports = progress_reports.lock().unwrap();
            assert!(!reports.is_empty(), "Should have received progress reports");
            let last = reports.last().unwrap();
            assert!(last.completed, "Last progress report should be completed");
            assert_eq!(last.progress, 1.0);

            // Clean up
            let _ = std::fs::remove_file(proxy_path);
            let _ = std::fs::remove_dir_all(temp_dir);
        }
    }
}
