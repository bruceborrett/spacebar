import type { Project, Track, Clip, Asset, TrackType, ProxyProgress, AudioPeaks } from '../lib/types';
import { fetchProjectState, onProxyProgress, onAudioPeaksReady, getAudioPeaksIPC } from '../lib/tauri/ipc';

export class ProjectState {
  project = $state<Project>({
    id: 'default',
    name: 'Untitled Project',
    fps: 30,
    width: 1920,
    height: 1080,
    sample_rate: 48000,
    duration_frames: 450,
    tracks: [],
    assets: [],
  });

  selectedClipId = $state<string | null>(null);
  selectedTrackId = $state<string | null>(null);

  selectedClip = $derived.by(() => {
    if (!this.selectedClipId) return null;
    for (const track of this.project.tracks) {
      const found = track.clips.find((c) => c.id === this.selectedClipId);
      if (found) return found;
    }
    return null;
  });

  async init() {
    const loaded = await fetchProjectState();
    this.project = loaded;
    if (this.project.tracks.length > 0 && this.project.tracks[0].clips.length > 0) {
      this.selectedClipId = this.project.tracks[0].clips[0].id;
    }

    // Subscribe to background proxy progress events
    onProxyProgress((progress) => {
      this.updateAssetProxyProgress(progress);
    });

    // Subscribe to background audio peaks ready events
    onAudioPeaksReady((peaks) => {
      this.updateAssetAudioPeaks(peaks);
    });

    // Request audio peaks for any assets that have audio
    for (const asset of this.project.assets) {
      if (asset.has_audio && !asset.audio_peaks) {
        this.loadAudioPeaks(asset);
      }
    }
  }

  async loadAudioPeaks(asset: Asset) {
    try {
      const peaks = await getAudioPeaksIPC(asset.id, asset.file_path);
      this.updateAssetAudioPeaks(peaks);
    } catch {
      // Ignore or use fallback
    }
  }

  updateAssetAudioPeaks(peaks: AudioPeaks) {
    const asset = this.project.assets.find((a) => a.id === peaks.asset_id);
    if (asset) {
      asset.audio_peaks = peaks;
    }
  }

  updateAssetProxyProgress(progress: ProxyProgress) {
    const asset = this.project.assets.find((a) => a.id === progress.asset_id);
    if (asset) {
      asset.proxy_progress = progress.progress;
      if (progress.completed && progress.proxy_path) {
        asset.proxy_path = progress.proxy_path;
        asset.proxy_status = 'ready';
      } else if (progress.error) {
        asset.proxy_status = 'error';
      } else {
        asset.proxy_status = 'generating';
      }
    }
  }

  selectClip(clipId: string | null) {
    this.selectedClipId = clipId;
  }

  addTrack(type: TrackType) {
    const newTrack: Track = {
      id: `track-${Date.now()}`,
      name: `${type === 'video' ? 'Video' : 'Audio'} ${this.project.tracks.length + 1}`,
      track_type: type,
      index: this.project.tracks.length,
      muted: false,
      locked: false,
      volume: 1.0,
      clips: [],
    };
    this.project.tracks.push(newTrack);
  }

  splitClip(clipId: string, atFrame: number) {
    for (const track of this.project.tracks) {
      const index = track.clips.findIndex((c) => c.id === clipId);
      if (index !== -1) {
        const clip = track.clips[index];
        const splitPoint = Math.round(atFrame);

        if (splitPoint > clip.start_in_timeline && splitPoint < clip.start_in_timeline + clip.duration) {
          const firstDuration = splitPoint - clip.start_in_timeline;
          const secondDuration = clip.duration - firstDuration;

          const firstClip: Clip = {
            ...clip,
            duration: firstDuration,
            source_out: clip.source_in + firstDuration,
          };

          const secondClip: Clip = {
            ...clip,
            id: `clip-${Date.now()}`,
            start_in_timeline: splitPoint,
            duration: secondDuration,
            source_in: clip.source_in + firstDuration,
          };

          track.clips.splice(index, 1, firstClip, secondClip);
          this.selectedClipId = secondClip.id;
          return;
        }
      }
    }
  }

  deleteSelectedClip() {
    if (!this.selectedClipId) return;
    for (const track of this.project.tracks) {
      track.clips = track.clips.filter((c) => c.id !== this.selectedClipId);
    }
    this.selectedClipId = null;
  }

  updateClipPosition(clipId: string, newStartFrame: number) {
    for (const track of this.project.tracks) {
      const clip = track.clips.find((c) => c.id === clipId);
      if (clip) {
        clip.start_in_timeline = Math.max(0, Math.round(newStartFrame));
        return;
      }
    }
  }

  addAsset(asset: Asset) {
    if (asset.has_video && !asset.proxy_path) {
      asset.proxy_status = 'generating';
      asset.proxy_progress = 0;
    } else if (asset.proxy_path) {
      asset.proxy_status = 'ready';
    }
    this.project.assets.push(asset);
  }
}

export const projectState = new ProjectState();

