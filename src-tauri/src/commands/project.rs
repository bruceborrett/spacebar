use crate::engine::audio::AudioEngine;
use crate::engine::cache::FrameCache;
use crate::engine::decoder::VideoDecoder;
use crate::engine::proxy::ProxyGenerator;
use crate::models::Project;
use std::sync::{Arc, Mutex};
use tauri::State;

pub struct AppState {
    pub current_project: Arc<Mutex<Project>>,
    pub frame_cache: Arc<FrameCache>,
    pub decoder: Arc<VideoDecoder>,
    pub audio_engine: Arc<AudioEngine>,
    pub proxy_generator: Arc<ProxyGenerator>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_project: Arc::new(Mutex::new(Project::default())),
            frame_cache: Arc::new(FrameCache::default()),
            decoder: Arc::new(VideoDecoder::new()),
            audio_engine: Arc::new(AudioEngine::new(30.0)),
            proxy_generator: Arc::new(ProxyGenerator::default()),
        }
    }
}

#[tauri::command]
pub fn get_project_state(state: State<'_, AppState>) -> Result<Project, String> {
    let project = state
        .current_project
        .lock()
        .map_err(|e| e.to_string())?
        .clone();
    Ok(project)
}

#[tauri::command]
pub fn create_project(
    name: String,
    fps: f64,
    width: u32,
    height: u32,
    state: State<'_, AppState>,
) -> Result<Project, String> {
    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    *proj = Project {
        name,
        fps,
        width,
        height,
        ..Project::default()
    };
    Ok(proj.clone())
}

#[tauri::command]
pub fn update_project_state(
    project: Project,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    *proj = project;
    Ok(())
}

#[tauri::command]
pub fn add_track(
    track_type: crate::models::TrackType,
    name: Option<String>,
    state: State<'_, AppState>,
) -> Result<crate::models::Track, String> {
    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    let count_of_type = proj
        .tracks
        .iter()
        .filter(|t| t.track_type == track_type)
        .count()
        + 1;
    let type_label = match track_type {
        crate::models::TrackType::Video => "Video",
        crate::models::TrackType::Audio => "Audio",
    };
    let track_name = name.unwrap_or_else(|| format!("{} {}", type_label, count_of_type));
    let new_track = crate::models::Track {
        id: uuid::Uuid::new_v4().to_string(),
        name: track_name,
        track_type,
        index: proj.tracks.len(),
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: Vec::new(),
    };
    proj.tracks.push(new_track.clone());
    Ok(new_track)
}

#[tauri::command]
pub fn delete_track(track_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    proj.tracks.retain(|t| t.id != track_id);
    for (i, t) in proj.tracks.iter_mut().enumerate() {
        t.index = i;
    }
    Ok(())
}

#[tauri::command]
pub fn toggle_track_mute(track_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    if let Some(track) = proj.tracks.iter_mut().find(|t| t.id == track_id) {
        track.muted = !track.muted;
        Ok(track.muted)
    } else {
        Err("Track not found".to_string())
    }
}

#[tauri::command]
pub fn toggle_track_solo(track_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    if let Some(track) = proj.tracks.iter_mut().find(|t| t.id == track_id) {
        track.solo = !track.solo;
        Ok(track.solo)
    } else {
        Err("Track not found".to_string())
    }
}

#[tauri::command]
pub fn toggle_track_lock(track_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    let mut proj = state.current_project.lock().map_err(|e| e.to_string())?;
    if let Some(track) = proj.tracks.iter_mut().find(|t| t.id == track_id) {
        track.locked = !track.locked;
        Ok(track.locked)
    } else {
        Err("Track not found".to_string())
    }
}

