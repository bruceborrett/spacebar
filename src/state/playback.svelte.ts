import { framesToTimecode } from '../lib/timecode';

export class PlaybackState {
  currentFrame = $state(0);
  isPlaying = $state(false);
  playbackSpeed = $state(1.0);
  zoomLevel = $state(2.5); // pixels per frame
  activeTool = $state<'select' | 'cut' | 'trim'>('select');
  inPoint = $state<number | null>(null);
  outPoint = $state<number | null>(null);
  fps = $state(30);

  currentTimecode = $derived(framesToTimecode(this.currentFrame, this.fps));

  private animationFrameId: number | null = null;
  private lastTimestamp: number = 0;

  play() {
    if (this.isPlaying) return;
    this.isPlaying = true;
    this.lastTimestamp = performance.now();
    this.loop();
  }

  pause() {
    this.isPlaying = false;
    if (this.animationFrameId !== null) {
      cancelAnimationFrame(this.animationFrameId);
      this.animationFrameId = null;
    }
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
