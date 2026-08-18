use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackStatus {
    pub current_frame: i64,
    pub is_playing: bool,
    pub speed: f32,
}

#[tauri::command]
pub fn seek_timeline(frame: i64) -> Result<PlaybackStatus, String> {
    Ok(PlaybackStatus {
        current_frame: frame.max(0),
        is_playing: false,
        speed: 1.0,
    })
}

#[tauri::command]
pub fn play_timeline(start_frame: i64, speed: Option<f32>) -> Result<PlaybackStatus, String> {
    Ok(PlaybackStatus {
        current_frame: start_frame,
        is_playing: true,
        speed: speed.unwrap_or(1.0),
    })
}

#[tauri::command]
pub fn pause_timeline(current_frame: i64) -> Result<PlaybackStatus, String> {
    Ok(PlaybackStatus {
        current_frame,
        is_playing: false,
        speed: 1.0,
    })
}
