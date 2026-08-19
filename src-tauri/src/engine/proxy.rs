use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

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

pub type ProxyProgressCallback = Box<dyn Fn(ProxyProgress) + Send + 'static>;
pub type ProxyCompletionCallback = Box<dyn FnOnce(Result<String, String>) + Send + 'static>;

struct ProxyJob {
    pub asset_id: String,
    pub source_path: String,
    pub duration_seconds: f64,
    pub progress_cb: Option<ProxyProgressCallback>,
    pub completion_cb: Option<ProxyCompletionCallback>,
}

#[derive(Clone)]
pub struct ProxyGenerator {
    cache_dir: PathBuf,
    config: ProxyConfig,
    sender: Sender<ProxyJob>,
    active_or_queued_ids: Arc<Mutex<HashSet<String>>>,
}

impl Default for ProxyGenerator {
    fn default() -> Self {
        let cache_dir = std::env::temp_dir().join("spacebar").join("proxies");
        Self::new(cache_dir, ProxyConfig::default())
    }
}

impl ProxyGenerator {
    pub fn new(cache_dir: PathBuf, config: ProxyConfig) -> Self {
        let _ = std::fs::create_dir_all(&cache_dir);
        let (sender, receiver) = channel::<ProxyJob>();
        let active_or_queued_ids = Arc::new(Mutex::new(HashSet::new()));

        let worker_cache_dir = cache_dir.clone();
        let worker_config = config.clone();
        let worker_active_ids = active_or_queued_ids.clone();

        std::thread::Builder::new()
            .name("proxy-worker-queue".to_string())
            .spawn(move || {
                while let Ok(job) = receiver.recv() {
                    let asset_id = job.asset_id;
                    let source_path = job.source_path;
                    let duration = job.duration_seconds;
                    let progress_cb = job.progress_cb;
                    let completion_cb = job.completion_cb;

                    let res = Self::run_ffmpeg_proxy(
                        &worker_cache_dir,
                        &worker_config,
                        &asset_id,
                        &source_path,
                        duration,
                        |prog| {
                            if let Some(cb) = &progress_cb {
                                cb(prog);
                            }
                        },
                    );

                    let mut ids = match worker_active_ids.lock() {
                        Ok(guard) => guard,
                        Err(poisoned) => poisoned.into_inner(),
                    };
                    ids.remove(&asset_id);
                    drop(ids);

                    if let Some(cb) = completion_cb {
                        cb(res);
                    }
                }
            })
            .expect("Failed to spawn proxy queue worker thread");

        Self {
            cache_dir,
            config,
            sender,
            active_or_queued_ids,
        }
    }

    pub fn get_proxy_path(&self, asset_id: &str) -> PathBuf {
        self.cache_dir.join(format!("{}_proxy_540p.mp4", asset_id))
    }

    /// Enqueues an asset for proxy generation. Jobs are processed sequentially one after another
    /// in the background to prevent CPU overload when importing multiple clips at once.
    pub fn enqueue_proxy<P, C>(
        &self,
        asset_id: &str,
        source_path: &str,
        duration_seconds: f64,
        progress_cb: P,
        completion_cb: C,
    ) -> bool
    where
        P: Fn(ProxyProgress) + Send + 'static,
        C: FnOnce(Result<String, String>) + Send + 'static,
    {
        let mut ids = match self.active_or_queued_ids.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };

        if ids.contains(asset_id) {
            return false; // Already queued or currently generating
        }

        ids.insert(asset_id.to_string());
        drop(ids);

        // Emit initial progress event to mark asset as queued/generating
        progress_cb(ProxyProgress {
            asset_id: asset_id.to_string(),
            progress: 0.0,
            completed: false,
            proxy_path: None,
            error: None,
        });

        let job = ProxyJob {
            asset_id: asset_id.to_string(),
            source_path: source_path.to_string(),
            duration_seconds,
            progress_cb: Some(Box::new(progress_cb)),
            completion_cb: Some(Box::new(completion_cb)),
        };

        if let Err(e) = self.sender.send(job) {
            eprintln!("Failed to send proxy job to queue: {}", e);
            if let Ok(mut ids) = self.active_or_queued_ids.lock() {
                ids.remove(asset_id);
            }
            return false;
        }

