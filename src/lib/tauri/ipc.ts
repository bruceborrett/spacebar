import { invoke } from '@tauri-apps/api/core';
import type { Project, Asset, PlaybackStatus } from '../types';

const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export async function fetchProjectState(): Promise<Project> {
  if (isTauri) {
    return await invoke<Project>('get_project_state');
  }
  // Fallback demo project for web browser development
  return {
    id: 'demo-proj-01',
    name: 'Spacebar Demo',
    fps: 30,
    width: 1920,
    height: 1080,
    sample_rate: 48000,
    duration_frames: 450,
    tracks: [
      {
        id: 'v-track-1',
        name: 'Video 1',
        track_type: 'video',
        index: 0,
        muted: false,
        locked: false,
        volume: 1.0,
        clips: [
          {
            id: 'clip-01',
            asset_id: 'asset-1',
            name: 'Intro_Shot.mp4',
            start_in_timeline: 0,
            duration: 150,
            source_in: 0,
            source_out: 150,
            speed: 1.0,
            volume: 1.0,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
          {
            id: 'clip-02',
            asset_id: 'asset-2',
            name: 'Main_Action.mp4',
            start_in_timeline: 150,
            duration: 210,
            source_in: 0,
            source_out: 210,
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
        locked: false,
        volume: 1.0,
        clips: [
          {
            id: 'clip-a-01',
            asset_id: 'asset-3',
            name: 'Background_Beat.wav',
            start_in_timeline: 0,
            duration: 360,
            source_in: 0,
            source_out: 360,
            speed: 1.0,
            volume: 0.8,
            transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
          },
        ],
      },
    ],
    assets: [
      {
        id: 'asset-1',
        file_path: '/samples/Intro_Shot.mp4',
        file_name: 'Intro_Shot.mp4',
        duration_frames: 150,
        width: 1920,
        height: 1080,
        fps: 30,
        has_audio: true,
        has_video: true,
      },
      {
        id: 'asset-2',
        file_path: '/samples/Main_Action.mp4',
        file_name: 'Main_Action.mp4',
        duration_frames: 210,
        width: 1920,
        height: 1080,
        fps: 30,
        has_audio: true,
        has_video: true,
      },
      {
        id: 'asset-3',
        file_path: '/samples/Background_Beat.wav',
        file_name: 'Background_Beat.wav',
        duration_frames: 360,
        width: 0,
        height: 0,
        fps: 30,
        has_audio: true,
        has_video: false,
      },
    ],
  };
}

export async function importMedia(filePath: string): Promise<Asset> {
  if (isTauri) {
    return await invoke<Asset>('import_media_file', { filePath });
  }
  return {
    id: `asset-${Date.now()}`,
    file_path: filePath,
    file_name: filePath.split('/').pop() || 'media.mp4',
    duration_frames: 300,
    width: 1920,
    height: 1080,
    fps: 30,
    has_audio: true,
    has_video: true,
  };
}

export async function seekTimelineIPC(frame: number): Promise<PlaybackStatus> {
  if (isTauri) {
    return await invoke<PlaybackStatus>('seek_timeline', { frame });
  }
  return { current_frame: frame, is_playing: false, speed: 1.0 };
}
