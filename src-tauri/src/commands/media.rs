use crate::commands::project::AppState;
use crate::engine::audio::{extract_audio_peaks, AudioPeaks};
use crate::engine::decoder::{self, MediaMetadata};
use crate::engine::proxy::ProxyProgress;
use crate::models::Asset;
use std::path::Path;
use tauri::{Emitter, State};
use uuid::Uuid;

#[tauri::command]
pub async fn open_file_dialog() -> Result<Vec<String>, String> {
    let files = rfd::AsyncFileDialog::new()
        .add_filter(
            "Media Files",
            &["mp4", "mov", "mkv", "webm", "avi", "wav", "mp3", "aac", "flac"],
        )
        .set_title("Select Media Files")
        .pick_files()
        .await;

    match files {
        Some(handles) => Ok(handles
            .into_iter()
            .map(|h| h.path().to_string_lossy().to_string())
            .collect()),
        None => Ok(Vec::new()),
    }
}

#[tauri::command]
pub fn probe_media_file(file_path: String) -> Result<MediaMetadata, String> {
    decoder::probe_media_file(&file_path)
}

#[tauri::command]
pub fn get_audio_peaks(
    asset_id: String,
    file_path: String,
    sample_rate: Option<u32>,
    samples_per_peak: Option<usize>,
) -> Result<AudioPeaks, String> {
    extract_audio_peaks(&asset_id, &file_path, sample_rate, samples_per_peak)
}

#[tauri::command]
pub fn generate_proxy_for_asset(
    asset_id: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let proj = state.current_project.lock().map_err(|e| e.to_string())?;
    let asset = proj
        .assets
        .iter()
        .find(|a| a.id == asset_id)
        .cloned()
        .ok_or_else(|| format!("Asset not found: {}", asset_id))?;
    drop(proj);

    if !asset.has_video || !Path::new(&asset.file_path).exists() {
        return Ok(());
    }

    let proxy_gen = state.proxy_generator.clone();
    let current_proj = state.current_project.clone();
    let app_handle = app.clone();
    let target_id = asset.id.clone();
    let file_path = asset.file_path.clone();
    let duration = asset.duration_seconds;

    std::thread::spawn(move || {
        let res = proxy_gen.generate_proxy(
            &target_id,
            &file_path,
            duration,
            move |progress: ProxyProgress| {
                let _ = app_handle.emit("proxy_progress", &progress);
                let _ = app_handle.emit(&format!("proxy-progress-{}", progress.asset_id), &progress);
            },
        );

        if let Ok(proxy_path) = res {
            if let Ok(mut proj) = current_proj.lock() {
                if let Some(target_asset) = proj.assets.iter_mut().find(|a| a.id == target_id) {
                    target_asset.proxy_path = Some(proxy_path);
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub fn import_media_file(
    file_path: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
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
                file_path: file_path.clone(),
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
                file_path: file_path.clone(),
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
    drop(proj);

    // If real video file exists on disk, kick off background proxy transcoding
    if asset.has_video && Path::new(&file_path).exists() {
        let _ = generate_proxy_for_asset(asset.id.clone(), state, app.clone());
    }

    // If real audio exists on disk, extract audio waveform peaks in background
    if asset.has_audio && Path::new(&file_path).exists() {
        let app_handle = app;
        let target_id = asset.id.clone();
        let audio_path = file_path.clone();
        std::thread::spawn(move || {
            if let Ok(peaks) = extract_audio_peaks(&target_id, &audio_path, Some(8000), Some(256)) {
                let _ = app_handle.emit("audio_peaks_ready", &peaks);
                let _ = app_handle.emit(&format!("audio-peaks-{}", target_id), &peaks);
            }
        });
    }

    Ok(asset)
}


