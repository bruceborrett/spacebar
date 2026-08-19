<script lang="ts">
  import { playback } from '../../state/playback.svelte';
  import { projectState } from '../../state/project.svelte';
  import { renderTimelineFrameIPC, getAssetMediaUrl } from '../../lib/tauri/ipc';
  import { Play, Pause, SkipBack, SkipForward, Maximize2, Sparkles, Zap } from '@lucide/svelte';
  import type { Clip } from '../../lib/types';

  let canvasRef = $state<HTMLCanvasElement | null>(null);
  let videoPlayerRef = $state<HTMLVideoElement | null>(null);
  let currentLoadedSrc = $state<string>('');
  let hasActiveMedia = $state<boolean>(false);
  let isFullscreen = $state(false);
  let viewportContainerRef = $state<HTMLDivElement | null>(null);

  // Fast in-memory frame cache to eliminate decode latency on repeated/scrubbed frames
  const frontendFrameCache = new Map<number, ImageData>();
  const MAX_FRONTEND_CACHE = 45;
  let sharedBuffer: Uint8ClampedArray | null = null;
  let sharedImageData: ImageData | null = null;
  let offscreenCanvas: HTMLCanvasElement | null = null;

  let lastRenderedFrame = -1;
  let renderPending = false;

  function handleVideoTimeUpdate() {
    if (!videoPlayerRef || !playback.isPlaying) return;
    const currentFrame = Math.round(playback.currentFrame);
    let activeClip: Clip | null = null;
    for (const track of projectState.project.tracks) {
      if (track.track_type === 'video' && !track.muted) {
        const found = track.clips.find(
          (c) => currentFrame >= c.start_in_timeline && currentFrame < c.start_in_timeline + c.duration
        );
        if (found) {
          activeClip = found;
          break;
        }
      }
    }
    if (activeClip) {
      const asset = projectState.project.assets.find((a) => a.id === activeClip.asset_id);
      const fps = asset?.fps || playback.fps || 30;
      const clipFrame = (videoPlayerRef.currentTime * fps) - activeClip.source_in;
      const newTimelineFrame = activeClip.start_in_timeline + (clipFrame / activeClip.speed);
      if (newTimelineFrame >= activeClip.start_in_timeline + activeClip.duration) {
        playback.currentFrame = activeClip.start_in_timeline + activeClip.duration;
      }
    }
  }

  async function renderCurrentFrame() {
    if (!canvasRef) return;
    const ctx = canvasRef.getContext('2d');
    if (!ctx) return;

    const currentFrame = Math.round(playback.currentFrame);
    if (currentFrame === lastRenderedFrame && !playback.isFastScrubbing && !playback.isPlaying) {
      return;
    }
    lastRenderedFrame = currentFrame;

    const width = canvasRef.width;
    const height = canvasRef.height;

    // Check if there is an active clip at current playhead
    let activeClip = null;
    for (const track of projectState.project.tracks) {
      if (track.track_type === 'video' && !track.muted) {
        const found = track.clips.find(
          (c) => currentFrame >= c.start_in_timeline && currentFrame < c.start_in_timeline + c.duration
        );
        if (found) {
          activeClip = found;
          break;
        }
      }
    }

    if (!activeClip) {
      hasActiveMedia = false;
      if (videoPlayerRef && !videoPlayerRef.paused) {
        videoPlayerRef.pause();
      }
      // Clear background & draw grid
      ctx.clearRect(0, 0, width, height);
      ctx.fillStyle = '#0a0a0c';
      ctx.fillRect(0, 0, width, height);
      drawFramingGrid(ctx, width, height);

      ctx.fillStyle = '#4b5563';
      ctx.font = '13px "JetBrains Mono", monospace';
      ctx.textAlign = 'center';
      ctx.fillText('NO MEDIA AT PLAYHEAD', width / 2, height / 2);
      return;
    }

    // Direct LosslessCut-Style HTML5 Video Engine (GPU/Compositor native playback)
    const asset = projectState.project.assets.find((a) => a.id === activeClip.asset_id);
    const mediaPath = asset?.proxy_path || asset?.file_path;
    const mediaUrl = mediaPath ? getAssetMediaUrl(mediaPath) : '';
    const assetFps = asset?.fps || 30;
    const sourceSecs = Math.max(0, ((currentFrame - activeClip.start_in_timeline) * activeClip.speed + activeClip.source_in) / assetFps);

    if (videoPlayerRef && mediaUrl && asset?.has_video) {
      hasActiveMedia = true;
      if (currentLoadedSrc !== mediaUrl) {
        currentLoadedSrc = mediaUrl;
        videoPlayerRef.src = mediaUrl;
        videoPlayerRef.load();
      }

      if (playback.isPlaying) {
        if (videoPlayerRef.paused) {
          videoPlayerRef.playbackRate = playback.playbackSpeed;
          videoPlayerRef.currentTime = sourceSecs;
          videoPlayerRef.play().catch(() => {});
        }
      } else {
        if (!videoPlayerRef.paused) {
          videoPlayerRef.pause();
        }
        if (Math.abs(videoPlayerRef.currentTime - sourceSecs) > 0.03) {
          videoPlayerRef.currentTime = sourceSecs;
        }
      }

      // Clear overlay canvas so the native video underneath is 100% visible
      ctx.clearRect(0, 0, width, height);
      return;
    }

    hasActiveMedia = false;

    // Check frontend in-memory cache for fallback
    const cachedImg = frontendFrameCache.get(currentFrame);
    if (cachedImg && !playback.isFastScrubbing) {
      if (cachedImg.width === width && cachedImg.height === height) {
        ctx.putImageData(cachedImg, 0, 0);
        return;
      }
    }

    // Adaptive Scrubbing Downsampler (Phase 2):
    const isFast = playback.isFastScrubbing;
    const reqWidth = isFast ? Math.round(width / 2) : width;
    const reqHeight = isFast ? Math.round(height / 2) : height;

    // Fallback: Try fetching pre-decoded native video frame from Rust backend
    try {
      const rendered = await renderTimelineFrameIPC(currentFrame, reqWidth, reqHeight);

      if (rendered.has_media && rendered.image_data_base64) {
        const binStr = atob(rendered.image_data_base64);
        const len = binStr.length;
        const expected = rendered.width * rendered.height * 4;

        if (len === expected) {
          if (!sharedBuffer || sharedBuffer.length !== len) {
            sharedBuffer = new Uint8ClampedArray(len);
            sharedImageData = new ImageData(sharedBuffer, rendered.width, rendered.height);
          }
          for (let i = 0; i < len; i++) {
            sharedBuffer[i] = binStr.charCodeAt(i);
          }
          const imgData = sharedImageData;
          if (!imgData) return;

          if (rendered.width === width && rendered.height === height) {
            ctx.putImageData(imgData, 0, 0);

            if (!isFast) {
              if (frontendFrameCache.size >= MAX_FRONTEND_CACHE) {
                const firstKey = frontendFrameCache.keys().next().value;
                if (firstKey !== undefined) frontendFrameCache.delete(firstKey);
              }
              const copyBuf = new Uint8ClampedArray(sharedBuffer);
              frontendFrameCache.set(currentFrame, new ImageData(copyBuf, width, height));
            }
          } else {
            if (!offscreenCanvas) {
              offscreenCanvas = document.createElement('canvas');
            }
            offscreenCanvas.width = rendered.width;
            offscreenCanvas.height = rendered.height;
            const offCtx = offscreenCanvas.getContext('2d');
            if (offCtx) {
              offCtx.putImageData(imgData, 0, 0);
              ctx.imageSmoothingEnabled = true;
              ctx.drawImage(offscreenCanvas, 0, 0, width, height);
            }
          }
          return;
        }
      }
    } catch {
      // Fallback to simulation mode below
    }

    // Fallback simulation mode
    ctx.fillStyle = '#0a0a0c';
    ctx.fillRect(0, 0, width, height);
    drawFramingGrid(ctx, width, height);

    const hue = (parseInt(activeClip.id.slice(-3), 16) || 210) % 360;
    ctx.fillStyle = `hsl(${hue}, 60%, 25%)`;
    ctx.fillRect(40, 30, width - 80, height - 60);

    ctx.fillStyle = '#ffffff';
    ctx.font = '600 16px Inter, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText(activeClip.name, width / 2, height / 2 - 10);

    ctx.fillStyle = 'rgba(255, 255, 255, 0.6)';
    ctx.font = '12px "JetBrains Mono", monospace';
    ctx.fillText(
      `Frame ${currentFrame} | Trim: ${activeClip.source_in + (currentFrame - activeClip.start_in_timeline)}f`,
      width / 2,
      height / 2 + 16
    );
  }

  function drawFramingGrid(ctx: CanvasRenderingContext2D, width: number, height: number) {
    ctx.strokeStyle = '#181a20';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(width / 2, 0);
    ctx.lineTo(width / 2, height);
    ctx.moveTo(0, height / 2);
    ctx.lineTo(width, height / 2);
    ctx.stroke();
  }

  function toggleFullscreen() {
    if (!viewportContainerRef) return;
    if (!document.fullscreenElement) {
      viewportContainerRef.requestFullscreen().catch(() => {});
      isFullscreen = true;
    } else {
      document.exitFullscreen().catch(() => {});
      isFullscreen = false;
    }
  }

  // Reactive effect when playhead, scrub state, or project clips change
  $effect(() => {
    // track dependencies
    const rounded = Math.round(playback.currentFrame);
    const _tracks = projectState.project.tracks;
    const _fastScrub = playback.isFastScrubbing;
    const _playing = playback.isPlaying;

    if ((rounded !== lastRenderedFrame || _fastScrub || _playing) && !renderPending) {
      renderPending = true;
      requestAnimationFrame(async () => {
        await renderCurrentFrame();
        renderPending = false;
      });
    }
  });
