<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { Cpu, HardDrive, ZoomIn, Magnet, Layers, Activity } from '@lucide/svelte';

  const videoTracksCount = $derived(
    projectState.project.tracks.filter((t) => t.track_type === 'video').length
  );
  const audioTracksCount = $derived(
    projectState.project.tracks.filter((t) => t.track_type === 'audio').length
  );
  const textTracksCount = $derived(
    projectState.project.tracks.filter((t) => t.track_type === 'text').length
  );

  const selectedName = $derived.by(() => {
    if (projectState.selectedClip) {
      return `Clip: ${projectState.selectedClip.name}`;
    }
    if (projectState.selectedAsset) {
      return `Asset: ${projectState.selectedAsset.file_name}`;
    }
    if (projectState.selectedTrack) {
      return `Track: ${projectState.selectedTrack.name}`;
    }
    return 'Ready';
  });
</script>

<footer class="bottom-status-bar">
  <!-- Left: Playback Info & Timecode -->
  <div class="status-left">
    <div class="status-item" title="Playhead Status">
      <span class="playback-badge" class:playing={playback.isPlaying}>
        {playback.isPlaying ? 'PLAYING' : 'PAUSED'}
      </span>
    </div>

    <div class="status-sep"></div>

    <div class="status-item font-mono" title="Current Timecode">
      <span class="muted-label">TC:</span>
      <span class="tc-val">{playback.currentTimecode}</span>
    </div>

    <div class="status-sep"></div>

    <div class="status-item font-mono" title="Current Frame">
      <span class="muted-label">FR:</span>
      <span>{Math.round(playback.currentFrame)} / {projectState.project.duration_frames}</span>
    </div>

    <div class="status-sep"></div>

    <div class="status-item selection-info" title="Current Selection">
      <span class="muted-label">STATUS:</span>
      <span class="selection-text">{selectedName}</span>
    </div>
  </div>

  <!-- Center: Track Statistics & Active Tool -->
  <div class="status-center">
    <div class="status-item" title="Timeline Tracks">
      <Layers size={11} color="var(--text-muted)" />
      <span>{videoTracksCount}V • {audioTracksCount}A • {textTracksCount}T</span>
    </div>

    <div class="status-sep"></div>

    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div 
      class="status-item clickable" 
      onclick={() => projectState.snappingEnabled = !projectState.snappingEnabled}
      title="Toggle Magnet Snapping (N)"
    >
      <Magnet size={11} color={projectState.snappingEnabled ? 'var(--text-primary)' : 'var(--text-muted)'} />
      <span class:active-text={projectState.snappingEnabled}>
        Snap {projectState.snappingEnabled ? 'ON' : 'OFF'}
      </span>
    </div>

    <div class="status-sep"></div>

    <div class="status-item" title="Active Editing Tool">
      <span class="tool-badge">{playback.activeTool.toUpperCase()} TOOL</span>
    </div>
  </div>

  <!-- Right: Engine & Performance Low-Resource Stats -->
  <div class="status-right">
    <div class="status-item" title="Timeline Zoom Level">
      <ZoomIn size={11} color="var(--text-muted)" />
      <span class="font-mono">{playback.zoomLevel.toFixed(1)}x</span>
    </div>

    <div class="status-sep"></div>

    <div class="status-item" title="Project Resolution & FPS">
      <span class="font-mono">{projectState.project.width}×{projectState.project.height}</span>
      <span class="muted-label">@{projectState.project.fps}fps</span>
    </div>

    <div class="status-sep"></div>

    <div class="status-item engine-stat" title="Engine Architecture: CPU SIMD Ring-Buffer Cache">
      <Activity size={11} color="#10b981" />
      <span class="engine-text">Zero-GPU Low-RAM Mode</span>
    </div>
  </div>
</footer>

<style>
  .bottom-status-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 26px;
    padding: 0 12px;
    background: var(--bg-panel);
    border-radius: var(--radius-full);
    font-size: 10.5px;
    color: var(--text-secondary);
    user-select: none;
    flex-shrink: 0;
    box-shadow: var(--shadow-sm);
    border: 1px solid var(--border-subtle);
  }

  .status-left, .status-center, .status-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .status-item {
    display: flex;
    align-items: center;
    gap: 5px;
    font-weight: 500;
  }

  .status-item.clickable {
    cursor: pointer;
    padding: 2px 6px;
    border-radius: var(--radius-xs);
    transition: background 0.15s ease;
  }

  .status-item.clickable:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .font-mono {
    font-family: var(--font-mono);
  }

  .muted-label {
    color: var(--text-muted);
    font-size: 9.5px;
    font-weight: 600;
  }

  .tc-val {
    color: var(--text-primary);
    font-weight: 600;
  }

  .playback-badge {
    font-size: 8.5px;
    font-weight: 800;
    letter-spacing: 0.05em;
    padding: 2px 5px;
    border-radius: 3px;
    background: var(--bg-surface);
    color: var(--text-muted);
  }

  .playback-badge.playing {
    background: rgba(16, 185, 129, 0.15);
    color: #10b981;
  }

  .selection-text {
    color: var(--text-primary);
    max-width: 140px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .active-text {
    color: var(--text-primary);
    font-weight: 600;
  }

  .tool-badge {
    font-size: 8.5px;
    font-weight: 700;
    padding: 1px 5px;
    background: var(--bg-card);
    border-radius: 3px;
    color: var(--text-secondary);
  }

  .engine-stat {
    gap: 4px;
  }

  .engine-text {
    color: #10b981;
    font-size: 9.5px;
    font-weight: 600;
  }

  .status-sep {
    width: 1px;
    height: 10px;
    background: var(--border-medium);
  }
</style>
