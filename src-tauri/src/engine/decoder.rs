use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoStreamInfo {
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub pix_fmt: String,
    pub rotation: i32,
    pub bit_rate: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioStreamInfo {
    pub codec: String,
    pub sample_rate: u32,
    pub channels: u32,
    pub bit_rate: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaMetadata {
    pub file_path: String,
    pub file_name: String,
    pub format_name: String,
    pub duration_seconds: f64,
    pub duration_frames: i64,
    pub video: Option<VideoStreamInfo>,
    pub audio: Option<AudioStreamInfo>,
    pub has_video: bool,
    pub has_audio: bool,
}

// Structures for deserializing ffprobe JSON output
#[derive(Deserialize, Debug)]
struct FFprobeOutput {
    streams: Option<Vec<FFprobeStream>>,
    format: Option<FFprobeFormat>,
}

#[derive(Deserialize, Debug)]
struct FFprobeSideData {
    rotation: Option<i32>,
}

#[derive(Deserialize, Debug)]
struct FFprobeStream {
    codec_name: Option<String>,
    codec_type: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    r_frame_rate: Option<String>,
    avg_frame_rate: Option<String>,
    pix_fmt: Option<String>,
    duration: Option<String>,
    bit_rate: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u32>,
    tags: Option<serde_json::Value>,
    side_data_list: Option<Vec<FFprobeSideData>>,
}

#[allow(dead_code)]
#[derive(Deserialize, Debug)]
struct FFprobeFormat {
    format_name: Option<String>,
    duration: Option<String>,
    size: Option<String>,
    bit_rate: Option<String>,
}

fn parse_fractional_fps(rate: &str) -> Option<f64> {
    let parts: Vec<&str> = rate.split('/').collect();
    if parts.len() == 2 {
        let num: f64 = parts[0].parse().ok()?;
        let den: f64 = parts[1].parse().ok()?;
        if den > 0.0 {
            return Some(num / den);
        }
    } else if let Ok(val) = rate.parse::<f64>() {
        if val > 0.0 {
            return Some(val);
        }
    }
    None
}

/// Probes a media file using ffprobe and extracts comprehensive container, video, and audio metadata.
pub fn probe_media_file(file_path: &str) -> Result<MediaMetadata, String> {
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            file_path,
        ])
        .output()
        .map_err(|e| format!("Failed to execute ffprobe: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "ffprobe exited with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let probe_json: FFprobeOutput = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Failed to parse ffprobe json output: {}", e))?;

    let format_name = probe_json
        .format
        .as_ref()
        .and_then(|f| f.format_name.clone())
        .unwrap_or_else(|| "unknown".to_string());

    let mut duration_seconds: f64 = probe_json
        .format
        .as_ref()
        .and_then(|f| f.duration.as_ref())
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(0.0);

    let mut video_info: Option<VideoStreamInfo> = None;
    let mut audio_info: Option<AudioStreamInfo> = None;

    if let Some(streams) = probe_json.streams {
        for stream in streams {
            match stream.codec_type.as_deref() {
                Some("video") if video_info.is_none() => {
                    let codec = stream.codec_name.unwrap_or_else(|| "unknown".to_string());
                    let width = stream.width.unwrap_or(0);
                    let height = stream.height.unwrap_or(0);
                    let pix_fmt = stream.pix_fmt.unwrap_or_else(|| "unknown".to_string());

                    let fps = stream
                        .r_frame_rate
                        .as_deref()
                        .and_then(parse_fractional_fps)
                        .or_else(|| {
                            stream
                                .avg_frame_rate
                                .as_deref()
                                .and_then(parse_fractional_fps)
                        })
                        .unwrap_or(30.0);

                    // Extract rotation if present
                    let mut rotation = 0;
                    if let Some(side_data) = stream.side_data_list {
                        for sd in side_data {
                            if let Some(r) = sd.rotation {
                                rotation = r;
                                break;
                            }
                        }
                    }
                    if rotation == 0 {
                        if let Some(tags) = stream.tags {
                            if let Some(r_str) = tags.get("rotate").and_then(|v| v.as_str()) {
                                if let Ok(r) = r_str.parse::<i32>() {
                                    rotation = r;
                                }
                            }
                        }
                    }

                    let bit_rate = stream
                        .bit_rate
                        .as_ref()
                        .and_then(|b| b.parse::<u64>().ok());

                    if duration_seconds <= 0.0 {
                        if let Some(d) = stream
                            .duration
                            .as_ref()
                            .and_then(|d| d.parse::<f64>().ok())
                        {
                            duration_seconds = d;
                        }
                    }

                    video_info = Some(VideoStreamInfo {
                        codec,
                        width,
                        height,
                        fps,
                        pix_fmt,
                        rotation,
                        bit_rate,
                    });
                }
                Some("audio") if audio_info.is_none() => {
                    let codec = stream.codec_name.unwrap_or_else(|| "unknown".to_string());
                    let sample_rate = stream
                        .sample_rate
                        .as_ref()
                        .and_then(|sr| sr.parse::<u32>().ok())
                        .unwrap_or(44100);
                    let channels = stream.channels.unwrap_or(2);
                    let bit_rate = stream
                        .bit_rate
                        .as_ref()
                        .and_then(|b| b.parse::<u64>().ok());

                    if duration_seconds <= 0.0 {
                        if let Some(d) = stream
                            .duration
                            .as_ref()
                            .and_then(|d| d.parse::<f64>().ok())
                        {
                            duration_seconds = d;
                        }
                    }

                    audio_info = Some(AudioStreamInfo {
                        codec,
                        sample_rate,
                        channels,
                        bit_rate,
                    });
                }
                _ => {}
            }
        }
    }

    let default_fps = video_info.as_ref().map(|v| v.fps).unwrap_or(30.0);
    let duration_frames = (duration_seconds * default_fps).round() as i64;
    let has_video = video_info.is_some();
    let has_audio = audio_info.is_some();

    Ok(MediaMetadata {
        file_path: file_path.to_string(),
        file_name,
        format_name,
        duration_seconds,
        duration_frames,
        video: video_info,
        audio: audio_info,
        has_video,
        has_audio,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawFrameData {
    pub width: u32,
    pub height: u32,
    pub frame_idx: i64,
    pub pts_seconds: f64,
    #[serde(skip_serializing)]
    pub rgba_data: Vec<u8>,
}

#[derive(Debug, Default)]
pub struct VideoDecoder;

impl VideoDecoder {
    pub fn new() -> Self {
        Self
    }

    /// Decodes a single video frame at the specified target time (in seconds) to raw RGBA8888 pixels.
    /// Uses fast seek (`-ss` before `-i`) and extracts 1 video frame resized to target dimensions if requested.
    pub fn decode_frame_at(
        &self,
        file_path: &str,
        time_seconds: f64,
        target_width: Option<u32>,
        target_height: Option<u32>,
    ) -> Result<RawFrameData, String> {
        let path = Path::new(file_path);
        if !path.exists() {
            return Err(format!("File does not exist: {}", file_path));
        }

        let time_formatted = format!("{:.4}", time_seconds.max(0.0));
        let mut args = vec![
            "-threads".to_string(),
            "2".to_string(),
            "-ss".to_string(),
            time_formatted,
            "-i".to_string(),
            file_path.to_string(),
            "-vframes".to_string(),
            "1".to_string(),
        ];

        let (out_w, out_h) = match (target_width, target_height) {
            (Some(w), Some(h)) if w > 0 && h > 0 => {
                args.push("-vf".to_string());
                args.push(format!("scale={}:{}", w, h));
                (w, h)
            }
            _ => {
                // If not specified, probe dimensions
                let meta = probe_media_file(file_path)?;
                if let Some(video) = meta.video {
                    (video.width, video.height)
                } else {
                    return Err("Media has no video stream".to_string());
                }
            }
        };

        args.extend([
            "-f".to_string(),
            "rawvideo".to_string(),
            "-pix_fmt".to_string(),
            "rgba".to_string(),
            "pipe:1".to_string(),
        ]);

        let output = Command::new("ffmpeg")
            .args(&args)
            .output()
            .map_err(|e| format!("Failed to execute ffmpeg for frame decoding: {}", e))?;

        if !output.status.success() && output.stdout.is_empty() {
            return Err(format!(
                "ffmpeg decoding failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        let expected_size = (out_w * out_h * 4) as usize;
        let mut rgba_data = output.stdout;

        if rgba_data.len() < expected_size {
            if rgba_data.is_empty() && time_seconds > 0.05 {
                // Near EOF fallback: attempt decoding slightly earlier frame
                let fallback_time = format!("{:.4}", (time_seconds - 0.15).max(0.0));
                let mut retry_args = vec![
                    "-threads".to_string(),
                    "2".to_string(),
                    "-ss".to_string(),
                    fallback_time,
                    "-i".to_string(),
                    file_path.to_string(),
                    "-vframes".to_string(),
                    "1".to_string(),
                ];
                if out_w > 0 && out_h > 0 {
                    retry_args.push("-vf".to_string());
                    retry_args.push(format!("scale={}:{}", out_w, out_h));
                }
                retry_args.extend([
                    "-f".to_string(),
                    "rawvideo".to_string(),
                    "-pix_fmt".to_string(),
                    "rgba".to_string(),
                    "pipe:1".to_string(),
                ]);

                if let Ok(retry_output) = Command::new("ffmpeg").args(&retry_args).output() {
                    if !retry_output.stdout.is_empty() {
                        rgba_data = retry_output.stdout;
                    }
                }
            }

            if rgba_data.is_empty() {
                return Err(format!(
                    "ffmpeg returned empty frame data at timestamp {}s",
                    time_seconds
                ));
            }
            rgba_data.resize(expected_size, 0);
        } else if rgba_data.len() > expected_size {
            rgba_data.truncate(expected_size);
        }

        Ok(RawFrameData {
            width: out_w,
            height: out_h,
            frame_idx: (time_seconds * 30.0).round() as i64,
            pts_seconds: time_seconds,
            rgba_data,
        })
    }

    /// Decodes a consecutive batch of frames in a single FFmpeg process stream for low-CPU prefetching.
    pub fn decode_batch_frames(
        &self,
        file_path: &str,
        start_time_seconds: f64,
        frame_count: usize,
        fps: f64,
        target_width: u32,
        target_height: u32,
    ) -> Result<Vec<RawFrameData>, String> {
        let path = Path::new(file_path);
        if !path.exists() || frame_count == 0 || target_width == 0 || target_height == 0 {
            return Ok(Vec::new());
        }

        let time_formatted = format!("{:.4}", start_time_seconds.max(0.0));
        let scale_filter = format!("scale={}:{}", target_width, target_height);
        let args = vec![
            "-threads".to_string(),
            "2".to_string(),
            "-ss".to_string(),
            time_formatted,
            "-i".to_string(),
            file_path.to_string(),
            "-vframes".to_string(),
            frame_count.to_string(),
            "-vf".to_string(),
            scale_filter,
            "-f".to_string(),
            "rawvideo".to_string(),
            "-pix_fmt".to_string(),
            "rgba".to_string(),
            "pipe:1".to_string(),
        ];

        let output = Command::new("ffmpeg")
            .args(&args)
            .output()
            .map_err(|e| format!("Failed to execute ffmpeg batch decoding: {}", e))?;

        let frame_size = (target_width * target_height * 4) as usize;
        if frame_size == 0 || output.stdout.is_empty() {
            return Ok(Vec::new());
        }

        let mut frames = Vec::new();
        let total_bytes = output.stdout.len();
        let mut offset = 0;
        let mut idx = 0;

        while offset + frame_size <= total_bytes {
            let chunk = output.stdout[offset..offset + frame_size].to_vec();
            let pts = start_time_seconds + (idx as f64 / fps.max(1.0));
            let frame_idx = (pts * fps.max(1.0)).round() as i64;
            frames.push(RawFrameData {
                width: target_width,
                height: target_height,
                frame_idx,
                pts_seconds: pts,
                rgba_data: chunk,
            });
            offset += frame_size;
            idx += 1;
        }

        Ok(frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_probe_and_decode() {
        let sample_path = "../samples/test_video.mp4";
        if Path::new(sample_path).exists() {
            let meta = probe_media_file(sample_path).expect("probe should succeed");
            assert!(meta.has_video);
            assert!(meta.has_audio);
            assert_eq!(meta.video.as_ref().unwrap().width, 640);
            assert_eq!(meta.video.as_ref().unwrap().height, 360);

            let decoder = VideoDecoder::new();
            let frame = decoder
                .decode_frame_at(sample_path, 1.0, Some(320), Some(180))
                .expect("frame decode should succeed");
            assert_eq!(frame.width, 320);
            assert_eq!(frame.height, 180);
            assert_eq!(frame.rgba_data.len(), 320 * 180 * 4);
        }
    }

    #[test]
    fn test_multi_format_probing_and_decoding() {
        let formats = [
            ("../samples/test_video.mp4", 640, 360),
            ("../samples/test_video.webm", 1280, 720),
            ("../samples/test_video.mkv", 1920, 1080),
            ("../samples/test_video.mov", 854, 480),
        ];

        let decoder = VideoDecoder::new();

        for (path, expected_w, expected_h) in formats {
            if Path::new(path).exists() {
                let meta = probe_media_file(path).expect(&format!("probe failed for {}", path));
                assert!(meta.has_video, "Expected video for {}", path);
                assert!(meta.has_audio, "Expected audio for {}", path);
                let video = meta.video.as_ref().unwrap();
                assert_eq!(video.width, expected_w, "Width mismatch for {}", path);
                assert_eq!(video.height, expected_h, "Height mismatch for {}", path);

                // Test decoding at timestamp 0.5s
                let frame = decoder
                    .decode_frame_at(path, 0.5, Some(320), Some(180))
                    .expect(&format!("decode failed for {}", path));
                assert_eq!(frame.width, 320);
                assert_eq!(frame.height, 180);
                assert_eq!(frame.rgba_data.len(), 320 * 180 * 4);
            }
        }
    }
}

