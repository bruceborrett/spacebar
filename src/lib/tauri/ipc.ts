import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  Project,
  Track,
  TrackType,
  Asset,
  PlaybackStatus,
  MediaMetadata,
  RenderedFrameResponse,
  ProxyProgress,
  AudioPeaks,
} from '../types';

const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export function getAssetMediaUrl(filePath: string): string {
  if (!filePath) return '';
  if (isTauri) {
    try {
      return convertFileSrc(filePath);
    } catch {
      return filePath;
    }
  }
  return filePath;
}

export async function fetchProjectState(): Promise<Project> {
  if (isTauri) {
    return await invoke<Project>('get_project_state');
  }
  // Fallback demo project matching Dribbble design reference
  return {
    id: 'demo-proj-01',
    name: 'Youtube_post04.tn',
    fps: 30,
    width: 1920,
    height: 1080,
    sample_rate: 48000,
    duration_frames: 600,
    tracks: [
      {
        id: 'v-track-1',
        name: 'Media 1',
        track_type: 'video',
        index: 0,
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: [
          {
            id: 'clip-01',
            asset_id: 'asset-1',
            name: 'Earth.Png',
            start_in_timeline: 30,
            duration: 210,
            source_in: 0,
            source_out: 210,
            speed: 1.0,
            volume: 1.0,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
          {
            id: 'clip-02',
            asset_id: 'asset-2',
            name: 'Big-Bang.Mp4',
            start_in_timeline: 260,
            duration: 280,
            source_in: 0,
            source_out: 280,
            speed: 1.0,
            volume: 1.0,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
        ],
      },
      {
        id: 'a-track-1',
        name: 'Audio 1',
        track_type: 'audio',
        index: 1,
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: [
          {
            id: 'clip-a-01',
            asset_id: 'asset-4',
            name: 'Caption-Sound.Mp3',
            start_in_timeline: 30,
            duration: 320,
            source_in: 0,
            source_out: 320,
            speed: 1.0,
            volume: 0.85,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
          {
            id: 'clip-a-02',
            asset_id: 'asset-4',
            name: 'Intro.Mp3',
            start_in_timeline: 380,
            duration: 220,
            source_in: 0,
            source_out: 220,
            speed: 1.0,
            volume: 0.9,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
        ],
      },
      {
        id: 't-track-1',
        name: 'Text 1',
        track_type: 'text',
        index: 2,
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: [
          {
            id: 'clip-t-01',
            asset_id: 'asset-text-1',
            name: 'Law Of Conservation Of Energy',
            start_in_timeline: 30,
            duration: 210,
            source_in: 0,
            source_out: 210,
            speed: 1.0,
            volume: 1.0,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
          {
            id: 'clip-t-02',
            asset_id: 'asset-text-2',
            name: 'End Point Of World ?',
            start_in_timeline: 420,
            duration: 180,
            source_in: 0,
            source_out: 180,
            speed: 1.0,
            volume: 1.0,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
        ],
      },
    ],
    assets: [
      {
        id: 'asset-1',
        file_path: '/samples/Earth.Png',
        file_name: 'Earth.Png',
        duration_frames: 210,
        duration_seconds: 7.0,
        width: 1920,
        height: 1080,
        fps: 30,
        has_audio: false,
        has_video: true,
        video_codec: 'png',
      },
      {
        id: 'asset-2',
        file_path: '/samples/Big-Bang.Mp4',
        file_name: 'Big-Bang.Mp4',
        duration_frames: 280,
        duration_seconds: 9.3,
        width: 1920,
        height: 1080,
        fps: 30,
        has_audio: true,
        has_video: true,
        video_codec: 'h264',
        audio_codec: 'aac',
      },
      {
        id: 'asset-3',
        file_path: '/samples/Quotes.Mp4',
        file_name: 'Quotes.Mp4',
        duration_frames: 240,
        duration_seconds: 8.0,
        width: 1920,
        height: 1080,
        fps: 30,
        has_audio: true,
        has_video: true,
        video_codec: 'h264',
        audio_codec: 'aac',
      },
      {
        id: 'asset-4',
        file_path: '/samples/Caption-Sound.Mp3',
        file_name: 'Caption-Sound.Mp3',
        duration_frames: 360,
        duration_seconds: 12.0,
        width: 0,
        height: 0,
        fps: 30,
        has_audio: true,
        has_video: false,
        audio_codec: 'mp3',
      },
    ],
  };
}

export async function probeMedia(filePath: string): Promise<MediaMetadata> {
  if (isTauri) {
    return await invoke<MediaMetadata>('probe_media_file', { filePath });
  }
  return {
    file_path: filePath,
    file_name: filePath.split('/').pop() || 'media.mp4',
    format_name: 'mov,mp4',
    duration_seconds: 10.0,
    duration_frames: 300,
    has_video: true,
    has_audio: true,
    video: {
      codec: 'h264',
      width: 1920,
      height: 1080,
      fps: 30,
      pix_fmt: 'yuv420p',
      rotation: 0,
    },
    audio: {
      codec: 'aac',
      sample_rate: 48000,
      channels: 2,
    },
  };
}

export async function openFileDialogIPC(): Promise<string[]> {
  if (isTauri) {
    return await invoke<string[]>('open_file_dialog');
  }
  return [];
}

export async function importMedia(filePath: string): Promise<Asset> {
  if (isTauri) {
    return await invoke<Asset>('import_media_file', { filePath });
  }
  const fileName = filePath.split('/').pop()?.split('\\').pop() || 'media.mp4';
  const ext = fileName.toLowerCase().split('.').pop() || '';
  const isImage = ['png', 'jpg', 'jpeg', 'webp', 'gif', 'svg', 'bmp', 'avif', 'tiff', 'ico'].includes(ext);
  const isAudio = ['mp3', 'wav', 'aac', 'flac', 'ogg', 'm4a', 'wma', 'aiff', 'opus'].includes(ext);
  const isVideo = !isImage && !isAudio;
  const uniqueId = typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
    ? crypto.randomUUID()
    : `asset-${Date.now()}-${Math.random().toString(36).slice(2, 9)}`;

  return {
    id: uniqueId,
    file_path: filePath,
    file_name: fileName,
    duration_frames: isImage ? 150 : 300,
    duration_seconds: isImage ? 5.0 : 10.0,
    width: isAudio ? 0 : 1920,
    height: isAudio ? 0 : 1080,
    fps: 30,
    has_audio: isAudio || isVideo,
    has_video: isVideo || isImage,
    video_codec: isVideo ? 'h264' : (isImage ? ext : undefined),
    audio_codec: isAudio || isVideo ? 'aac' : undefined,
  };
}

export async function seekTimelineIPC(frame: number): Promise<PlaybackStatus> {
  if (isTauri) {
    return await invoke<PlaybackStatus>('seek_timeline', { frame });
  }
  return { current_frame: frame, is_playing: false, speed: 1.0 };
}

export async function playTimelineIPC(startFrame: number, speed?: number): Promise<PlaybackStatus> {
  if (isTauri) {
    return await invoke<PlaybackStatus>('play_timeline', { startFrame, speed });
  }
  return { current_frame: startFrame, is_playing: true, speed: speed || 1.0 };
}

export async function pauseTimelineIPC(currentFrame: number): Promise<PlaybackStatus> {
  if (isTauri) {
    return await invoke<PlaybackStatus>('pause_timeline', { currentFrame });
  }
  return { current_frame: currentFrame, is_playing: false, speed: 1.0 };
}

export async function getPlaybackStatusIPC(): Promise<PlaybackStatus> {
  if (isTauri) {
    return await invoke<PlaybackStatus>('get_playback_status');
  }
  return { current_frame: 0, is_playing: false, speed: 1.0 };
}

export async function renderTimelineFrameIPC(
  currentFrame: number,
  previewWidth?: number,
  previewHeight?: number
): Promise<RenderedFrameResponse> {
  if (isTauri) {
    return await invoke<RenderedFrameResponse>('render_timeline_frame', {
      currentFrame: Math.round(currentFrame),
      previewWidth,
      previewHeight,
    });
  }
  return {
    frame_idx: Math.round(currentFrame),
    width: previewWidth || 640,
    height: previewHeight || 360,
    has_media: false,
  };
}

export async function generateProxyIPC(assetId: string): Promise<void> {
  if (isTauri) {
    await invoke('generate_proxy_for_asset', { assetId });
  }
}

export async function getAudioPeaksIPC(
  assetId: string,
  filePath: string,
  sampleRate?: number,
  samplesPerPeak?: number
): Promise<AudioPeaks> {
  if (isTauri) {
    return await invoke<AudioPeaks>('get_audio_peaks', {
      assetId,
      filePath,
      sampleRate,
      samplesPerPeak,
    });
  }
  // Simulated audio peaks fallback
  const total = 100;
  const min_peaks: number[] = [];
  const max_peaks: number[] = [];
  for (let i = 0; i < total; i++) {
    const amp = 0.2 + 0.6 * Math.abs(Math.sin(i * 0.15) * Math.cos(i * 0.05));
    min_peaks.push(-amp * (0.8 + 0.2 * Math.random()));
    max_peaks.push(amp * (0.8 + 0.2 * Math.random()));
  }
  return {
    asset_id: assetId,
    min_peaks,
    max_peaks,
    sample_rate: 8000,
    samples_per_peak: 256,
  };
}

export async function onProxyProgress(callback: (progress: ProxyProgress) => void): Promise<UnlistenFn | (() => void)> {
  if (isTauri) {
    return await listen<ProxyProgress>('proxy_progress', (event) => {
      callback(event.payload);
    });
  }
  return () => {};
}

export async function onAudioPeaksReady(callback: (peaks: AudioPeaks) => void): Promise<UnlistenFn | (() => void)> {
  if (isTauri) {
    return await listen<AudioPeaks>('audio_peaks_ready', (event) => {
      callback(event.payload);
    });
  }
  return () => {};
}

export async function updateProjectStateIPC(project: Project): Promise<void> {
  if (isTauri) {
    await invoke('update_project_state', { project });
  }
}

export async function addTrackIPC(trackType: TrackType, name?: string): Promise<Track> {
  if (isTauri) {
    return await invoke<Track>('add_track', { trackType, name });
  }
  return {
    id: `track-${Date.now()}`,
    name: name || `${trackType === 'video' ? 'Video' : 'Audio'} Track`,
    track_type: trackType,
    index: 0,
    muted: false,
    solo: false,
    locked: false,
    volume: 1.0,
    clips: [],
  };
}

export async function deleteTrackIPC(trackId: string): Promise<void> {
  if (isTauri) {
    await invoke('delete_track', { trackId });
  }
}

export async function toggleTrackMuteIPC(trackId: string): Promise<boolean> {
  if (isTauri) {
    return await invoke<boolean>('toggle_track_mute', { trackId });
  }
  return false;
}

export async function toggleTrackSoloIPC(trackId: string): Promise<boolean> {
  if (isTauri) {
    return await invoke<boolean>('toggle_track_solo', { trackId });
  }
  return false;
}

export async function toggleTrackLockIPC(trackId: string): Promise<boolean> {
  if (isTauri) {
    return await invoke<boolean>('toggle_track_lock', { trackId });
  }
  return false;
}

export async function getAudioMeterLevelsIPC(): Promise<{
  left_db: number;
  right_db: number;
  left_peak_hold: number;
  right_peak_hold: number;
}> {
  if (isTauri) {
    return await invoke('get_audio_meter_levels');
  }
  return {
    left_db: -60,
    right_db: -60,
    left_peak_hold: -60,
    right_peak_hold: -60,
  };
}

export async function setMasterVolumeIPC(volume: number): Promise<number> {
  if (isTauri) {
    return await invoke<number>('set_master_volume', { volume });
  }
  return volume;
}

export async function getMasterVolumeIPC(): Promise<number> {
  if (isTauri) {
    return await invoke<number>('get_master_volume');
  }
  return 1.0;
}





