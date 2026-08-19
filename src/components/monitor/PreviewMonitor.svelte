<script lang="ts">
  import { playback } from '../../state/playback.svelte';
  import { projectState } from '../../state/project.svelte';
  import { history } from '../../state/history.svelte';
  import { renderTimelineFrameIPC, setMasterVolumeIPC } from '../../lib/tauri/ipc';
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
    FileVideo,
    RotateCw
  } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';
  import type { Clip } from '../../lib/types';

  let canvasRef = $state<HTMLCanvasElement | null>(null);
  let isFullscreen = $state(false);
  let viewportContainerRef = $state<HTMLDivElement | null>(null);
  let masterVolume = $state(0.75);
  let selectedAspect = $state('16 : 9');
  let activeFallbackClip = $state<Clip | null>(null);

  // Gizmo State
  let gizmoDragMode = $state<'none' | 'move' | 'scale-tl' | 'scale-tr' | 'scale-bl' | 'scale-br' | 'rotate'>('none');
  let gizmoDragStartX = 0;
  let gizmoDragStartY = 0;
  let gizmoOrigX = 0;
  let gizmoOrigY = 0;
  let gizmoOrigScaleX = 1;
  let gizmoOrigScaleY = 1;
  let gizmoOrigRot = 0;
  let gizmoCenterCanvasX = 0;
  let gizmoCenterCanvasY = 0;
  let gizmoStartAngle = 0;

  const selectedVideoClip = $derived.by(() => {
    const sel = projectState.selectedClip;
    if (!sel) return null;
    const found = projectState.findClipAndTrack(sel.id);
    if (found && found.track.track_type === 'video') {
      return sel;
    }
    return null;
  });

  const isClipActiveAtPlayhead = $derived.by(() => {
    if (!selectedVideoClip) return false;
    const cur = Math.round(playback.currentFrame);
    return (
      cur >= selectedVideoClip.start_in_timeline &&
      cur < selectedVideoClip.start_in_timeline + selectedVideoClip.duration
    );
  });

  function handleGizmoMouseDown(
    e: MouseEvent,
    mode: 'move' | 'scale-tl' | 'scale-tr' | 'scale-bl' | 'scale-br' | 'rotate'
  ) {
    if (!selectedVideoClip || !canvasRef) return;
    e.stopPropagation();
    e.preventDefault();

    gizmoDragMode = mode;
    gizmoDragStartX = e.clientX;
    gizmoDragStartY = e.clientY;

    const t = selectedVideoClip.transform;
    gizmoOrigX = t.x;
    gizmoOrigY = t.y;
    gizmoOrigScaleX = t.scale_x;
    gizmoOrigScaleY = t.scale_y;
    gizmoOrigRot = t.rotation;

    const rect = canvasRef.getBoundingClientRect();
    gizmoCenterCanvasX =
      rect.left + rect.width / 2 + (t.x / (canvasRef.width || 720)) * rect.width;
    gizmoCenterCanvasY =
      rect.top + rect.height / 2 + (t.y / (canvasRef.height || 405)) * rect.height;

    gizmoStartAngle =
      Math.atan2(e.clientY - gizmoCenterCanvasY, e.clientX - gizmoCenterCanvasX) *
      (180 / Math.PI);

    window.addEventListener('mousemove', handleGizmoMouseMove);
    window.addEventListener('mouseup', handleGizmoMouseUp);
  }

  function handleGizmoMouseMove(e: MouseEvent) {
    if (gizmoDragMode === 'none' || !selectedVideoClip || !canvasRef) return;

    const rect = canvasRef.getBoundingClientRect();
    const scaleFactorX = (canvasRef.width || 720) / (rect.width || 1);
    const scaleFactorY = (canvasRef.height || 405) / (rect.height || 1);

    if (gizmoDragMode === 'move') {
      const dx = (e.clientX - gizmoDragStartX) * scaleFactorX;
      const dy = (e.clientY - gizmoDragStartY) * scaleFactorY;
      selectedVideoClip.transform.x = Math.round(gizmoOrigX + dx);
      selectedVideoClip.transform.y = Math.round(gizmoOrigY + dy);
      projectState.syncBackend();
      lastRenderedFrame = -1;
    } else if (gizmoDragMode.startsWith('scale')) {
      const origDist = Math.hypot(
        gizmoDragStartX - gizmoCenterCanvasX,
        gizmoDragStartY - gizmoCenterCanvasY
      );
      const currDist = Math.hypot(
        e.clientX - gizmoCenterCanvasX,
        e.clientY - gizmoCenterCanvasY
      );
      const ratio = currDist / Math.max(origDist, 1);

      const nextScaleX = Math.max(0.05, Math.min(10, gizmoOrigScaleX * ratio));
      const nextScaleY = Math.max(0.05, Math.min(10, gizmoOrigScaleY * ratio));

      selectedVideoClip.transform.scale_x = Number(nextScaleX.toFixed(3));
      selectedVideoClip.transform.scale_y = Number(nextScaleY.toFixed(3));
      projectState.syncBackend();
      lastRenderedFrame = -1;
    } else if (gizmoDragMode === 'rotate') {
      const currentAngle =
        Math.atan2(e.clientY - gizmoCenterCanvasY, e.clientX - gizmoCenterCanvasX) *
        (180 / Math.PI);
      let diff = currentAngle - gizmoStartAngle;
      let nextRot = (gizmoOrigRot + diff) % 360;
      if (nextRot < 0) nextRot += 360;
      if (e.shiftKey) {
        nextRot = Math.round(nextRot / 15) * 15;
      }
      selectedVideoClip.transform.rotation = Math.round(nextRot);
      projectState.syncBackend();
      lastRenderedFrame = -1;
    }
  }

  function handleGizmoMouseUp() {
    if (gizmoDragMode !== 'none' && selectedVideoClip) {
      const clipId = selectedVideoClip.id;
      const oldT = {
        x: gizmoOrigX,
        y: gizmoOrigY,
        scale_x: gizmoOrigScaleX,
        scale_y: gizmoOrigScaleY,
        rotation: gizmoOrigRot,
        opacity: selectedVideoClip.transform.opacity,
      };
      const newT = { ...selectedVideoClip.transform };

      if (
        oldT.x !== newT.x ||
        oldT.y !== newT.y ||
        oldT.scale_x !== newT.scale_x ||
        oldT.scale_y !== newT.scale_y ||
        oldT.rotation !== newT.rotation
      ) {
        history.execute({
          id: `gizmo-transform-${clipId}-${Date.now()}`,
          description: `Transform ${selectedVideoClip.name}`,
          execute: () => {
            projectState.updateClipTransform(clipId, newT, false);
          },
          undo: () => {
            projectState.updateClipTransform(clipId, oldT, false);
          },
          redo: () => {
            projectState.updateClipTransform(clipId, newT, false);
          },
        });
      }
    }

    gizmoDragMode = 'none';
    window.removeEventListener('mousemove', handleGizmoMouseMove);
    window.removeEventListener('mouseup', handleGizmoMouseUp);
  }

  function handleMasterVolumeChange(val: number) {
    masterVolume = Math.max(0, Math.min(1, val));
    setMasterVolumeIPC(masterVolume).catch(() => {});
  }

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
    {#if selectedVideoClip && isClipActiveAtPlayhead}
      <!-- Interactive On-Screen Transform Gizmo -->
      <div 
        class="transform-gizmo-box"
        style="
          left: calc(50% + {selectedVideoClip.transform.x}px);
          top: calc(50% + {selectedVideoClip.transform.y}px);
          width: calc(100% * {selectedVideoClip.transform.scale_x});
          height: calc(100% * {selectedVideoClip.transform.scale_y});
          transform: translate(-50%, -50%) rotate({selectedVideoClip.transform.rotation}deg);
        "
        onmousedown={(e) => handleGizmoMouseDown(e, 'move')}
        role="presentation"
      >
        <!-- Center Move Anchor -->
        <div class="gizmo-center-anchor" title="Drag to move"></div>

        <!-- Rotation Stem and Handle -->
        <div 
          class="gizmo-rotation-stem"
          onmousedown={(e) => handleGizmoMouseDown(e, 'rotate')}
          role="presentation"
        >
          <div class="gizmo-rotation-handle" title="Drag to rotate">
            <RotateCw size={8} color="#000" />
          </div>
        </div>

        <!-- 4 Corner Scale Handles -->
        <div 
          class="gizmo-corner-handle top-left"
          title="Drag to scale"
          onmousedown={(e) => handleGizmoMouseDown(e, 'scale-tl')}
          role="presentation"
        ></div>
        <div 
          class="gizmo-corner-handle top-right"
          title="Drag to scale"
          onmousedown={(e) => handleGizmoMouseDown(e, 'scale-tr')}
          role="presentation"
        ></div>
        <div 
          class="gizmo-corner-handle bottom-left"
          title="Drag to scale"
          onmousedown={(e) => handleGizmoMouseDown(e, 'scale-bl')}
          role="presentation"
        ></div>
        <div 
          class="gizmo-corner-handle bottom-right"
          title="Drag to scale"
          onmousedown={(e) => handleGizmoMouseDown(e, 'scale-br')}
          role="presentation"
        ></div>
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
    <button class="vol-btn" onclick={() => handleMasterVolumeChange(masterVolume + 0.1)}>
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
        oninput={() => handleMasterVolumeChange(masterVolume)}
        class="hidden-range-slider"
      />
    </div>

    <button class="vol-btn" onclick={() => handleMasterVolumeChange(0)}>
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

  /* Transform Gizmo Overlay */
  .transform-gizmo-box {
    position: absolute;
    border: 1.5px dashed rgba(255, 255, 255, 0.85);
    box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.4), inset 0 0 0 1px rgba(0, 0, 0, 0.4);
    box-sizing: border-box;
    cursor: move;
    z-index: 30;
    pointer-events: auto;
  }

  .gizmo-center-anchor {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 6px;
    height: 6px;
    background: #ffffff;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    box-shadow: 0 0 4px rgba(0, 0, 0, 0.8);
    pointer-events: none;
  }

  .gizmo-rotation-stem {
    position: absolute;
    left: 50%;
    top: -24px;
    width: 1px;
    height: 24px;
    background: rgba(255, 255, 255, 0.8);
    transform: translateX(-50%);
    display: flex;
    justify-content: center;
    cursor: grab;
  }

  .gizmo-rotation-handle {
    position: absolute;
    top: -12px;
    width: 18px;
    height: 18px;
    background: #ffffff;
    border: 1px solid rgba(0, 0, 0, 0.3);
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.6);
    cursor: grab;
    transition: transform 0.1s ease;
  }

  .gizmo-rotation-handle:hover {
    transform: scale(1.2);
  }

  .gizmo-corner-handle {
    position: absolute;
    width: 10px;
    height: 10px;
    background: #ffffff;
    border: 1px solid rgba(0, 0, 0, 0.3);
    border-radius: 2px;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.6);
    transition: transform 0.1s ease;
  }

  .gizmo-corner-handle:hover {
    transform: scale(1.3);
  }

  .gizmo-corner-handle.top-left {
    left: -5px;
    top: -5px;
    cursor: nwse-resize;
  }

  .gizmo-corner-handle.top-right {
    right: -5px;
    top: -5px;
    cursor: nesw-resize;
  }

  .gizmo-corner-handle.bottom-left {
    left: -5px;
    bottom: -5px;
    cursor: nesw-resize;
  }

  .gizmo-corner-handle.bottom-right {
    right: -5px;
    bottom: -5px;
    cursor: nwse-resize;
  }
</style>
