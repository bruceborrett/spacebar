pub mod commands;
pub mod engine;
pub mod models;

use commands::project::AppState;
use commands::{
    add_track, create_project, delete_track, generate_proxy_for_asset, get_audio_peaks,
    get_playback_status, get_project_state, import_media_file, open_file_dialog, pause_timeline,
    play_timeline, probe_media_file, render_timeline_frame, seek_timeline, toggle_track_lock,
    toggle_track_mute, toggle_track_solo, update_project_state,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            get_project_state,
            create_project,
            update_project_state,
            add_track,
            delete_track,
            toggle_track_mute,
            toggle_track_solo,
            toggle_track_lock,
            open_file_dialog,
            import_media_file,
            probe_media_file,
            get_audio_peaks,
            generate_proxy_for_asset,
            seek_timeline,
            play_timeline,
            pause_timeline,
            get_playback_status,
            render_timeline_frame
        ])
        .run(tauri::generate_context!())
        .expect("error while running Spacebar application");
}
