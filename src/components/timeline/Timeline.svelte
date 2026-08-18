<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { Eye, EyeOff, Lock, Unlock, Volume2, VolumeX, Scissors, ZoomIn, ZoomOut, Magnet } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';
  import type { Clip, Track, AudioPeaks } from '../../lib/types';

  let isScrubbing = $state(false);
  let timelineBodyRef = $state<HTMLDivElement | null>(null);
  let draggingClipId = $state<string | null>(null);
  let dragStartX = $state(0);
  let clipStartFrameAtDrag = $state(0);

  function generateWaveformPath(peaks: AudioPeaks, clip: Clip): string {
    const total = peaks.total_peaks;
    if (!total || total === 0) return '';
    
    const asset = projectState.project.assets.find(a => a.id === clip.asset_id);
    const totalFrames = asset?.duration_frames || (clip.source_out || 300);
    
    const startRatio = Math.max(0, clip.source_in / totalFrames);
    const endRatio = Math.min(1, (clip.source_in + clip.duration) / totalFrames);
    
    const startIdx = Math.floor(startRatio * total);
    const endIdx = Math.max(startIdx + 1, Math.min(total, Math.ceil(endRatio * total)));
    
    const sliceMin = peaks.min_peaks.slice(startIdx, endIdx);
    const sliceMax = peaks.max_peaks.slice(startIdx, endIdx);
    const count = sliceMin.length;
    
    if (count === 0) return '';
    
    const step = Math.max(1, Math.floor(count / 80));
    const pointsTop: string[] = [];
    const pointsBottom: string[] = [];
    
    for (let i = 0; i < count; i += step) {
      const x = (i / (count - 1 || 1)) * 100;
      const maxVal = Math.min(1, Math.max(0.08, sliceMax[i] || 0.1));
      const minVal = Math.max(-1, Math.min(-0.08, sliceMin[i] || -0.1));
      
      const yTop = 20 - maxVal * 17;
      const yBottom = 20 - minVal * 17;
      
      pointsTop.push(`${x.toFixed(1)},${yTop.toFixed(1)}`);
      pointsBottom.unshift(`${x.toFixed(1)},${yBottom.toFixed(1)}`);
    }
    
    return `M ${pointsTop[0]} L ` + pointsTop.join(' L ') + ' L ' + pointsBottom.join(' L ') + ' Z';
  }

  function handleRulerMouseDown(e: MouseEvent) {
    isScrubbing = true;
    updatePlayheadFromMouse(e, true);
    window.addEventListener('mousemove', handleWindowMouseMove);
    window.addEventListener('mouseup', handleWindowMouseUp);
  }

  function handleWindowMouseMove(e: MouseEvent) {
    if (isScrubbing) {
      updatePlayheadFromMouse(e, false);
    } else if (draggingClipId) {
      const deltaX = e.clientX - dragStartX;
      const deltaFrames = deltaX / playback.zoomLevel;
      const newStart = Math.max(0, clipStartFrameAtDrag + deltaFrames);
      projectState.updateClipPosition(draggingClipId, newStart);
    }
  }

  function handleWindowMouseUp() {
    if (isScrubbing) {
      isScrubbing = false;
      playback.endScrub();
    }
    draggingClipId = null;
    window.removeEventListener('mousemove', handleWindowMouseMove);
    window.removeEventListener('mouseup', handleWindowMouseUp);
  }

  function updatePlayheadFromMouse(e: MouseEvent, isInitial: boolean = false) {
    if (!timelineBodyRef) return;
    const rect = timelineBodyRef.getBoundingClientRect();
    const scrollLeft = timelineBodyRef.scrollLeft;
    const offsetX = e.clientX - rect.left + scrollLeft;
    const frame = Math.max(0, offsetX / playback.zoomLevel);
    if (isInitial) {
      playback.startScrub(frame);
    } else {
      playback.updateScrub(frame);
    }
  }

  function handleClipClick(e: MouseEvent, clip: Clip) {
    e.stopPropagation();
    if (playback.activeTool === 'cut') {
      projectState.splitClip(clip.id, playback.currentFrame);
    } else {
      projectState.selectClip(clip.id);
    }
  }

  function handleClipMouseDown(e: MouseEvent, clip: Clip) {
    if (playback.activeTool === 'cut') return;
    e.stopPropagation();
    projectState.selectClip(clip.id);
    draggingClipId = clip.id;
    dragStartX = e.clientX;
    clipStartFrameAtDrag = clip.start_in_timeline;

    window.addEventListener('mousemove', handleWindowMouseMove);
    window.addEventListener('mouseup', handleWindowMouseUp);
  }
</script>

