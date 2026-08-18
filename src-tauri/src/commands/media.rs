use crate::commands::project::AppState;
use crate::models::Asset;
use std::path::Path;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn import_media_file(
    file_path: String,
    state: State<'_, AppState>,
) -> Result<Asset, String> {
    let path = Path::new(&file_path);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Untitled Asset")
        .to_string();

    // Default metadata scaffold - will be probed via FFmpeg in subsequent phases
    let asset = Asset {
        id: Uuid::new_v4().to_string(),
        file_path,
        file_name,
        proxy_path: None,
        duration_frames: 300,
        width: 1920,
        height: 1080,
        fps: 30.0,
        has_audio: true,
        has_video: true,
    };

    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    proj.assets.push(asset.clone());

    Ok(asset)
}
