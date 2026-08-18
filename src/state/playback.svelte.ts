import { framesToTimecode } from '../lib/timecode';
import {
  playTimelineIPC,
  pauseTimelineIPC,
  seekTimelineIPC,
  getPlaybackStatusIPC,
} from '../lib/tauri/ipc';

export class PlaybackState {
  currentFrame = $state(0);
  isPlaying = $state(false);
  isScrubbing = $state(false);
  isFastScrubbing = $state(false);
  scrubVelocity = $state(0); // in frames per second
  playbackSpeed = $state(1.0);
  zoomLevel = $state(2.5); // pixels per frame
  activeTool = $state<'select' | 'cut' | 'trim'>('select');
  inPoint = $state<number | null>(null);
  outPoint = $state<number | null>(null);
  fps = $state(30);

  currentTimecode = $derived(framesToTimecode(this.currentFrame, this.fps));

  private animationFrameId: number | null = null;
  private lastTimestamp: number = 0;
  private lastScrubTime: number = 0;
  private lastScrubFrame: number = 0;
  private scrubSettleTimer: ReturnType<typeof setTimeout> | null = null;

  startScrub(initialFrame: number) {
    this.isScrubbing = true;
    this.lastScrubTime = performance.now();
    this.lastScrubFrame = initialFrame;
    this.seek(initialFrame);
  }

  updateScrub(frame: number) {
    const now = performance.now();
    const dtSeconds = (now - this.lastScrubTime) / 1000;
    const dFrames = Math.abs(frame - this.lastScrubFrame);

    if (dtSeconds > 0.01) {
      const velocity = dFrames / dtSeconds;
      this.scrubVelocity = velocity;
      // Phase 2: Detect high scrub velocity (> 15 frames per second mouse movement)
      this.isFastScrubbing = velocity > 15.0;
      this.lastScrubTime = now;
      this.lastScrubFrame = frame;
    }

    this.seek(frame);

    if (this.scrubSettleTimer) clearTimeout(this.scrubSettleTimer);
    this.scrubSettleTimer = setTimeout(() => {
      this.isFastScrubbing = false;
      this.scrubVelocity = 0;
    }, 120);
  }

  endScrub() {
    this.isScrubbing = false;
    this.isFastScrubbing = false;
    this.scrubVelocity = 0;
    if (this.scrubSettleTimer) {
      clearTimeout(this.scrubSettleTimer);
      this.scrubSettleTimer = null;
    }
  }

  async play() {
    if (this.isPlaying) return;
    this.isPlaying = true;
    this.lastTimestamp = performance.now();
    await playTimelineIPC(Math.round(this.currentFrame), this.playbackSpeed);
    this.loop();
  }

  async pause() {
    this.isPlaying = false;
    if (this.animationFrameId !== null) {
      cancelAnimationFrame(this.animationFrameId);
      this.animationFrameId = null;
    }
    await pauseTimelineIPC(Math.round(this.currentFrame));
  }

  togglePlay() {
    if (this.isPlaying) {
      this.pause();
    } else {
      this.play();
    }
  }

  seek(frame: number) {
    this.currentFrame = Math.max(0, Math.round(frame));
    seekTimelineIPC(this.currentFrame);
  }

  stepForward(frames: number = 1) {
    this.seek(this.currentFrame + frames);
  }

  stepBackward(frames: number = 1) {
    this.seek(Math.max(0, this.currentFrame - frames));
  }

  setZoom(zoom: number) {
    this.zoomLevel = Math.max(0.5, Math.min(20, zoom));
  }

  setTool(tool: 'select' | 'cut' | 'trim') {
    this.activeTool = tool;
  }

  private loop = () => {
    if (!this.isPlaying) return;
    const now = performance.now();
    const deltaSeconds = (now - this.lastTimestamp) / 1000;
    this.lastTimestamp = now;

    this.currentFrame += deltaSeconds * this.fps * this.playbackSpeed;
    this.animationFrameId = requestAnimationFrame(this.loop);
  };
}

export const playback = new PlaybackState();