<div class="timeline-container">
  <!-- Timeline Toolbar -->
  <div class="timeline-toolbar">
    <div class="left-controls">
      <span class="toolbar-title">TIMELINE</span>
      <button class="icon-toggle active" title="Snapping (N)">
        <Magnet size={13} />
      </button>
    </div>

    <div class="zoom-controls">
      <button class="zoom-btn" onclick={() => playback.setZoom(playback.zoomLevel - 0.5)} title="Zoom Out">
        <ZoomOut size={13} />
      </button>
      <input 
        type="range" 
        min="0.5" 
        max="10" 
        step="0.1" 
        bind:value={playback.zoomLevel}
        class="zoom-slider"
      />
      <button class="zoom-btn" onclick={() => playback.setZoom(playback.zoomLevel + 0.5)} title="Zoom In">
        <ZoomIn size={13} />
      </button>
    </div>
  </div>

  <!-- Timeline Body -->
  <div class="timeline-wrapper">
    <!-- Left Track Headers Column -->
    <div class="track-headers">
      <div class="ruler-header-spacer"></div>
      {#each projectState.project.tracks as track (track.id)}
        <div class="track-header" class:video-header={track.track_type === 'video'} class:audio-header={track.track_type === 'audio'}>
          <span class="track-name">{track.name}</span>
          <div class="track-controls">
            <button 
              class="track-ctrl-btn" 
              class:muted={track.muted}
              onclick={() => track.muted = !track.muted}
              title={track.muted ? "Unmute Track" : "Mute Track"}
            >
              {#if track.muted}
                <VolumeX size={12} />
              {:else}
                <Volume2 size={12} />
              {/if}
            </button>
            <button 
              class="track-ctrl-btn" 
              class:locked={track.locked}
              onclick={() => track.locked = !track.locked}
              title={track.locked ? "Unlock Track" : "Lock Track"}
            >
              {#if track.locked}
                <Lock size={12} />
              {:else}
                <Unlock size={12} />
              {/if}
            </button>
          </div>
        </div>
      {/each}
    </div>

    <!-- Scrollable Tracks & Ruler Area -->
    <div 
      class="tracks-scroll-area" 
      bind:this={timelineBodyRef}
      role="region"
      aria-label="Timeline Tracks Area"
    >
      <!-- Timecode Ruler -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="timecode-ruler" onmousedown={handleRulerMouseDown}>
        <div 
          class="ruler-content" 
          style="width: {Math.max(1000, projectState.project.duration_frames * playback.zoomLevel + 400)}px;"
        >
          {#each Array(Math.ceil(projectState.project.duration_frames / 15)) as _, i}
            <div class="ruler-mark" style="left: {i * 15 * playback.zoomLevel}px;">
              <span class="ruler-label">{framesToTimecode(i * 15, projectState.project.fps)}</span>
              <div class="ruler-tick"></div>
            </div>
          {/each}
        </div>
      </div>

      <!-- Tracks Container -->
      <div 
        class="tracks-container" 
        style="width: {Math.max(1000, projectState.project.duration_frames * playback.zoomLevel + 400)}px;"
        role="presentation"
        onclick={() => projectState.selectClip(null)}
      >
        <!-- Playhead Vertical Line -->
        <div 
          class="playhead" 
          style="left: {playback.currentFrame * playback.zoomLevel}px;"
        >
          <div class="playhead-handle"></div>
          <div class="playhead-line"></div>
        </div>

        {#each projectState.project.tracks as track (track.id)}
          <div 
            class="track-lane" 
            class:video-lane={track.track_type === 'video'} 
            class:audio-lane={track.track_type === 'audio'}
          >
            {#each track.clips as clip (clip.id)}
              {@const asset = projectState.project.assets.find((a) => a.id === clip.asset_id)}
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <div 
                class="clip-block" 
                class:selected={projectState.selectedClipId === clip.id}
                class:video-clip={track.track_type === 'video'}
                class:audio-clip={track.track_type === 'audio'}
                style="left: {clip.start_in_timeline * playback.zoomLevel}px; width: {clip.duration * playback.zoomLevel}px;"
                onmousedown={(e) => handleClipMouseDown(e, clip)}
                onclick={(e) => handleClipClick(e, clip)}
              >
                <div class="clip-trim-handle left"></div>
                {#if track.track_type === 'audio' && asset?.audio_peaks}
                  <div class="waveform-layer">
                    <svg class="waveform-svg" preserveAspectRatio="none" viewBox="0 0 100 40">
                      <path d={generateWaveformPath(asset.audio_peaks, clip)} fill="rgba(52, 211, 153, 0.4)" stroke="rgba(110, 231, 183, 0.9)" stroke-width="0.8" />
                    </svg>
                  </div>
                {/if}
                <div class="clip-content">
                  <span class="clip-title">{clip.name}</span>
                  <span class="clip-duration">{clip.duration}f</span>
                </div>
                <div class="clip-trim-handle right"></div>
              </div>
            {/each}
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .timeline-container {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-app);
    border-top: 1px solid var(--border-subtle);
  }

  .timeline-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 32px;
    padding: 0 12px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border-subtle);
  }

  .left-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .toolbar-title {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
  }

  .icon-toggle {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: var(--radius-sm);
    background: transparent;
    border: 1px solid transparent;
    color: var(--text-muted);
    cursor: pointer;
  }

  .icon-toggle.active {
    color: var(--accent-primary);
    background: var(--bg-surface);
    border-color: var(--border-subtle);
  }

  .zoom-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .zoom-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    padding: 2px;
    border-radius: var(--radius-sm);
  }

  .zoom-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  .zoom-slider {
    width: 80px;
    accent-color: var(--accent-primary);
    cursor: pointer;
  }

  .timeline-wrapper {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .track-headers {
    width: 140px;
    background: var(--bg-panel);
    border-right: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    z-index: 10;
    flex-shrink: 0;
  }

  .ruler-header-spacer {
    height: 28px;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--bg-surface);
  }

  .track-header {
    height: 48px;
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 8px;
  }

  .track-name {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .track-controls {
    display: flex;
    gap: 4px;
  }

  .track-ctrl-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .track-ctrl-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .track-ctrl-btn.muted {
    color: var(--accent-rose);
  }

  .track-ctrl-btn.locked {
    color: var(--accent-amber);
  }

  .tracks-scroll-area {
    flex: 1;
    overflow-x: auto;
    overflow-y: auto;
    position: relative;
    background: #090a0d;
  }

  .timecode-ruler {
    height: 28px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    position: sticky;
    top: 0;
    z-index: 20;
    cursor: col-resize;
  }

  .ruler-content {
    height: 100%;
    position: relative;
  }

  .ruler-mark {
    position: absolute;
    top: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }

  .ruler-label {
    font-family: var(--font-mono);
    font-size: 9px;
    color: var(--text-muted);
    padding-left: 3px;
  }

  .ruler-tick {
    width: 1px;
    height: 8px;
    background: var(--border-strong);
  }

  .tracks-container {
    position: relative;
    min-height: 100%;
  }

  .track-lane {
    height: 48px;
    border-bottom: 1px solid var(--border-subtle);
    position: relative;
    background: rgba(255, 255, 255, 0.01);
  }

  .clip-block {
    position: absolute;
    top: 4px;
    height: 40px;
    border-radius: var(--radius-sm);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 4px;
    cursor: pointer;
    overflow: hidden;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.4);
    transition: box-shadow 0.15s ease, border-color 0.15s ease;
  }

  .video-clip {
    background: linear-gradient(180deg, #1d4ed8 0%, #1e40af 100%);
    border: 1px solid #3b82f6;
  }

  .audio-clip {
    background: linear-gradient(180deg, #047857 0%, #065f46 100%);
    border: 1px solid #10b981;
  }

  .clip-block.selected {
    border-color: #ffffff;
    box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.5), 0 4px 12px rgba(0, 0, 0, 0.5);
  }

  .clip-content {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: 0 4px;
    position: relative;
    z-index: 2;
  }

  .waveform-layer {
    position: absolute;
    inset: 0;
    pointer-events: none;
    overflow: hidden;
    opacity: 0.85;
    z-index: 1;
  }

  .waveform-svg {
    width: 100%;
    height: 100%;
    display: block;
  }

  .clip-title {
    font-size: 11px;
    font-weight: 500;
    color: #ffffff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .clip-duration {
    font-size: 9px;
    font-family: var(--font-mono);
    color: rgba(255, 255, 255, 0.7);
  }

  .clip-trim-handle {
    width: 5px;
    height: 100%;
    cursor: ew-resize;
  }

  .playhead {
    position: absolute;
    top: -28px;
    bottom: 0;
    width: 1px;
    z-index: 30;
    pointer-events: none;
  }

  .playhead-handle {
    width: 11px;
    height: 14px;
    background: var(--playhead-color);
    position: absolute;
    top: 0;
    left: -5px;
    clip-path: polygon(0% 0%, 100% 0%, 100% 60%, 50% 100%, 0% 60%);
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.5);
  }

  .playhead-line {
    position: absolute;
    top: 14px;
    bottom: 0;
    left: 0;
    width: 1px;
    background: var(--playhead-color);
    box-shadow: 0 0 4px rgba(239, 68, 68, 0.6);
  }
</style>
