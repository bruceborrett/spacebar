import type { Project, Track, Clip, Asset, TrackType, ProxyProgress, AudioPeaks, ClipTransform } from '../lib/types';
import {
  fetchProjectState,
  onProxyProgress,
  onAudioPeaksReady,
  getAudioPeaksIPC,
  updateProjectStateIPC,
} from '../lib/tauri/ipc';
import { history, type Command } from './history.svelte';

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
  selectedAssetId = $state<string | null>(null);
  snappingEnabled = $state<boolean>(true);
  snappingGuideFrame = $state<number | null>(null);

  selectedClip = $derived.by(() => {
    if (!this.selectedClipId) return null;
    for (const track of this.project.tracks) {
      const found = track.clips.find((c) => c.id === this.selectedClipId);
      if (found) return found;
    }
    return null;
  });

  selectedTrack = $derived.by(() => {
    if (!this.selectedTrackId) return null;
    return this.project.tracks.find((t) => t.id === this.selectedTrackId) || null;
  });

  selectedAsset = $derived.by(() => {
    if (!this.selectedAssetId) return null;
    return this.project.assets.find((a) => a.id === this.selectedAssetId) || null;
  });

  async init() {
    const loaded = await fetchProjectState();
    this.project = loaded;
    if (this.project.tracks.length > 0 && this.project.tracks[0].clips.length > 0) {
      this.selectedClipId = this.project.tracks[0].clips[0].id;
      this.selectedTrackId = this.project.tracks[0].id;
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

  syncBackend() {
    updateProjectStateIPC(this.project).catch(() => {});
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
    if (clipId) {
      this.selectedAssetId = null;
      const info = this.findClipAndTrack(clipId);
      if (info) {
        this.selectedTrackId = info.track.id;
      }
    }
  }

  selectAsset(assetId: string | null) {
    this.selectedAssetId = assetId;
    if (assetId) {
      this.selectedClipId = null;
    }
  }

  selectTrack(trackId: string | null) {
    this.selectedTrackId = trackId;
  }

  findClipAndTrack(clipId: string): { track: Track; clip: Clip; index: number } | null {
    for (const track of this.project.tracks) {
      const index = track.clips.findIndex((c) => c.id === clipId);
      if (index !== -1) {
        return { track, clip: track.clips[index], index };
      }
    }
    return null;
  }

  // Snapping helper: snaps candidate position to nearby clip boundaries or playhead
  snapPosition(
    startFrame: number,
    clipDuration: number,
    playheadFrame: number,
    thresholdFrames: number = 4,
    excludeClipId?: string
  ): { snappedStart: number; snappedTo: number | null } {
    if (!this.snappingEnabled) {
      return { snappedStart: Math.max(0, startFrame), snappedTo: null };
    }

    const endFrame = startFrame + clipDuration;
    const snapPoints: number[] = [0, playheadFrame];

    for (const track of this.project.tracks) {
      if (track.locked) continue;
      for (const c of track.clips) {
        if (c.id === excludeClipId) continue;
        snapPoints.push(c.start_in_timeline);
        snapPoints.push(c.start_in_timeline + c.duration);
      }
    }

    let bestStart = startFrame;
    let minDelta = thresholdFrames + 1;
    let snappedToPoint: number | null = null;

    for (const pt of snapPoints) {
      // Snap clip start to point
      const deltaStart = Math.abs(startFrame - pt);
      if (deltaStart <= thresholdFrames && deltaStart < minDelta) {
        minDelta = deltaStart;
        bestStart = pt;
        snappedToPoint = pt;
      }

      // Snap clip end to point
      const deltaEnd = Math.abs(endFrame - pt);
      if (deltaEnd <= thresholdFrames && deltaEnd < minDelta) {
        minDelta = deltaEnd;
        bestStart = pt - clipDuration;
        snappedToPoint = pt;
      }
    }

    const finalStart = Math.max(0, Math.round(bestStart));
    return { snappedStart: finalStart, snappedTo: snappedToPoint };
  }

  // --- Track Management ---

  addTrack(type: TrackType, customName?: string, recordHistory: boolean = true): Track {
    const count = this.project.tracks.filter((t) => t.track_type === type).length + 1;
    const typeLabel = type === 'video' ? 'Media' : type === 'audio' ? 'Audio' : 'Text';
    const name = customName || `${typeLabel} ${count}`;
    const newTrack: Track = {
      id: `track-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
      name,
      track_type: type,
      index: this.project.tracks.length,
      muted: false,
      solo: false,
      locked: false,
      volume: 1.0,
      clips: [],
    };

    if (recordHistory) {
      const cmd: Command = {
        id: `add-track-${newTrack.id}`,
        description: `Add ${name}`,
        execute: () => {
          this.project.tracks.push(newTrack);
          this.syncBackend();
        },
        undo: () => {
          this.project.tracks = this.project.tracks.filter((t) => t.id !== newTrack.id);
          this.reindexTracks();
          this.syncBackend();
        },
        redo: () => {
          this.project.tracks.push(newTrack);
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      this.project.tracks.push(newTrack);
      this.syncBackend();
    }

    return newTrack;
  }

  deleteTrack(trackId: string, recordHistory: boolean = true) {
    const index = this.project.tracks.findIndex((t) => t.id === trackId);
    if (index === -1) return;
    const deletedTrack = this.project.tracks[index];

    if (recordHistory) {
      const cmd: Command = {
        id: `del-track-${trackId}`,
        description: `Delete Track ${deletedTrack.name}`,
        execute: () => {
          this.project.tracks.splice(index, 1);
          this.reindexTracks();
          this.syncBackend();
        },
        undo: () => {
          this.project.tracks.splice(index, 0, deletedTrack);
          this.reindexTracks();
          this.syncBackend();
        },
        redo: () => {
          this.project.tracks.splice(index, 1);
          this.reindexTracks();
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      this.project.tracks.splice(index, 1);
      this.reindexTracks();
      this.syncBackend();
    }
  }

  private reindexTracks() {
    this.project.tracks.forEach((t, i) => {
      t.index = i;
    });
  }

  toggleTrackMute(trackId: string, recordHistory: boolean = true) {
    const track = this.project.tracks.find((t) => t.id === trackId);
    if (!track) return;
    const prev = track.muted;
    const next = !prev;

    if (recordHistory) {
      const cmd: Command = {
        id: `toggle-mute-${trackId}-${Date.now()}`,
        description: `${next ? 'Mute' : 'Unmute'} ${track.name}`,
        execute: () => {
          track.muted = next;
          this.syncBackend();
        },
        undo: () => {
          track.muted = prev;
          this.syncBackend();
        },
        redo: () => {
          track.muted = next;
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      track.muted = next;
      this.syncBackend();
    }
  }

  toggleTrackSolo(trackId: string, recordHistory: boolean = true) {
    const track = this.project.tracks.find((t) => t.id === trackId);
    if (!track) return;
    const prev = track.solo;
    const next = !prev;

    if (recordHistory) {
      const cmd: Command = {
        id: `toggle-solo-${trackId}-${Date.now()}`,
        description: `${next ? 'Solo' : 'Unsolo'} ${track.name}`,
        execute: () => {
          track.solo = next;
          this.syncBackend();
        },
        undo: () => {
          track.solo = prev;
          this.syncBackend();
        },
        redo: () => {
          track.solo = next;
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      track.solo = next;
      this.syncBackend();
    }
  }

  toggleTrackLock(trackId: string, recordHistory: boolean = true) {
    const track = this.project.tracks.find((t) => t.id === trackId);
    if (!track) return;
    const prev = track.locked;
    const next = !prev;

    if (recordHistory) {
      const cmd: Command = {
        id: `toggle-lock-${trackId}-${Date.now()}`,
        description: `${next ? 'Lock' : 'Unlock'} ${track.name}`,
        execute: () => {
          track.locked = next;
          this.syncBackend();
        },
        undo: () => {
          track.locked = prev;
          this.syncBackend();
        },
        redo: () => {
          track.locked = next;
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      track.locked = next;
      this.syncBackend();
    }
  }

  // --- Clip Editing Toolset ---

  moveClip(
    clipId: string,
    targetTrackId: string,
    newStartFrame: number,
    recordHistory: boolean = true
  ) {
    const found = this.findClipAndTrack(clipId);
    if (!found) return;
    const { track: srcTrack, clip } = found;

    const dstTrack = this.project.tracks.find((t) => t.id === targetTrackId);
    if (!dstTrack) return;
    if (dstTrack.locked || srcTrack.locked) return;
    if (dstTrack.track_type !== srcTrack.track_type) return;

    const oldTrackId = srcTrack.id;
    const oldStartFrame = clip.start_in_timeline;
    const roundedStart = Math.max(0, Math.round(newStartFrame));

    if (oldTrackId === targetTrackId && oldStartFrame === roundedStart) {
      return;
    }

    if (recordHistory) {
      const cmd: Command = {
        id: `move-clip-${clipId}-${Date.now()}`,
        description: `Move ${clip.name}`,
        execute: () => {
          if (oldTrackId !== targetTrackId) {
            srcTrack.clips = srcTrack.clips.filter((c) => c.id !== clipId);
            dstTrack.clips.push(clip);
          }
          clip.start_in_timeline = roundedStart;
          this.syncBackend();
        },
        undo: () => {
          if (oldTrackId !== targetTrackId) {
            dstTrack.clips = dstTrack.clips.filter((c) => c.id !== clipId);
            srcTrack.clips.push(clip);
          }
          clip.start_in_timeline = oldStartFrame;
          this.syncBackend();
        },
        redo: () => {
          if (oldTrackId !== targetTrackId) {
            srcTrack.clips = srcTrack.clips.filter((c) => c.id !== clipId);
            dstTrack.clips.push(clip);
          }
          clip.start_in_timeline = roundedStart;
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      if (oldTrackId !== targetTrackId) {
        srcTrack.clips = srcTrack.clips.filter((c) => c.id !== clipId);
        dstTrack.clips.push(clip);
      }
      clip.start_in_timeline = roundedStart;
      this.syncBackend();
    }
  }

  trimClip(
    clipId: string,
    side: 'in' | 'out',
    newFrame: number,
    recordHistory: boolean = true
  ) {
    const found = this.findClipAndTrack(clipId);
    if (!found) return;
    const { track, clip } = found;
    if (track.locked) return;

    const asset = this.project.assets.find((a) => a.id === clip.asset_id);
    const maxSourceFrames = asset?.duration_frames || 999999;

    const oldStart = clip.start_in_timeline;
    const oldDuration = clip.duration;
    const oldSourceIn = clip.source_in;
    const oldSourceOut = clip.source_out;

    let targetStart = oldStart;
    let targetDuration = oldDuration;
    let targetSourceIn = oldSourceIn;
    let targetSourceOut = oldSourceOut;

    if (side === 'in') {
      const clampedFrame = Math.max(0, Math.min(oldStart + oldDuration - 1, Math.round(newFrame)));
      const deltaFrames = clampedFrame - oldStart;
      const proposedSourceIn = oldSourceIn + deltaFrames;

      if (proposedSourceIn >= 0 && proposedSourceIn < oldSourceOut) {
        targetStart = clampedFrame;
        targetDuration = oldDuration - deltaFrames;
        targetSourceIn = proposedSourceIn;
      }
    } else {
      // Trim out
      const clampedFrame = Math.max(oldStart + 1, Math.round(newFrame));
      const deltaFrames = clampedFrame - (oldStart + oldDuration);
      const proposedSourceOut = oldSourceOut + deltaFrames;

      if (proposedSourceOut <= maxSourceFrames && proposedSourceOut > oldSourceIn) {
        targetDuration = oldDuration + deltaFrames;
        targetSourceOut = proposedSourceOut;
      }
    }

    if (
      targetStart === oldStart &&
      targetDuration === oldDuration &&
      targetSourceIn === oldSourceIn &&
      targetSourceOut === oldSourceOut
    ) {
      return;
    }

    if (recordHistory) {
      const cmd: Command = {
        id: `trim-clip-${clipId}-${Date.now()}`,
        description: `Trim ${clip.name}`,
        execute: () => {
          clip.start_in_timeline = targetStart;
          clip.duration = targetDuration;
          clip.source_in = targetSourceIn;
          clip.source_out = targetSourceOut;
          this.syncBackend();
        },
        undo: () => {
          clip.start_in_timeline = oldStart;
          clip.duration = oldDuration;
          clip.source_in = oldSourceIn;
          clip.source_out = oldSourceOut;
          this.syncBackend();
        },
        redo: () => {
          clip.start_in_timeline = targetStart;
          clip.duration = targetDuration;
          clip.source_in = targetSourceIn;
          clip.source_out = targetSourceOut;
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      clip.start_in_timeline = targetStart;
      clip.duration = targetDuration;
      clip.source_in = targetSourceIn;
      clip.source_out = targetSourceOut;
      this.syncBackend();
    }
  }

  splitClip(clipId: string, atFrame: number, recordHistory: boolean = true) {
    const found = this.findClipAndTrack(clipId);
    if (!found) return;
    const { track, clip, index } = found;
    if (track.locked) return;

    const splitPoint = Math.round(atFrame);
    if (splitPoint <= clip.start_in_timeline || splitPoint >= clip.start_in_timeline + clip.duration) {
      return;
    }

    const firstDuration = splitPoint - clip.start_in_timeline;
    const secondDuration = clip.duration - firstDuration;

    const firstClip: Clip = {
      ...clip,
      duration: firstDuration,
      source_out: clip.source_in + firstDuration,
    };

    const secondClip: Clip = {
      ...clip,
      id: `clip-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
      start_in_timeline: splitPoint,
      duration: secondDuration,
      source_in: clip.source_in + firstDuration,
      source_out: clip.source_out,
      transform: { ...clip.transform },
    };

    if (recordHistory) {
      const cmd: Command = {
        id: `split-clip-${clipId}-${Date.now()}`,
        description: `Razor Split ${clip.name}`,
        execute: () => {
          track.clips.splice(index, 1, firstClip, secondClip);
          this.selectedClipId = secondClip.id;
          this.syncBackend();
        },
        undo: () => {
          track.clips.splice(index, 2, clip);
          this.selectedClipId = clip.id;
          this.syncBackend();
        },
        redo: () => {
          track.clips.splice(index, 1, firstClip, secondClip);
          this.selectedClipId = secondClip.id;
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      track.clips.splice(index, 1, firstClip, secondClip);
      this.selectedClipId = secondClip.id;
      this.syncBackend();
    }
  }

  splitAllUnderPlayhead(atFrame: number) {
    const splitPoint = Math.round(atFrame);
    const clipsToSplit: { track: Track; clip: Clip; index: number }[] = [];

    for (const track of this.project.tracks) {
      if (track.locked) continue;
      const index = track.clips.findIndex(
        (c) => splitPoint > c.start_in_timeline && splitPoint < c.start_in_timeline + c.duration
      );
      if (index !== -1) {
        clipsToSplit.push({ track, clip: track.clips[index], index });
      }
    }

    if (clipsToSplit.length === 0) return;

    for (const item of clipsToSplit) {
      this.splitClip(item.clip.id, splitPoint, true);
    }
  }

  deleteClip(clipId: string, recordHistory: boolean = true) {
    const found = this.findClipAndTrack(clipId);
    if (!found) return;
    const { track, clip, index } = found;
    if (track.locked) return;

    if (recordHistory) {
      const cmd: Command = {
        id: `del-clip-${clipId}-${Date.now()}`,
        description: `Delete ${clip.name}`,
        execute: () => {
          track.clips.splice(index, 1);
          if (this.selectedClipId === clipId) {
            this.selectedClipId = null;
          }
          this.syncBackend();
        },
        undo: () => {
          track.clips.splice(index, 0, clip);
          this.selectedClipId = clip.id;
          this.syncBackend();
        },
        redo: () => {
          track.clips.splice(index, 1);
          if (this.selectedClipId === clipId) {
            this.selectedClipId = null;
          }
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      track.clips.splice(index, 1);
      if (this.selectedClipId === clipId) {
        this.selectedClipId = null;
      }
      this.syncBackend();
    }
  }

  deleteSelectedClip() {
    if (!this.selectedClipId) return;
    this.deleteClip(this.selectedClipId);
  }

  // Ripple Delete: Deletes clip and shifts all subsequent clips on the same track to the left
  rippleDeleteClip(clipId: string, recordHistory: boolean = true) {
    const found = this.findClipAndTrack(clipId);
    if (!found) return;
    const { track, clip, index } = found;
    if (track.locked) return;

    const gap = clip.duration;
    const shiftedClips: { clip: Clip; oldStart: number; newStart: number }[] = [];

    for (const c of track.clips) {
      if (c.id !== clipId && c.start_in_timeline >= clip.start_in_timeline + clip.duration) {
        shiftedClips.push({
          clip: c,
          oldStart: c.start_in_timeline,
          newStart: Math.max(0, c.start_in_timeline - gap),
        });
      }
    }

    if (recordHistory) {
      const cmd: Command = {
        id: `ripple-del-${clipId}-${Date.now()}`,
        description: `Ripple Delete ${clip.name}`,
        execute: () => {
          track.clips.splice(index, 1);
          for (const s of shiftedClips) {
            s.clip.start_in_timeline = s.newStart;
          }
          if (this.selectedClipId === clipId) {
            this.selectedClipId = null;
          }
          this.syncBackend();
        },
        undo: () => {
          track.clips.splice(index, 0, clip);
          for (const s of shiftedClips) {
            s.clip.start_in_timeline = s.oldStart;
          }
          this.selectedClipId = clip.id;
          this.syncBackend();
        },
        redo: () => {
          track.clips.splice(index, 1);
          for (const s of shiftedClips) {
            s.clip.start_in_timeline = s.newStart;
          }
          if (this.selectedClipId === clipId) {
            this.selectedClipId = null;
          }
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      track.clips.splice(index, 1);
      for (const s of shiftedClips) {
        s.clip.start_in_timeline = s.newStart;
      }
      if (this.selectedClipId === clipId) {
        this.selectedClipId = null;
      }
      this.syncBackend();
    }
  }

  rippleDeleteSelectedClip() {
    if (!this.selectedClipId) return;
    this.rippleDeleteClip(this.selectedClipId);
  }

  updateClipPosition(clipId: string, newStartFrame: number) {
    const found = this.findClipAndTrack(clipId);
    if (found) {
      this.moveClip(clipId, found.track.id, newStartFrame, true);
    }
  }

  updateClipProperties(clipId: string, updates: Partial<Clip>, recordHistory: boolean = true) {
    const found = this.findClipAndTrack(clipId);
    if (!found) return;
    const { clip } = found;

    const prevValues: Partial<Clip> = {};
    for (const key of Object.keys(updates) as (keyof Clip)[]) {
      // @ts-ignore
      prevValues[key] = clip[key];
    }

    if (recordHistory) {
      const cmd: Command = {
        id: `update-clip-props-${clipId}-${Date.now()}`,
        description: `Update ${clip.name} properties`,
        execute: () => {
          Object.assign(clip, updates);
          this.syncBackend();
        },
        undo: () => {
          Object.assign(clip, prevValues);
          this.syncBackend();
        },
        redo: () => {
          Object.assign(clip, updates);
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      Object.assign(clip, updates);
      this.syncBackend();
    }
  }

  updateClipTransform(clipId: string, updates: Partial<ClipTransform>, recordHistory: boolean = true) {
    const found = this.findClipAndTrack(clipId);
    if (!found) return;
    const { clip } = found;

    const prevValues = { ...clip.transform };
    const nextValues = { ...clip.transform, ...updates };

    if (recordHistory) {
      const cmd: Command = {
        id: `update-transform-${clipId}-${Date.now()}`,
        description: `Transform ${clip.name}`,
        execute: () => {
          clip.transform = nextValues;
          this.syncBackend();
        },
        undo: () => {
          clip.transform = prevValues;
          this.syncBackend();
        },
        redo: () => {
          clip.transform = nextValues;
          this.syncBackend();
        },
      };
      history.execute(cmd);
    } else {
      clip.transform = nextValues;
      this.syncBackend();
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
    this.syncBackend();
  }

  getClipsUsingAsset(assetId: string): Clip[] {
    const clips: Clip[] = [];
    for (const track of this.project.tracks) {
      for (const clip of track.clips) {
        if (clip.asset_id === assetId) {
          clips.push(clip);
        }
      }
    }
    return clips;
  }

  removeAsset(assetId: string, recordHistory: boolean = true) {
    const assetIndex = this.project.assets.findIndex((a) => a.id === assetId);
    if (assetIndex === -1) return;
    const deletedAsset = this.project.assets[assetIndex];

    // Find all clips across tracks that reference this asset
    const affectedTracksClips: { trackId: string; clips: Clip[] }[] = [];
    for (const track of this.project.tracks) {
      if (track.clips.some((c) => c.asset_id === assetId)) {
        affectedTracksClips.push({
          trackId: track.id,
          clips: [...track.clips],
        });
      }
    }

    const removeAction = () => {
      this.project.assets.splice(assetIndex, 1);
      for (const track of this.project.tracks) {
        track.clips = track.clips.filter((c) => c.asset_id !== assetId);
      }
      if (this.selectedClip && this.selectedClip.asset_id === assetId) {
        this.selectedClipId = null;
      }
      if (this.selectedAssetId === assetId) {
        this.selectedAssetId = null;
      }
      this.syncBackend();
    };

    const restoreAction = () => {
      this.project.assets.splice(assetIndex, 0, deletedAsset);
      for (const saved of affectedTracksClips) {
        const track = this.project.tracks.find((t) => t.id === saved.trackId);
        if (track) {
          track.clips = [...saved.clips];
        }
      }
      this.selectedAssetId = deletedAsset.id;
      this.syncBackend();
    };

    if (recordHistory) {
      const cmd: Command = {
        id: `del-asset-${assetId}-${Date.now()}`,
        description: `Remove Media ${deletedAsset.file_name}`,
        execute: removeAction,
        undo: restoreAction,
        redo: removeAction,
      };
      history.execute(cmd);
    } else {
      removeAction();
    }
  }

  deleteSelectedAsset() {
    if (!this.selectedAssetId) return;
    const asset = this.selectedAsset;
    if (!asset) return;
    const usedClips = this.getClipsUsingAsset(asset.id);
    if (usedClips.length > 0) {
      const confirmed = window.confirm(
        `"${asset.file_name}" is currently used in ${usedClips.length} clip(s) on the timeline. Removing it will also remove those clips from the timeline.\n\nDo you want to proceed?`
      );
      if (!confirmed) return;
    }
    this.removeAsset(asset.id);
  }
}

export const projectState = new ProjectState();
