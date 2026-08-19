<script lang="ts">
  import { playback } from '../../state/playback.svelte';
  import { projectState } from '../../state/project.svelte';
  import { renderTimelineFrameIPC } from '../../lib/tauri/ipc';
  import {
    Play,
    Pause,
    SkipBack,
    SkipForward,
    ChevronDown,
    Crop,
    Sliders,
    Maximize2,
    Volume2,
    VolumeX,
    Zap,
    Sparkles,
    Film,
    FileVideo
  } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';
  import type { Clip } from '../../lib/types';

  let canvasRef = $state<HTMLCanvasElement | null>(null);
  let isFullscreen = $state(false);
  let viewportContainerRef = $state<HTMLDivElement | null>(null);
  let masterVolume = $state(0.75);
  let selectedAspect = $state('16 : 9');
  let activeFallbackClip = $state<Clip | null>(null);

  // Fast in-memory frame cache
  const frontendFrameCache = new Map<number, ImageData>();
  const MAX_FRONTEND_CACHE = 45;
  let sharedBuffer: Uint8ClampedArray | null = null;
  let sharedImageData: ImageData | null = null;
  let offscreenCanvas: HTMLCanvasElement | null = null;

  let lastRenderedFrame = -1;
  let renderPending = false;

  const fps = $derived(projectState.project.fps || 30);
  const totalDurationFrames = $derived.by(() => {
    let max = projectState.project.duration_frames || 600;
    for (const t of projectState.project.tracks) {
      for (const c of t.clips) {
        if (c.start_in_timeline + c.duration > max) {
          max = c.start_in_timeline + c.duration;
        }
      }
    }
    return max;
  });

  const currentActiveClip = $derived.by(() => {
    const currentFrame = Math.round(playback.currentFrame);
    const anyVideoSolo = projectState.project.tracks.some(
      (t) => t.track_type === 'video' && t.solo
    );
    for (let i = projectState.project.tracks.length - 1; i >= 0; i--) {
      const track = projectState.project.tracks[i];
      if (track.track_type === 'video') {
        if (anyVideoSolo && !track.solo) continue;
        if (track.muted) continue;
        const found = track.clips.find(
          (c) => currentFrame >= c.start_in_timeline && currentFrame < c.start_in_timeline + c.duration
        );
        if (found) return found;
      }
    }
    return null;
  });

  const progressRatio = $derived(
    Math.max(0, Math.min(1, playback.currentFrame / (totalDurationFrames || 1)))
  );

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

    const activeClip = currentActiveClip;

    if (!activeClip) {
      activeFallbackClip = null;
      // Minimal clean dark background
      ctx.fillStyle = '#06070a';
      ctx.fillRect(0, 0, width, height);
      return;
    }

    // Check frontend cache
    const cachedImg = frontendFrameCache.get(currentFrame);
    if (cachedImg && !playback.isFastScrubbing) {
      if (cachedImg.width === width && cachedImg.height === height) {
        ctx.putImageData(cachedImg, 0, 0);
        activeFallbackClip = null;
        return;
      }
    }

    const isFast = playback.isFastScrubbing;
    const reqWidth = isFast ? Math.round(width / 2) : width;
    const reqHeight = isFast ? Math.round(height / 2) : height;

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
            if (!offscreenCanvas) offscreenCanvas = document.createElement('canvas');
            offscreenCanvas.width = rendered.width;
            offscreenCanvas.height = rendered.height;
            const offCtx = offscreenCanvas.getContext('2d');
            if (offCtx) {
              offCtx.putImageData(imgData, 0, 0);
              ctx.imageSmoothingEnabled = true;
              ctx.drawImage(offscreenCanvas, 0, 0, width, height);
            }
          }
          activeFallbackClip = null;
          return;
        }
      }
    } catch {
      // Fallback
    }

    // Fallback graphic for active clip
    activeFallbackClip = activeClip;
    ctx.fillStyle = '#06070a';
    ctx.fillRect(0, 0, width, height);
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

  function handleScrubberClick(e: MouseEvent) {
    const target = e.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    playback.seek(ratio * totalDurationFrames);
  }

  $effect(() => {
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

<div class="monitor-container" bind:this={viewportContainerRef}>
  <!-- Preview Viewport Canvas -->
  <div class="viewport-wrapper">
    <canvas 
      bind:this={canvasRef} 
      width={720} 
      height={405}
      class="preview-canvas"
    ></canvas>

    {#if !currentActiveClip}
      <div class="empty-preview-overlay">
        <div class="empty-preview-badge">
          <Film size={14} class="empty-preview-icon" />
          <span class="empty-preview-text">NO MEDIA AT PLAYHEAD</span>
        </div>
      </div>
    {:else if activeFallbackClip}
      <div class="empty-preview-overlay">
        <div class="fallback-preview-card">
          <FileVideo size={16} class="empty-preview-icon" />
          <span class="fallback-title">{activeFallbackClip.name}</span>
          <span class="fallback-frame">Frame {Math.round(playback.currentFrame)}</span>
        </div>
      </div>
    {/if}
  </div>

  <!-- Bottom Floating Control Capsule Bar -->
  <div class="floating-controls-bar">
    <!-- Aspect Ratio Pill -->
    <button class="aspect-pill" title="Aspect Ratio">
      <span>{selectedAspect}</span>
      <ChevronDown size={11} />
    </button>

    <!-- Center Playback Capsule -->
    <div class="playback-capsule">
      <button class="pill-action-btn" onclick={() => playback.seek(0)} title="Rewind (Home)">
        <SkipBack size={13} />
      </button>

      <button 
        class="play-circle-btn" 
        onclick={() => playback.togglePlay()}
        title="Play / Pause (Space)"
      >
        {#if playback.isPlaying}
          <Pause size={13} />
        {:else}
          <Play size={13} fill="currentColor" style="margin-left: 2px;" />
        {/if}
      </button>

      <button class="pill-action-btn" onclick={() => playback.stepForward(1)} title="Step 1 Frame (Right Arrow)">
        <SkipForward size={13} />
      </button>

      <!-- Timecode -->
      <div class="timecode-badge">
        <span class="time-current">{framesToTimecode(playback.currentFrame, fps)}</span>
        <span class="time-sep">/</span>
        <span class="time-total">{framesToTimecode(totalDurationFrames, fps)}</span>
      </div>

      <!-- Scrubber Bar -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="scrubber-track" onclick={handleScrubberClick}>
        <div class="scrubber-fill" style="width: {progressRatio * 100}%;"></div>
        <div class="scrubber-handle" style="left: {progressRatio * 100}%;"></div>
      </div>
    </div>

    <!-- Right Tools Pill -->
    <div class="tools-pill">
      <div class="quality-tag" title="Rendering Mode">
        {#if playback.isFastScrubbing}
          <Zap size={11} />
          <span>Draft 320p</span>
        {:else}
          <Sparkles size={11} />
          <span>1080p</span>
        {/if}
      </div>

      <button class="tool-btn" onclick={toggleFullscreen} title="Fullscreen">
        <Maximize2 size={13} />
      </button>
    </div>
  </div>

  <!-- Floating Vertical Volume Capsule on Right -->
  <aside class="floating-volume-capsule" title="Master Volume">
    <button class="vol-btn" onclick={() => masterVolume = Math.min(1, masterVolume + 0.1)}>
      <Volume2 size={13} />
    </button>

    <div class="vertical-slider-track">
      <div class="vertical-slider-fill" style="height: {masterVolume * 100}%;"></div>
      <div class="vertical-slider-thumb" style="bottom: {masterVolume * 100}%;"></div>
      <input 
        type="range" 
        min="0" 
        max="1" 
        step="0.05" 
        bind:value={masterVolume} 
        class="hidden-range-slider"
      />
    </div>

    <button class="vol-btn" onclick={() => masterVolume = 0}>
      <VolumeX size={13} />
    </button>
  </aside>
</div>

<style>
  .monitor-container {
    position: relative;
    width: 100%;
    height: 100%;
    background: var(--bg-panel);
    border-radius: var(--radius-xl);
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .viewport-wrapper {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #06070a;
  }

  .preview-canvas {
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }

  /* Floating Bottom Controls Bar */
  .floating-controls-bar {
    position: absolute;
    bottom: 14px;
    left: 16px;
    right: 56px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    z-index: 40;
    pointer-events: auto;
  }

  .aspect-pill {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px 12px;
    background: rgba(23, 25, 32, 0.9);
    backdrop-filter: blur(12px);
    border: none;
    border-radius: var(--radius-full);
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .aspect-pill:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .playback-capsule {
    flex: 1;
    max-width: 420px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 12px;
    background: rgba(23, 25, 32, 0.9);
    backdrop-filter: blur(12px);
    border-radius: var(--radius-full);
  }

  .pill-action-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    border-radius: var(--radius-full);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .pill-action-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  .play-circle-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    background: var(--bg-surface-hover);
    border: none;
    color: #ffffff;
    border-radius: 50%;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .play-circle-btn:hover {
    background: #ffffff;
    color: #000000;
  }

  .timecode-badge {
    display: flex;
    align-items: center;
    gap: 4px;
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-muted);
    white-space: nowrap;
  }

  .time-current {
    color: var(--text-primary);
    font-weight: 600;
  }

  .time-sep {
    color: var(--text-muted);
  }

  .scrubber-track {
    position: relative;
    flex: 1;
    height: 4px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-full);
    cursor: pointer;
  }

  .scrubber-fill {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: #ffffff;
    border-radius: var(--radius-full);
  }

  .scrubber-handle {
    position: absolute;
    top: 50%;
    width: 12px;
    height: 8px;
    background: #ffffff;
    border-radius: var(--radius-full);
    transform: translate(-50%, -50%);
  }

  .tools-pill {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 8px;
    background: rgba(23, 25, 32, 0.9);
    backdrop-filter: blur(12px);
    border-radius: var(--radius-full);
  }

  .quality-tag {
    display: flex;
    align-items: center;
    gap: 4px;
    font-family: var(--font-mono);
    font-size: 9px;
    color: var(--text-muted);
    padding: 0 4px;
  }

  .tool-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    border-radius: var(--radius-full);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .tool-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  /* Right Floating Vertical Volume Capsule */
  .floating-volume-capsule {
    position: absolute;
    right: 14px;
    bottom: 25%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 8px 5px;
    background: rgba(23, 25, 32, 0.9);
    backdrop-filter: blur(12px);
    border-radius: var(--radius-full);
    z-index: 40;
  }

  .vol-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .vol-btn:hover {
    color: var(--text-primary);
  }

  .vertical-slider-track {
    position: relative;
    width: 4px;
    height: 56px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-full);
    overflow: hidden;
  }

  .vertical-slider-fill {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    background: #ffffff;
    border-radius: var(--radius-full);
  }

  .vertical-slider-thumb {
    position: absolute;
    left: 50%;
    width: 10px;
    height: 10px;
    background: #ffffff;
    border-radius: 50%;
    transform: translate(-50%, 50%);
  }

  .hidden-range-slider {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }

  /* Empty / Fallback Preview Overlays */
  .empty-preview-overlay {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
    z-index: 10;
  }

  .empty-preview-badge {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 14px;
    background: rgba(18, 20, 26, 0.75);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: var(--radius-full);
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.4);
    animation: fadeIn 0.15s ease-out;
  }

  :global(.empty-preview-icon) {
    color: var(--text-muted);
    opacity: 0.7;
    flex-shrink: 0;
  }

  .empty-preview-text {
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.08em;
    color: rgba(255, 255, 255, 0.35);
    user-select: none;
  }

  .fallback-preview-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 12px 20px;
    background: rgba(18, 20, 26, 0.85);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-md);
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);
    animation: fadeIn 0.15s ease-out;
  }

  .fallback-title {
    font-family: var(--font-sans);
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .fallback-frame {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
  }

  @keyframes fadeIn {
    from {
      opacity: 0;
      transform: scale(0.97);
    }
    to {
      opacity: 1;
      transform: scale(1);
    }
  }
</style>