        true
    }

    /// Returns whether the specified asset is currently queued or being processed.
    pub fn is_queued_or_active(&self, asset_id: &str) -> bool {
        self.active_or_queued_ids
            .lock()
            .map(|ids| ids.contains(asset_id))
            .unwrap_or(false)
    }

    /// Returns the number of currently active and queued proxy jobs.
    pub fn queue_len(&self) -> usize {
        self.active_or_queued_ids
            .lock()
            .map(|ids| ids.len())
            .unwrap_or(0)
    }

    /// Synchronously generates an intra-frame proxy file, invoking a progress callback.
    pub fn generate_proxy<F>(
        &self,
        asset_id: &str,
        source_path: &str,
        duration_seconds: f64,
        progress_cb: F,
    ) -> Result<String, String>
    where
        F: FnMut(ProxyProgress),
    {
        Self::run_ffmpeg_proxy(
            &self.cache_dir,
            &self.config,
            asset_id,
            source_path,
            duration_seconds,
            progress_cb,
        )
    }

    fn run_ffmpeg_proxy<F>(
        cache_dir: &Path,
        config: &ProxyConfig,
        asset_id: &str,
        source_path: &str,
        duration_seconds: f64,
        mut progress_cb: F,
    ) -> Result<String, String>
    where
        F: FnMut(ProxyProgress),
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

        let out_path = cache_dir.join(format!("{}_proxy_540p.mp4", asset_id));
        let out_path_str = out_path.to_string_lossy().to_string();

        let total_us = (duration_seconds.max(0.1) * 1_000_000.0) as u64;

        let scale_filter = format!("scale=-2:min(ih\\,{})", config.target_height);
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

        if config.intra_only {
            args.extend([
                "-g".to_string(),
                "1".to_string(),
                "-keyint_min".to_string(),
                "1".to_string(),
            ]);
        }

        args.extend([
            "-crf".to_string(),
            config.crf.to_string(),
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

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

    #[test]
    fn test_sequential_proxy_queue_processing() {
        let sample = "../samples/test_video.mp4";
        if Path::new(sample).exists() {
            let temp_dir = std::env::temp_dir().join("spacebar_test_queue_proxies");
            let generator = ProxyGenerator::new(temp_dir.clone(), ProxyConfig::default());

            let concurrent_count = Arc::new(AtomicUsize::new(0));
            let max_concurrency = Arc::new(AtomicUsize::new(0));
            let completed_jobs = Arc::new(Mutex::new(Vec::new()));

            let num_clips = 3;
            for i in 0..num_clips {
                let asset_id = format!("queue_test_asset_{}", i);
                let target_asset_id = asset_id.clone();
                let cc = concurrent_count.clone();
                let mc = max_concurrency.clone();
                let cj = completed_jobs.clone();

                let enqueued = generator.enqueue_proxy(
                    &asset_id,
                    sample,
                    2.0,
                    {
                        let cc = cc.clone();
                        let mc = mc.clone();
                        move |_prog| {
                            let current = cc.fetch_add(1, Ordering::SeqCst);
                            let _ = mc.fetch_max(current, Ordering::SeqCst);
                            cc.fetch_sub(1, Ordering::SeqCst);
                        }
                    },
                    move |res| {
                        if let Ok(path) = res {
                            cj.lock().unwrap().push((target_asset_id, path));
                        }
                    },
                );

                assert!(enqueued, "Asset {} should be enqueued", i);
            }

            // Wait for all 3 proxy jobs to complete sequentially
            let start = std::time::Instant::now();
            while completed_jobs.lock().unwrap().len() < num_clips && start.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(50));
            }

            let completed = completed_jobs.lock().unwrap();
            assert_eq!(completed.len(), num_clips, "All 3 queued proxies must complete");

            for (asset_id, path) in completed.iter() {
                assert!(Path::new(path).exists(), "Proxy file for {} must exist", asset_id);
                let _ = std::fs::remove_file(path);
            }

            let _ = std::fs::remove_dir_all(temp_dir);
        }
    }

    #[test]
    fn test_proxy_queue_deduplication() {
        let temp_dir = std::env::temp_dir().join("spacebar_test_dedup");
        let generator = ProxyGenerator::new(temp_dir.clone(), ProxyConfig::default());

        let sample = "../samples/test_video.mp4";
        let asset_id = "duplicate_asset_id";

        let first = generator.enqueue_proxy(asset_id, sample, 5.0, |_| {}, |_| {});
        assert!(first, "First enqueue should succeed");

        let second = generator.enqueue_proxy(asset_id, sample, 5.0, |_| {}, |_| {});
        assert!(!second, "Duplicate enqueue for same asset_id must be rejected");

        let _ = std::fs::remove_dir_all(temp_dir);
    }

    #[test]
    fn test_proxy_queue_resilience_on_invalid_file() {
        let temp_dir = std::env::temp_dir().join("spacebar_test_error_resilience");
        let generator = ProxyGenerator::new(temp_dir.clone(), ProxyConfig::default());

        let err_reported = Arc::new(AtomicUsize::new(0));
        let err_clone = err_reported.clone();

        // Enqueue invalid file path
        generator.enqueue_proxy(
            "invalid_asset",
            "/non/existent/file.mp4",
            5.0,
            move |prog| {
                if prog.error.is_some() {
                    err_clone.fetch_add(1, Ordering::SeqCst);
                }
            },
            |_| {},
        );

        // Wait a moment for worker to process invalid file
        let start = std::time::Instant::now();
        while err_reported.load(Ordering::SeqCst) == 0 && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }

        assert!(err_reported.load(Ordering::SeqCst) > 0, "Error progress should be emitted for invalid file");
        assert_eq!(generator.queue_len(), 0, "Queue should be empty after processing");

        let _ = std::fs::remove_dir_all(temp_dir);
    }
}