</script>

<div class="monitor-panel">
  <div class="monitor-header">
    <div class="monitor-title">
      <span>PROGRAM MONITOR</span>
      <span class="res-tag">{playback.isFastScrubbing ? '320p Draft' : '1080p Preview'}</span>
    </div>
    <div class="monitor-actions">
      <button class="icon-btn" onclick={toggleFullscreen} title="Full Screen">
        <Maximize2 size={13} />
      </button>
    </div>
  </div>

  <div class="viewport-container" bind:this={viewportContainerRef}>
    <div class="viewport-aspect">
      <video
        bind:this={videoPlayerRef}
        class="preview-video"
        class:hidden={!hasActiveMedia}
        playsinline
        muted={true}
        preload="auto"
        ontimeupdate={handleVideoTimeUpdate}
      ></video>
      <canvas 
        bind:this={canvasRef} 
        width={640} 
        height={360}
        class="preview-canvas"
        class:overlay={hasActiveMedia}
      ></canvas>
    </div>
  </div>

  <div class="monitor-controls">
    <div class="timecode-display">
      <span class="timecode-value">{playback.currentTimecode}</span>
      <span class="fps-value">/ {Math.round(playback.currentFrame)}f</span>
    </div>

    <div class="playback-buttons">
      <button 
        class="ctrl-btn" 
        onclick={() => playback.seek(0)}
        title="Go to Start (Home)"
      >
        <SkipBack size={15} />
      </button>
      <button 
        class="ctrl-btn play-btn" 
        onclick={() => playback.togglePlay()}
        title="Play / Pause (Space)"
      >
        {#if playback.isPlaying}
          <Pause size={17} />
        {:else}
          <Play size={17} />
        {/if}
      </button>
      <button 
        class="ctrl-btn" 
        onclick={() => playback.stepForward(1)}
        title="Next Frame (Right Arrow)"
      >
        <SkipForward size={15} />
      </button>
    </div>

    <div class="quality-badge" class:fast-scrub={playback.isFastScrubbing}>
      {#if playback.isFastScrubbing}
        <Zap size={12} class="text-amber" />
        <span class="text-amber">Adaptive Scrub (320p)</span>
      {:else}
        <Sparkles size={12} class="text-cyan" />
        <span>CPU Optimized (Proxy 540p)</span>
      {/if}
    </div>
  </div>
</div>

<style>
  .monitor-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-panel);
    border-right: 1px solid var(--border-subtle);
  }

  .monitor-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    padding: 0 12px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border-subtle);
  }

  .monitor-title {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
  }

  .res-tag {
    font-size: 10px;
    font-family: var(--font-mono);
    color: var(--accent-cyan);
    background: rgba(6, 182, 212, 0.1);
    padding: 1px 5px;
    border-radius: 3px;
  }

  .icon-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: var(--radius-sm);
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
  }

  .icon-btn:hover {
    color: var(--text-primary);
  }

  .viewport-container {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 12px;
    background: #090a0d;
    overflow: hidden;
  }

  .viewport-aspect {
    position: relative;
    width: 100%;
    max-width: 680px;
    aspect-ratio: 16 / 9;
    background: #000000;
    border-radius: var(--radius-sm);
    overflow: hidden;
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.6);
    border: 1px solid var(--border-subtle);
  }

  .preview-video {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
    background: transparent;
  }

  .preview-video.hidden {
    display: none;
  }

  .preview-canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
    object-fit: contain;
  }

  .preview-canvas.overlay {
    pointer-events: none;
    background: transparent;
  }

  .monitor-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 42px;
    padding: 0 16px;
    background: var(--bg-surface);
    border-top: 1px solid var(--border-subtle);
  }

  .timecode-display {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }

  .timecode-value {
    font-family: var(--font-mono);
    font-size: 14px;
    font-weight: 600;
    color: var(--text-primary);
    letter-spacing: 0.05em;
  }

  .fps-value {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
  }

  .playback-buttons {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .ctrl-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    background: var(--bg-panel);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .ctrl-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .play-btn {
    width: 34px;
    height: 34px;
    background: var(--accent-primary);
    border: none;
    color: #ffffff;
    border-radius: var(--radius-full);
    box-shadow: 0 0 12px var(--accent-glow);
  }

  .play-btn:hover {
    background: var(--accent-primary-hover);
  }

  .quality-badge {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 10px;
    color: var(--accent-cyan);
    font-family: var(--font-mono);
  }

  .quality-badge.fast-scrub {
    color: var(--accent-amber);
  }
</style>
