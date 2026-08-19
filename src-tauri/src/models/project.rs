use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TrackType {
    Video,
    Audio,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VolumeKeyframe {
    pub frame_offset: i64, // Relative to clip start in frames
    pub volume: f32,       // 0.0 to 2.0 (1.0 = 100%)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum TransitionType {
    CrossDissolve,
    DipToBlack,
    DipToWhite,
    WipeLeft,
    WipeRight,
    SlideLeft,
    SlideRight,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Transition {
    pub transition_type: TransitionType,
    pub duration_frames: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
    #[serde(default)]
    pub fade_in_frames: i64,
    #[serde(default)]
    pub fade_out_frames: i64,
    #[serde(default)]
    pub volume_keyframes: Vec<VolumeKeyframe>,
    pub transform: ClipTransform,
    #[serde(default)]
    pub transition_in: Option<Transition>,
    #[serde(default)]
    pub transition_out: Option<Transition>,
}

impl Clip {
    pub fn new(id: String, asset_id: String, name: String, start_in_timeline: i64, duration: i64) -> Self {
        Self {
            id,
            asset_id,
            name,
            start_in_timeline,
            duration,
            source_in: 0,
            source_out: duration,
            speed: 1.0,
            volume: 1.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            volume_keyframes: Vec::new(),
            transform: ClipTransform::default(),
            transition_in: None,
            transition_out: None,
        }
    }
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
