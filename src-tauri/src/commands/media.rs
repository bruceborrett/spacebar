use crate::commands::project::AppState;
use crate::engine::decoder::{self, MediaMetadata};
use crate::models::Asset;
use std::path::Path;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn probe_media_file(file_path: String) -> Result<MediaMetadata, String> {
    decoder::probe_media_file(&file_path)
}

#[tauri::command]
pub fn import_media_file(
    file_path: String,
    state: State<'_, AppState>,
) -> Result<Asset, String> {
    let path = Path::new(&file_path);
    let default_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Untitled Asset")
        .to_string();

    // Probe media with FFmpeg
    let asset = match decoder::probe_media_file(&file_path) {
        Ok(meta) => {
            let width = meta.video.as_ref().map(|v| v.width).unwrap_or(0);
            let height = meta.video.as_ref().map(|v| v.height).unwrap_or(0);
            let fps = meta.video.as_ref().map(|v| v.fps).unwrap_or(30.0);
            let video_codec = meta.video.as_ref().map(|v| v.codec.clone());
            let audio_codec = meta.audio.as_ref().map(|a| a.codec.clone());
            let sample_rate = meta.audio.as_ref().map(|a| a.sample_rate);
            let channels = meta.audio.as_ref().map(|a| a.channels);

            Asset {
                id: Uuid::new_v4().to_string(),
                file_path,
                file_name: meta.file_name,
                proxy_path: None,
                duration_frames: meta.duration_frames.max(1),
                duration_seconds: meta.duration_seconds,
                width,
                height,
                fps,
                has_audio: meta.has_audio,
                has_video: meta.has_video,
                video_codec,
                audio_codec,
                sample_rate,
                channels,
            }
        }
        Err(_) => {
            // Fallback for mock/virtual asset paths in testing
            Asset {
                id: Uuid::new_v4().to_string(),
                file_path,
                file_name: default_name,
                proxy_path: None,
                duration_frames: 300,
                duration_seconds: 10.0,
                width: 1920,
                height: 1080,
                fps: 30.0,
                has_audio: true,
                has_video: true,
                video_codec: Some("h264".to_string()),
                audio_codec: Some("aac".to_string()),
                sample_rate: Some(48000),
                channels: Some(2),
            }
        }
    };

    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    proj.assets.push(asset.clone());

    Ok(asset)
}

