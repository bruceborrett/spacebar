<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { history } from '../../state/history.svelte';
  import { importMedia, openFileDialogIPC } from '../../lib/tauri/ipc';
  import { Plus, Video, Music, FolderOpen, Clock, Trash2, LayoutGrid, List } from '@lucide/svelte';
  import { secondsToDuration } from '../../lib/timecode';
  import type { Asset, Clip } from '../../lib/types';

  let isDraggingOver = $state(false);
  let fileInputRef = $state<HTMLInputElement | null>(null);
  let viewMode = $state<'grid' | 'list'>('grid');

  function handleRemoveAsset(asset: Asset, e?: Event) {
    if (e) {
      e.stopPropagation();
      e.preventDefault();
    }
    const usedClips = projectState.getClipsUsingAsset(asset.id);
    if (usedClips.length > 0) {
      const confirmed = window.confirm(
        `"${asset.file_name}" is currently used in ${usedClips.length} clip(s) on the timeline. Removing it will also remove those clips from the timeline.\n\nDo you want to proceed?`
      );
      if (!confirmed) return;
    }
    projectState.removeAsset(asset.id);
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (projectState.selectedAssetId && (e.key === 'Delete' || e.key === 'Backspace')) {
      e.preventDefault();
      e.stopPropagation();
      projectState.deleteSelectedAsset();
    }
  }

  function addAssetToTimeline(asset: Asset) {
    const neededType = asset.has_video ? 'video' : 'audio';
    let targetTrack = projectState.project.tracks.find((t) => t.track_type === neededType && !t.locked);
    if (!targetTrack) {
      targetTrack = projectState.addTrack(neededType);
    }
    const currentFrame = playback.currentFrame;
    const clipDuration = asset.duration_frames || 150;

    const newClip: Clip = {
      id: `clip-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
      asset_id: asset.id,
      name: asset.file_name,
      start_in_timeline: Math.round(currentFrame),
      duration: clipDuration,
      source_in: 0,
      source_out: clipDuration,
      speed: 1.0,
      volume: 1.0,
      transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
    };

    const trackToUse = targetTrack;
    history.execute({
      id: `add-clip-${newClip.id}`,
      description: `Add ${newClip.name}`,
      execute: () => {
        trackToUse.clips.push(newClip);
        projectState.selectClip(newClip.id);
        projectState.syncBackend();
      },
      undo: () => {
        trackToUse.clips = trackToUse.clips.filter((c) => c.id !== newClip.id);
        if (projectState.selectedClipId === newClip.id) {
          projectState.selectClip(null);
        }
        projectState.syncBackend();
      },
      redo: () => {
        trackToUse.clips.push(newClip);
        projectState.selectClip(newClip.id);
        projectState.syncBackend();
      },
    });
  }

  async function triggerFilePicker() {
    try {
      const selected = await openFileDialogIPC();
      if (selected && selected.length > 0) {
        for (const filePath of selected) {
          const newAsset = await importMedia(filePath);
          projectState.addAsset(newAsset);
        }
        return;
      }
    } catch {
      // Fallback to HTML input
    }

    if (fileInputRef) {
      fileInputRef.value = '';
      fileInputRef.click();
    } else {
      handleImportSample();
    }
  }

  async function handleFileInputChange(e: Event) {
    const target = e.target as HTMLInputElement;
    if (!target.files || target.files.length === 0) return;
    
    for (let i = 0; i < target.files.length; i++) {
      const file = target.files[i];
      const filePath = (file as any).path || file.name;
      const newAsset = await importMedia(filePath);
      projectState.addAsset(newAsset);
    }
  }

  async function handleImportSample() {
    const newAsset = await importMedia('samples/test_video.mp4');
    projectState.addAsset(newAsset);
  }

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    isDraggingOver = false;
    if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {
      for (let i = 0; i < e.dataTransfer.files.length; i++) {
        const file = e.dataTransfer.files[i];
        const filePath = (file as any).path || file.name;
        importMedia(filePath).then((newAsset) => {
          projectState.addAsset(newAsset);
        });
      }
    } else {
      handleImportSample();
    }
  }
</script>

<div class="media-pool">
  <input 
    type="file" 
    bind:this={fileInputRef} 
    onchange={handleFileInputChange} 
    multiple 
    accept="video/*,audio/*,.mp4,.mov,.mkv,.webm,.wav,.mp3,.aac,.flac" 
    style="display: none;" 
  />

  <div class="panel-header">
    <div class="title-group">
      <FolderOpen size={14} color="var(--accent-primary)" />
      <span class="panel-title">Media Pool</span>
      {#if projectState.project.assets.length > 0}
        <span class="asset-count">({projectState.project.assets.length})</span>
      {/if}
    </div>
    <div class="header-actions">
      <button 
        class="icon-btn" 
        class:active={viewMode === 'grid'} 
        onclick={() => (viewMode = 'grid')} 
        title="Grid View"
      >
        <LayoutGrid size={12} />
      </button>
      <button 
        class="icon-btn" 
        class:active={viewMode === 'list'} 
        onclick={() => (viewMode = 'list')} 
        title="List View"
      >
        <List size={12} />
      </button>
      <button class="icon-btn import-btn" onclick={triggerFilePicker} title="Import Media File">
        <Plus size={13} />
      </button>
    </div>
  </div>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_no_static_element_interactions -->
  <div 
    class="media-scroll-area" 
    class:drag-over={isDraggingOver}
    role="region"
    aria-label="Media Pool Assets"
    tabindex="0"
    onkeydown={handleKeyDown}
    onclick={(e) => {
      if (e.target === e.currentTarget) {
        projectState.selectAsset(null);
      }
    }}
    ondragover={(e) => { e.preventDefault(); isDraggingOver = true; }}
    ondragleave={() => { isDraggingOver = false; }}
    ondrop={handleDrop}
  >
    {#if projectState.project.assets.length === 0}
      <div class="empty-state">
        <div class="drop-icon">
          <Video size={24} color="var(--text-muted)" />
        </div>
        <p class="empty-title">No Media Imported</p>
        <p class="empty-sub">Drag & drop video, audio, or image files here</p>
        <button class="import-cta" onclick={triggerFilePicker}>
          <Plus size={13} />
          <span>Browse Files</span>
        </button>
      </div>
    {:else if viewMode === 'grid'}
      <div class="asset-grid">
        {#each projectState.project.assets as asset (asset.id)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div 
            class="asset-card" 
            class:selected={projectState.selectedAssetId === asset.id}
            role="button"
            aria-label={asset.file_name}
            draggable="true"
            tabindex="0"
            onclick={() => projectState.selectAsset(asset.id)}
            onkeydown={(e) => {
              if (e.key === 'Enter') addAssetToTimeline(asset);
            }}
            ondragstart={(e) => {
              if (e.dataTransfer) {
                e.dataTransfer.setData('text/plain', JSON.stringify(asset));
              }
            }}
            ondblclick={() => addAssetToTimeline(asset)}
            title="Double-click or drag onto timeline"
          >
            <div class="thumbnail-placeholder">
              {#if asset.has_video}
                <Video size={20} color="var(--accent-cyan)" />
              {:else}
                <Music size={20} color="var(--accent-emerald)" />
              {/if}
              {#if asset.video_codec}
                <span class="codec-tag">{asset.video_codec.toUpperCase()}</span>
              {:else if asset.audio_codec}
                <span class="codec-tag">{asset.audio_codec.toUpperCase()}</span>
              {/if}
              {#if asset.proxy_path || asset.proxy_status === 'ready'}
                <span class="proxy-tag ready">PROXY</span>
              {:else if asset.proxy_status === 'generating' || (asset.proxy_progress !== undefined && asset.proxy_progress < 1.0 && asset.has_video)}
                <span class="proxy-tag generating">
                  <span class="pulse-dot"></span>
                  PROXY {Math.round((asset.proxy_progress || 0) * 100)}%
                </span>
              {/if}
              <span class="duration-tag">
                <Clock size={10} />
                {secondsToDuration(asset.duration_seconds || (asset.duration_frames / (asset.fps || 30)))}
              </span>
            </div>
            <div class="asset-meta">
              <div class="asset-header-row">
                <span class="asset-name" title={asset.file_name}>{asset.file_name}</span>
                <button
                  class="asset-delete-btn"
                  onclick={(e) => handleRemoveAsset(asset, e)}
                  title="Remove from Media Pool"
                >
                  <Trash2 size={11} />
                </button>
              </div>
              <div class="asset-specs-row">
                <span class="asset-specs">{asset.width > 0 ? `${asset.width}x${asset.height}` : `${asset.sample_rate || 48000}Hz`}</span>
                {#if asset.fps}
                  <span class="fps-tag">{Math.round(asset.fps)}fps</span>
                {/if}
              </div>
            </div>
          </div>
        {/each}
      </div>
    {:else}
      <div class="asset-list">
        {#each projectState.project.assets as asset (asset.id)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div 
            class="asset-row" 
            class:selected={projectState.selectedAssetId === asset.id}
            role="button"
            aria-label={asset.file_name}
            draggable="true"
            tabindex="0"
            onclick={() => projectState.selectAsset(asset.id)}
            onkeydown={(e) => {
              if (e.key === 'Enter') addAssetToTimeline(asset);
            }}
            ondragstart={(e) => {
              if (e.dataTransfer) {
                e.dataTransfer.setData('text/plain', JSON.stringify(asset));
              }
            }}
            ondblclick={() => addAssetToTimeline(asset)}
            title="Double-click or drag onto timeline"
          >
            <div class="list-thumb">
              {#if asset.has_video}
                <Video size={14} color="var(--accent-cyan)" />
              {:else}
                <Music size={14} color="var(--accent-emerald)" />
              {/if}
            </div>
            <div class="list-info">
              <span class="asset-name" title={asset.file_name}>{asset.file_name}</span>
              <div class="list-specs-row">
                <span class="duration-inline">{secondsToDuration(asset.duration_seconds || (asset.duration_frames / (asset.fps || 30)))}</span>
                <span class="separator">•</span>
                <span class="asset-specs">{asset.width > 0 ? `${asset.width}x${asset.height}` : `${asset.sample_rate || 48000}Hz`}</span>
                {#if asset.fps}
                  <span class="fps-tag">{Math.round(asset.fps)}fps</span>
                {/if}
              </div>
            </div>
            <button
              class="asset-delete-btn"
              onclick={(e) => handleRemoveAsset(asset, e)}
              title="Remove from Media Pool"
            >
              <Trash2 size={12} />
            </button>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .media-pool {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    background: var(--bg-panel);
    border-right: 1px solid var(--border-subtle);
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    min-height: 36px;
    flex-shrink: 0;
    padding: 0 10px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border-subtle);
    gap: 8px;
  }

  .title-group {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .panel-title {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .asset-count {
    font-size: 10px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .icon-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    cursor: pointer;
    transition: all 0.15s ease;
    padding: 0;
  }

  .icon-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
    border-color: var(--border-strong);
  }

  .icon-btn.active {
    color: var(--accent-primary);
    background: rgba(59, 130, 246, 0.12);
    border-color: var(--accent-primary);
  }

  .import-btn:hover {
    color: var(--accent-primary);
  }

  .media-scroll-area {
    flex: 1 1 0%;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 10px;
    display: flex;
    flex-direction: column;
  }

  .media-scroll-area.drag-over {
    background: rgba(59, 130, 246, 0.05);
    outline: 2px dashed var(--accent-primary);
    outline-offset: -4px;
  }

  .media-scroll-area::-webkit-scrollbar {
    width: 6px;
  }

  .media-scroll-area::-webkit-scrollbar-track {
    background: transparent;
  }

  .media-scroll-area::-webkit-scrollbar-thumb {
    background: var(--border-strong);
    border-radius: var(--radius-full);
  }

  .media-scroll-area::-webkit-scrollbar-thumb:hover {
    background: var(--text-muted);
  }

  .asset-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 10px;
    align-content: start;
    width: 100%;
  }

  .asset-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 100%;
  }

  .empty-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 30px 10px;
    text-align: center;
    border: 1px dashed var(--border-strong);
    border-radius: var(--radius-md);
    margin: auto 0;
  }

  .drop-icon {
    color: var(--text-muted);
    margin-bottom: 8px;
  }

  .empty-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-secondary);
    margin-bottom: 4px;
  }

  .empty-sub {
    font-size: 11px;
    color: var(--text-muted);
    margin-bottom: 12px;
    max-width: 140px;
  }

  .import-cta {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    color: var(--text-primary);
    border-radius: var(--radius-sm);
    font-size: 11px;
    cursor: pointer;
  }

  .import-cta:hover {
    background: var(--bg-surface-hover);
    border-color: var(--accent-primary);
  }

  .asset-card {
    display: flex;
    flex-direction: column;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    overflow: hidden;
    cursor: grab;
    transition: all 0.15s ease;
    flex-shrink: 0;
  }

  .asset-card:hover {
    border-color: var(--accent-primary);
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  }

  .asset-card.selected {
    border-color: var(--accent-primary);
    box-shadow: 0 0 0 1px var(--accent-primary);
  }

  .thumbnail-placeholder {
    height: 64px;
    min-height: 64px;
    background: #090a0d;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    flex-shrink: 0;
  }

  .codec-tag {
    position: absolute;
    top: 4px;
    left: 4px;
    font-size: 8px;
    font-family: var(--font-mono);
    font-weight: 700;
    background: rgba(6, 182, 212, 0.2);
    color: var(--accent-cyan);
    border: 1px solid rgba(6, 182, 212, 0.4);
    padding: 0 4px;
    border-radius: 2px;
    max-width: 50px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .proxy-tag {
    position: absolute;
    top: 4px;
    right: 4px;
    font-size: 8px;
    font-family: var(--font-mono);
    font-weight: 700;
    padding: 1px 4px;
    border-radius: 2px;
    display: flex;
    align-items: center;
    gap: 3px;
  }

  .proxy-tag.ready {
    background: rgba(16, 185, 129, 0.2);
    color: #10b981;
    border: 1px solid rgba(16, 185, 129, 0.4);
  }

  .proxy-tag.generating {
    background: rgba(245, 158, 11, 0.2);
    color: #f59e0b;
    border: 1px solid rgba(245, 158, 11, 0.4);
  }

  .pulse-dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background-color: currentColor;
    animation: pulse 1.5s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 0.3; }
    50% { opacity: 1; }
  }

  .duration-tag {
    position: absolute;
    bottom: 4px;
    right: 4px;
    font-size: 9px;
    font-family: var(--font-mono);
    background: rgba(0, 0, 0, 0.75);
    color: var(--text-secondary);
    padding: 1px 4px;
    border-radius: 2px;
    display: flex;
    align-items: center;
    gap: 3px;
  }

  .asset-meta {
    padding: 6px 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex-shrink: 0;
  }

  .asset-header-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
  }

  .asset-delete-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: var(--radius-sm);
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    opacity: 0;
    transition: all 0.15s ease;
    flex-shrink: 0;
    padding: 0;
  }

  .asset-card:hover .asset-delete-btn,
  .asset-card.selected .asset-delete-btn,
  .asset-row:hover .asset-delete-btn,
  .asset-row.selected .asset-delete-btn {
    opacity: 1;
  }

  .asset-delete-btn:hover {
    background: rgba(239, 68, 68, 0.2);
    color: #ef4444;
  }

  .asset-name {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex: 1;
    min-width: 0;
  }

  .asset-specs-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
  }

  .asset-specs {
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .fps-tag {
    font-size: 8px;
    font-family: var(--font-mono);
    color: var(--accent-primary);
    background: rgba(99, 102, 241, 0.1);
    padding: 0 3px;
    border-radius: 2px;
    flex-shrink: 0;
  }

  /* List View Specific */
  .asset-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    cursor: grab;
    transition: all 0.15s ease;
    flex-shrink: 0;
  }

  .asset-row:hover {
    border-color: var(--accent-primary);
    background: var(--bg-surface-hover);
  }

  .asset-row.selected {
    border-color: var(--accent-primary);
    box-shadow: 0 0 0 1px var(--accent-primary);
  }

  .list-thumb {
    width: 32px;
    height: 26px;
    min-width: 32px;
    border-radius: 2px;
    background: #090a0d;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .list-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .list-specs-row {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .duration-inline {
    color: var(--text-secondary);
  }

  .separator {
    color: var(--text-muted);
    font-size: 8px;
  }
</style>
