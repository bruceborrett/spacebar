use crate::commands::project::AppState;
use crate::engine::cache::CachedFrame;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackStatus {
    pub current_frame: i64,
    pub is_playing: bool,
    pub speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderedFrameResponse {
    pub frame_idx: i64,
    pub width: u32,
    pub height: u32,
    pub has_media: bool,
    pub clip_id: Option<String>,
    pub clip_name: Option<String>,
    pub image_data_base64: Option<String>,
}

#[tauri::command]
pub fn seek_timeline(frame: i64, state: State<'_, AppState>) -> Result<PlaybackStatus, String> {
    let target = frame.max(0);
    state.audio_engine.seek(target);
    Ok(PlaybackStatus {
        current_frame: target,
        is_playing: state.audio_engine.is_playing(),
        speed: state.audio_engine.get_speed(),
    })
}

#[tauri::command]
pub fn play_timeline(
    start_frame: i64,
    speed: Option<f32>,
    state: State<'_, AppState>,
) -> Result<PlaybackStatus, String> {
    let spd = speed.unwrap_or(1.0);
    state.audio_engine.play(start_frame.max(0), spd);
    Ok(PlaybackStatus {
        current_frame: start_frame.max(0),
        is_playing: true,
        speed: spd,
    })
}

#[tauri::command]
pub fn pause_timeline(
    current_frame: i64,
    state: State<'_, AppState>,
) -> Result<PlaybackStatus, String> {
    state.audio_engine.pause(current_frame.max(0));
    Ok(PlaybackStatus {
        current_frame: current_frame.max(0),
        is_playing: false,
        speed: state.audio_engine.get_speed(),
    })
}

#[tauri::command]
pub fn get_playback_status(state: State<'_, AppState>) -> Result<PlaybackStatus, String> {
    Ok(PlaybackStatus {
        current_frame: state.audio_engine.get_current_frame(),
        is_playing: state.audio_engine.is_playing(),
        speed: state.audio_engine.get_speed(),
    })
}

#[tauri::command]
pub fn get_audio_meter_levels(
    state: State<'_, AppState>,
) -> Result<crate::engine::audio::AudioMeterLevels, String> {
    Ok(state.audio_engine.get_meter_levels())
}

#[tauri::command]
pub fn set_master_volume(volume: f32, state: State<'_, AppState>) -> Result<f32, String> {
    state.audio_engine.set_master_volume(volume);
    Ok(state.audio_engine.get_master_volume())
}

#[tauri::command]
pub fn get_master_volume(state: State<'_, AppState>) -> Result<f32, String> {
    Ok(state.audio_engine.get_master_volume())
}

fn resolve_asset_path(asset: &crate::models::Asset) -> String {
    let file_path_to_use = if let Some(proxy) = &asset.proxy_path {
        if Path::new(proxy).exists() {
            proxy.as_str()
        } else {
            &asset.file_path
        }
    } else {
        &asset.file_path
    };

    if Path::new(file_path_to_use).exists() {
        return file_path_to_use.to_string();
    }

    let filename = Path::new(file_path_to_use)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let candidates = [
        format!("samples/{}", filename),
        format!("../samples/{}", filename),
        format!("/home/bruce/Projects/spacebar/samples/{}", filename),
        "samples/test_video.mp4".to_string(),
        "../samples/test_video.mp4".to_string(),
        "/home/bruce/Projects/spacebar/samples/test_video.mp4".to_string(),
    ];
    for p in &candidates {
        if Path::new(p).exists() {
            return p.clone();
        }
    }

    file_path_to_use.to_string()
}

#[tauri::command]
pub fn render_timeline_frame(
    current_frame: i64,
    preview_width: Option<u32>,
    preview_height: Option<u32>,
    state: State<'_, AppState>,
) -> Result<RenderedFrameResponse, String> {
    let target_w = preview_width.unwrap_or(640);
    let target_h = preview_height.unwrap_or(360);

    let proj = state.current_project.lock().map_err(|e| e.to_string())?.clone();

    // Check if there are any active video clips
    let any_video_solo = proj
        .tracks
        .iter()
        .any(|t| t.track_type == crate::models::TrackType::Video && t.solo);

    let mut has_any_active_clip = false;
    let mut primary_clip = None;

    for track in &proj.tracks {
        if track.track_type == crate::models::TrackType::Video {
            if any_video_solo && !track.solo {
                continue;
            }
            if track.muted {
                continue;
            }
            for clip in &track.clips {
                if current_frame >= clip.start_in_timeline
                    && current_frame < clip.start_in_timeline + clip.duration
                {
                    has_any_active_clip = true;
                    primary_clip = Some(clip.clone());
                }
            }
        }
    }

    if !has_any_active_clip {
        return Ok(RenderedFrameResponse {
            frame_idx: current_frame,
            width: target_w,
            height: target_h,
            has_media: false,
            clip_id: None,
            clip_name: None,
            image_data_base64: None,
        });
    }

    // Composite all active video tracks from bottom to top
    let compositor_result = crate::engine::compositor::Compositor::composite_project_frame(
        &proj,
        current_frame,
        target_w,
        target_h,
        |clip, tw, th| {
            let asset = match proj.assets.iter().find(|a| a.id == clip.asset_id) {
                Some(a) => a,
                None => return Ok(None),
            };

            let actual_path = resolve_asset_path(asset);
            if !Path::new(&actual_path).exists() {
                return Ok(None);
            }

            let clip_offset_frames = current_frame - clip.start_in_timeline;
            let source_frame = clip.source_in + (clip_offset_frames as f32 * clip.speed) as i64;
            let asset_fps = if asset.fps > 0.0 { asset.fps } else { 30.0 };
            let mut time_seconds = (source_frame as f64) / asset_fps;

            if asset.duration_seconds > 0.0 {
                let max_time = (asset.duration_seconds - (0.5 / asset_fps)).max(0.0);
                if time_seconds > max_time {
                    time_seconds = max_time;
                }
            }

            let cache_key = format!("{}:{}:{}:{}", actual_path, source_frame, tw, th);

            if let Some(cached) = state.frame_cache.get(&cache_key) {
                state.frame_cache.prefetch_ahead(
                    state.decoder.clone(),
                    actual_path.clone(),
                    source_frame,
                    16,
                    asset_fps,
                    tw,
                    th,
                );
                return Ok(Some(cached.rgba_data));
            }

            state.frame_cache.prune_behind_playhead(source_frame, 20);

            match state.decoder.decode_frame_at(&actual_path, time_seconds, Some(tw), Some(th)) {
                Ok(raw_frame) => {
                    let base64_str =
                        base64::engine::general_purpose::STANDARD.encode(&raw_frame.rgba_data);
                    let cached = CachedFrame::new(
                        raw_frame.width,
                        raw_frame.height,
                        source_frame,
                        raw_frame.rgba_data.clone(),
                        base64_str,
                    );
                    state.frame_cache.insert(cache_key, cached);

                    state.frame_cache.prefetch_ahead(
                        state.decoder.clone(),
                        actual_path,
                        source_frame,
                        16,
                        asset_fps,
                        tw,
                        th,
                    );

                    Ok(Some(raw_frame.rgba_data))
                }
                Err(e) => {
                    eprintln!("Compositor frame decode error at {}s: {}", time_seconds, e);
                    Ok(None)
                }
            }
        },
    );

    match compositor_result {
        Ok(canvas) => {
            let base64_str = base64::engine::general_purpose::STANDARD.encode(&canvas.rgba);
            Ok(RenderedFrameResponse {
                frame_idx: current_frame,
                width: canvas.width,
                height: canvas.height,
                has_media: true,
                clip_id: primary_clip.as_ref().map(|c| c.id.clone()),
                clip_name: primary_clip.as_ref().map(|c| c.name.clone()),
                image_data_base64: Some(base64_str),
            })
        }
        Err(e) => {
            eprintln!("Compositing error: {}", e);
            Ok(RenderedFrameResponse {
                frame_idx: current_frame,
                width: target_w,
                height: target_h,
                has_media: false,
                clip_id: primary_clip.as_ref().map(|c| c.id.clone()),
                clip_name: primary_clip.as_ref().map(|c| c.name.clone()),
                image_data_base64: None,
            })
        }
    }
}
