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
