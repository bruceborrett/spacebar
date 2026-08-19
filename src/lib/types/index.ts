export type TrackType = 'video' | 'audio' | 'text';

export type TransitionType =
  | 'cross-dissolve'
  | 'dip-to-black'
  | 'dip-to-white'
  | 'wipe-left'
  | 'wipe-right'
  | 'slide-left'
  | 'slide-right';

export interface Transition {
  transition_type: TransitionType;
  duration_frames: number;
}

export interface VolumeKeyframe {
  frame_offset: number; // In frames from clip start
  volume: number;       // 0.0 to 2.0 (1.0 = 100%)
}

export interface ClipTransform {
  x: number;
  y: number;
  scale_x: number;
  scale_y: number;
  rotation: number;
  opacity: number;
}

export interface Clip {
  id: string;
  asset_id: string;
  name: string;
  start_in_timeline: number; // In frames
  duration: number;          // In frames
  source_in: number;         // Trim start in frames
  source_out: number;        // Trim end in frames
  speed: number;
  volume: number;
  fade_in_frames?: number;
  fade_out_frames?: number;
  volume_keyframes?: VolumeKeyframe[];
  transform: ClipTransform;
  transition_in?: Transition | null;
  transition_out?: Transition | null;
}

export interface Track {
  id: string;
  name: string;
  track_type: TrackType;
  index: number;
  muted: boolean;
  solo: boolean;
  locked: boolean;
  volume: number;
  clips: Clip[];
}

export interface VideoStreamInfo {
  codec: string;
  width: number;
  height: number;
  fps: number;
  pix_fmt: string;
  rotation: number;
  bit_rate?: number;
}

export interface AudioStreamInfo {
  codec: string;
  sample_rate: number;
  channels: number;
  bit_rate?: number;
}

export interface MediaMetadata {
  file_path: string;
  file_name: string;
  format_name: string;
  duration_seconds: number;
  duration_frames: number;
  video?: VideoStreamInfo;
  audio?: AudioStreamInfo;
  has_video: boolean;
  has_audio: boolean;
}

export interface ProxyProgress {
  asset_id: string;
  progress: number;
  completed: boolean;
  proxy_path?: string;
  error?: string;
}

export interface AudioPeaks {
  asset_id: string;
  min_peaks: number[];
  max_peaks: number[];
  sample_rate: number;
  samples_per_peak: number;
  total_peaks?: number;
}

export interface Asset {
  id: string;
  file_path: string;
  file_name: string;
  proxy_path?: string;
  proxy_progress?: number;
  proxy_status?: 'idle' | 'generating' | 'ready' | 'error';
  audio_peaks?: AudioPeaks;
  duration_frames: number;
  duration_seconds?: number;
  width: number;
  height: number;
  fps: number;
  has_audio: boolean;
  has_video: boolean;
  video_codec?: string;
  audio_codec?: string;
  sample_rate?: number;
  channels?: number;
}

export interface Project {
  id: string;
  name: string;
  fps: number;
  width: number;
  height: number;
  sample_rate: number;
  duration_frames: number;
  tracks: Track[];
  assets: Asset[];
}

export interface PlaybackStatus {
  current_frame: number;
  is_playing: boolean;
  speed: number;
}

export interface AudioMeterLevels {
  left_db: number;
  right_db: number;
  left_peak_hold: number;
  right_peak_hold: number;
}

export interface RenderedFrameResponse {
  frame_idx: number;
  width: number;
  height: number;
  has_media: boolean;
  clip_id?: string;
  clip_name?: string;
  image_data_base64?: string;
}

