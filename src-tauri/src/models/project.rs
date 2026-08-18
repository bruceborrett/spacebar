use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TrackType {
    Video,
    Audio,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipTransform {
    pub x: f32,
    pub y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation: f32,
    pub opacity: f32,
}

impl Default for ClipTransform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation: 0.0,
            opacity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub id: String,
    pub asset_id: String,
    pub name: String,
    pub start_in_timeline: i64, // in frames
    pub duration: i64,          // in frames
    pub source_in: i64,         // trim start in frames
    pub source_out: i64,        // trim end in frames
    pub speed: f32,
    pub volume: f32,
    pub transform: ClipTransform,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub track_type: TrackType,
    pub index: usize,
    pub muted: bool,
    #[serde(default)]
    pub solo: bool,
    pub locked: bool,
    pub volume: f32,
    pub clips: Vec<Clip>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub id: String,
    pub file_path: String,
    pub file_name: String,
    pub proxy_path: Option<String>,
    pub duration_frames: i64,
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub has_audio: bool,
    pub has_video: bool,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub fps: f64,
    pub width: u32,
    pub height: u32,
    pub sample_rate: u32,
    pub duration_frames: i64,
    pub tracks: Vec<Track>,
    pub assets: Vec<Asset>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: "Untitled Project".to_string(),
            fps: 30.0,
            width: 1920,
            height: 1080,
            sample_rate: 48000,
            duration_frames: 300, // default 10 seconds at 30fps
            tracks: vec![
                Track {
                    id: Uuid::new_v4().to_string(),
                    name: "Video 1".to_string(),
                    track_type: TrackType::Video,
                    index: 0,
                    muted: false,
                    solo: false,
                    locked: false,
                    volume: 1.0,
                    clips: Vec::new(),
                },
                Track {
                    id: Uuid::new_v4().to_string(),
                    name: "Audio 1".to_string(),
                    track_type: TrackType::Audio,
                    index: 1,
                    muted: false,
                    solo: false,
                    locked: false,
                    volume: 1.0,
                    clips: Vec::new(),
                },
            ],
            assets: Vec::new(),
        }
    }
}
