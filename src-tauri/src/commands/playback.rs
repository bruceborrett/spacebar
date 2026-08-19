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
pub fn render_timeline_frame(
    current_frame: i64,
    preview_width: Option<u32>,
    preview_height: Option<u32>,
    state: State<'_, AppState>,
) -> Result<RenderedFrameResponse, String> {
    let target_w = preview_width.unwrap_or(640);
    let target_h = preview_height.unwrap_or(360);

    let proj = state.current_project.lock().map_err(|e| e.to_string())?;

    // Find the topmost active video clip at current_frame
    let any_video_solo = proj
        .tracks
        .iter()
        .any(|t| t.track_type == crate::models::TrackType::Video && t.solo);

    let mut active_clip = None;
    for track in proj.tracks.iter().rev() {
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
                    active_clip = Some(clip.clone());
                    break;
                }
            }
            if active_clip.is_some() {
                break;
            }
        }
    }

    let clip = match active_clip {
        Some(c) => c,
        None => {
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
    };

    // Find corresponding asset
    let asset = match proj.assets.iter().find(|a| a.id == clip.asset_id) {
        Some(a) => a,
        None => {
            return Ok(RenderedFrameResponse {
                frame_idx: current_frame,
                width: target_w,
                height: target_h,
                has_media: false,
                clip_id: Some(clip.id),
                clip_name: Some(clip.name),
                image_data_base64: None,
            });
        }
    };

    let resolved_path_buf;
    let file_path_to_use = if let Some(proxy) = &asset.proxy_path {
        if Path::new(proxy).exists() {
            proxy.as_str()
        } else {
            &asset.file_path
        }
    } else {
        &asset.file_path
    };

    let actual_path = if Path::new(file_path_to_use).exists() {
        file_path_to_use
    } else {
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
        if let Some(found) = candidates.iter().find(|p| Path::new(p).exists()) {
            resolved_path_buf = found.clone();
            &resolved_path_buf
        } else {
            file_path_to_use
        }
    };

    if !Path::new(actual_path).exists() {
        return Ok(RenderedFrameResponse {
            frame_idx: current_frame,
            width: target_w,
            height: target_h,
            has_media: false,
            clip_id: Some(clip.id),
            clip_name: Some(clip.name),
            image_data_base64: None,
        });
    }

    // Calculate source time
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

    let cache_key = format!("{}:{}:{}:{}", actual_path, source_frame, target_w, target_h);

    if let Some(cached) = state.frame_cache.get(&cache_key) {
        // Trigger forward prefetching if cached hit
        state.frame_cache.prefetch_ahead(
            state.decoder.clone(),
            actual_path.to_string(),
            source_frame,
            16,
            asset_fps,
            target_w,
            target_h,
        );

        return Ok(RenderedFrameResponse {
            frame_idx: current_frame,
            width: cached.width,
            height: cached.height,
            has_media: true,
            clip_id: Some(clip.id),
            clip_name: Some(clip.name),
            image_data_base64: Some(cached.base64),
        });
    }

    // Prune frames older than 20 frames behind current playhead to strictly budget memory
    state.frame_cache.prune_behind_playhead(source_frame, 20);

    // Decode frame
    match state.decoder.decode_frame_at(
        actual_path,
        time_seconds,
        Some(target_w),
        Some(target_h),
    ) {
        Ok(raw_frame) => {
            let base64_str = base64::engine::general_purpose::STANDARD.encode(&raw_frame.rgba_data);
            let cached = CachedFrame::new(
                raw_frame.width,
                raw_frame.height,
                source_frame,
                raw_frame.rgba_data,
                base64_str.clone(),
            );
            state.frame_cache.insert(cache_key, cached);

            // Pre-decode forward frames in background worker
            state.frame_cache.prefetch_ahead(
                state.decoder.clone(),
                actual_path.to_string(),
                source_frame,
                16,
                asset_fps,
                target_w,
                target_h,
            );

            Ok(RenderedFrameResponse {
                frame_idx: current_frame,
                width: raw_frame.width,
                height: raw_frame.height,
                has_media: true,
                clip_id: Some(clip.id),
                clip_name: Some(clip.name),
                image_data_base64: Some(base64_str),
            })
        }
        Err(e) => {
            eprintln!("Frame decode error at {}s: {}", time_seconds, e);
            Ok(RenderedFrameResponse {
                frame_idx: current_frame,
                width: target_w,
                height: target_h,
                has_media: false,
                clip_id: Some(clip.id),
                clip_name: Some(clip.name),
                image_data_base64: None,
            })
        }
    }
}
