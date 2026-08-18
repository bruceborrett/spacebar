import type { Project, Track, Clip, Asset, TrackType } from '../lib/types';
import { fetchProjectState } from '../lib/tauri/ipc';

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
    this.project.assets.push(asset);
  }
}

export const projectState = new ProjectState();
