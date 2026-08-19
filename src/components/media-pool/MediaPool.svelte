<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { history } from '../../state/history.svelte';
  import { importMedia, openFileDialogIPC } from '../../lib/tauri/ipc';
  import {
    Folder,
    Wand2,
    Scissors,
    Headphones,
    Shapes,
    Crop,
    Type,
    ArrowDownToLine,
    Plus,
    Trash2,
    Video,
    Music,
    Image as ImageIcon,
    Clock,
    LayoutGrid,
    List
  } from '@lucide/svelte';
  import { secondsToDuration } from '../../lib/timecode';
  import type { Asset, Clip } from '../../lib/types';

  let activeDockTab = $state<'media' | 'effects' | 'cut' | 'audio' | 'shapes' | 'crop' | 'text'>('media');
  let selectedCategory = $state<'all' | 'video' | 'image' | 'sound'>('all');
  let viewMode = $state<'grid' | 'list'>('grid');
  let isDraggingOver = $state(false);
  let fileInputRef = $state<HTMLInputElement | null>(null);

  let filteredAssets = $derived.by(() => {
    const assets = projectState.project.assets;
    if (selectedCategory === 'video') {
      return assets.filter((a) => a.has_video && !a.file_name.toLowerCase().endsWith('.png') && !a.file_name.toLowerCase().endsWith('.jpg'));
    }
    if (selectedCategory === 'image') {
      return assets.filter((a) => a.file_name.toLowerCase().endsWith('.png') || a.file_name.toLowerCase().endsWith('.jpg') || a.file_name.toLowerCase().endsWith('.jpeg'));
    }
    if (selectedCategory === 'sound') {
      return assets.filter((a) => !a.has_video || a.has_audio);
    }
    return assets;
  });

  function handleRemoveAsset(asset: Asset, e?: Event) {
    if (e) {
      e.stopPropagation();
      e.preventDefault();
    }
    const usedClips = projectState.getClipsUsingAsset(asset.id);
    if (usedClips.length > 0) {
      const confirmed = window.confirm(
        `"${asset.file_name}" is currently used in ${usedClips.length} clip(s) on the timeline. Removing it will also remove those clips.\n\nProceed?`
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
    const isImage = asset.file_name.toLowerCase().endsWith('.png') || asset.file_name.toLowerCase().endsWith('.jpg');
    const neededType = asset.has_video || isImage ? 'video' : 'audio';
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
      // Fallback to browser file picker
    }
    fileInputRef?.click();
  }

  async function handleBrowserFileInput(e: Event) {
    const input = e.target as HTMLInputElement;
    if (input.files && input.files.length > 0) {
      for (let i = 0; i < input.files.length; i++) {
        const file = input.files[i];
        const isVideo = file.type.startsWith('video/');
        const isAudio = file.type.startsWith('audio/');
        const isImage = file.type.startsWith('image/');
        const newAsset: Asset = {
          id: `asset-${Date.now()}-${i}`,
          file_path: file.name,
          file_name: file.name,
          duration_seconds: 10,
          duration_frames: 300,
          fps: 30,
          width: isAudio ? 0 : 1920,
          height: isAudio ? 0 : 1080,
          has_video: isVideo || isImage,
          has_audio: isAudio || isVideo,
          video_codec: isVideo ? 'H.264' : undefined,
          audio_codec: isAudio ? 'AAC' : undefined,
          proxy_status: 'ready',
        };
        projectState.addAsset(newAsset);
      }
      input.value = '';
    }
  }

  async function handleDrop(e: DragEvent) {
    e.preventDefault();
    isDraggingOver = false;
    if (e.dataTransfer && e.dataTransfer.files.length > 0) {
      for (let i = 0; i < e.dataTransfer.files.length; i++) {
        const file = e.dataTransfer.files[i];
        const filePath = (file as any).path;
        if (filePath) {
          try {
            const newAsset = await importMedia(filePath);
            projectState.addAsset(newAsset);
            continue;
          } catch {
            // fallback to virtual asset creation
          }
        }
        const isVideo = file.type.startsWith('video/');
        const isAudio = file.type.startsWith('audio/');
        const isImage = file.type.startsWith('image/');
        const newAsset: Asset = {
          id: `asset-${Date.now()}-${i}`,
          file_path: file.name,
          file_name: file.name,
          duration_seconds: 10,
          duration_frames: 300,
          fps: 30,
          width: isAudio ? 0 : 1920,
          height: isAudio ? 0 : 1080,
          has_video: isVideo || isImage,
          has_audio: isAudio || isVideo,
          video_codec: isVideo ? 'H.264' : undefined,
          audio_codec: isAudio ? 'AAC' : undefined,
          proxy_status: 'ready',
        };
        projectState.addAsset(newAsset);
      }
    }
  }
</script>

<!-- Hidden File Input for Browser fallback -->
<input
  type="file"
  multiple
  accept="video/*,audio/*,image/*"
  bind:this={fileInputRef}
  style="display: none;"
  onchange={handleBrowserFileInput}
/>

<div class="media-container">
  <!-- Slim Left Navigation Dock -->
  <nav class="sidebar-dock" aria-label="Media Sidebar Navigation">
    <div class="dock-buttons">
      <button 
        class="dock-item" 
        class:active={activeDockTab === 'media'}
        onclick={() => (activeDockTab = 'media')}
        title="Media Library"
      >
        <Folder size={15} />
        {#if activeDockTab === 'media'}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'effects'}
        onclick={() => (activeDockTab = 'effects')}
        title="Effects & Transitions"
      >
        <Wand2 size={15} />
        {#if activeDockTab === 'effects'}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'cut'}
        onclick={() => (activeDockTab = 'cut')}
        title="Cut & Split"
      >
        <Scissors size={15} />
        {#if activeDockTab === 'cut'}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'audio'}
        onclick={() => (activeDockTab = 'audio')}
        title="Audio & SFX"
      >
        <Headphones size={15} />
        {#if activeDockTab === 'audio'}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'shapes'}
        onclick={() => (activeDockTab = 'shapes')}
        title="Shapes & Elements"
      >
        <Shapes size={15} />
        {#if activeDockTab === 'shapes'}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'crop'}
        onclick={() => (activeDockTab = 'crop')}
        title="Crop & Resize"
      >
        <Crop size={15} />
        {#if activeDockTab === 'crop'}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'text'}
        onclick={() => (activeDockTab = 'text')}
        title="Text & Titles"
      >
        <Type size={15} />
        {#if activeDockTab === 'text'}
          <span class="active-indicator"></span>
        {/if}
      </button>
    </div>
  </nav>

  <!-- Media Library Drawer Content -->
  <section class="drawer-content" aria-label="Media Drawer">
    <!-- Top Action Row -->
    <div class="drawer-header">
      <button class="import-pill-btn" onclick={triggerFilePicker}>
        <ArrowDownToLine size={12} />
        <span>Import Media</span>
      </button>

      <div class="view-toggles">
        <button 
          class="view-toggle-btn" 
          class:active={viewMode === 'grid'} 
          onclick={() => viewMode = 'grid'}
          title="Grid View"
        >
          <LayoutGrid size={12} />
        </button>
        <button 
          class="view-toggle-btn" 
          class:active={viewMode === 'list'} 
          onclick={() => viewMode = 'list'}
          title="List View"
        >
          <List size={12} />
        </button>
      </div>
    </div>

    <!-- Category Filter Tabs -->
    <div class="category-tabs">
      <button 
        class="cat-pill" 
        class:active={selectedCategory === 'all'} 
        onclick={() => (selectedCategory = 'all')}
      >
        All ({projectState.project.assets.length})
      </button>
      <button 
        class="cat-pill" 
        class:active={selectedCategory === 'video'} 
        onclick={() => (selectedCategory = 'video')}
      >
        Video
      </button>
      <button 
        class="cat-pill" 
        class:active={selectedCategory === 'image'} 
        onclick={() => (selectedCategory = 'image')}
      >
        Image
      </button>
      <button 
        class="cat-pill" 
        class:active={selectedCategory === 'sound'} 
        onclick={() => (selectedCategory = 'sound')}
      >
        Sound
      </button>
    </div>

    <!-- Assets Area -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div 
      class="assets-scroll-area"
      class:drag-over={isDraggingOver}
      role="region"
      aria-label="Media Assets List"
      tabindex="0"
      onkeydown={handleKeyDown}
      onclick={(e) => {
        if (e.target === e.currentTarget) projectState.selectAsset(null);
      }}
      ondragover={(e) => { e.preventDefault(); isDraggingOver = true; }}
      ondragleave={() => { isDraggingOver = false; }}
      ondrop={handleDrop}
    >
      {#if filteredAssets.length === 0}
        <div class="empty-state">
          <Folder size={24} color="var(--text-muted)" />
          <p class="empty-title">No Media Found</p>
          <button class="import-pill-btn" onclick={triggerFilePicker}>
            <Plus size={11} />
            <span>Add Media</span>
          </button>
        </div>
      {:else if viewMode === 'grid'}
        <div class="asset-grid">
          {#each filteredAssets as asset (asset.id)}
            <div 
              class="asset-card" 
              class:selected={projectState.selectedAssetId === asset.id}
              role="button"
              tabindex="0"
              draggable="true"
              onclick={() => projectState.selectAsset(asset.id)}
              onkeydown={(e) => e.key === 'Enter' && addAssetToTimeline(asset)}
              ondblclick={() => addAssetToTimeline(asset)}
              ondragstart={(e) => {
                if (e.dataTransfer) {
                  e.dataTransfer.setData('text/plain', JSON.stringify(asset));
                }
              }}
              title="Double-click or drag to timeline"
            >
              <!-- Thumbnail Container -->
              <div class="thumb-container">
                {#if !asset.has_video && asset.has_audio}
                  <!-- Audio Waveform Art -->
                  <div class="audio-art">
                    <Music size={18} color="var(--text-muted)" />
                  </div>
                {:else if asset.file_name.toLowerCase().endsWith('.png') || asset.file_name.toLowerCase().endsWith('.jpg')}
                  <div class="image-art">
                    <ImageIcon size={18} color="var(--text-secondary)" />
                  </div>
                {:else}
                  <div class="video-art">
                    <Video size={18} color="var(--text-secondary)" />
                  </div>
                {/if}

                <!-- Duration Tag -->
                {#if asset.duration_seconds}
                  <span class="duration-badge">{secondsToDuration(asset.duration_seconds)}</span>
                {/if}

                <!-- Proxy Status Badge/Bar -->
                {#if asset.has_video && asset.proxy_status === 'generating'}
                  <div class="proxy-progress-overlay">
                    <div class="proxy-progress-fill" style="width: {Math.round((asset.proxy_progress || 0) * 100)}%"></div>
                    <span class="proxy-badge">
                      Proxy {Math.round((asset.proxy_progress || 0) * 100)}%
                    </span>
                  </div>
                {/if}

                <!-- Delete asset button -->
                <button
                  class="card-delete-btn"
                  onclick={(e) => handleRemoveAsset(asset, e)}
                  title="Remove Asset"
                >
                  <Trash2 size={11} />
                </button>
              </div>

              <!-- Asset Name -->
              <span class="asset-title" title={asset.file_name}>{asset.file_name}</span>
            </div>
          {/each}
        </div>
      {:else}
        <!-- List View -->
        <div class="asset-list">
          {#each filteredAssets as asset (asset.id)}
            <div 
              class="list-row"
              class:selected={projectState.selectedAssetId === asset.id}
              role="button"
              tabindex="0"
              draggable="true"
              onclick={() => projectState.selectAsset(asset.id)}
              onkeydown={(e) => e.key === 'Enter' && addAssetToTimeline(asset)}
              ondblclick={() => addAssetToTimeline(asset)}
              ondragstart={(e) => {
                if (e.dataTransfer) {
                  e.dataTransfer.setData('text/plain', JSON.stringify(asset));
                }
              }}
            >
              <div class="list-thumb">
                {#if !asset.has_video && asset.has_audio}
                  <Music size={12} color="var(--text-muted)" />
                {:else if asset.file_name.toLowerCase().endsWith('.png') || asset.file_name.toLowerCase().endsWith('.jpg')}
                  <ImageIcon size={12} color="var(--text-secondary)" />
                {:else}
                  <Video size={12} color="var(--text-secondary)" />
                {/if}
              </div>

              <div class="list-info">
                <span class="list-title" title={asset.file_name}>{asset.file_name}</span>
                <span class="list-meta">
                  {#if asset.duration_seconds}{secondsToDuration(asset.duration_seconds)}{/if}
                  {#if asset.width && asset.height} • {asset.width}x{asset.height}{/if}
                  {#if asset.has_video && asset.proxy_status === 'generating'}
                    • <span class="list-proxy-tag">Proxy {Math.round((asset.proxy_progress || 0) * 100)}%</span>
                  {/if}
                </span>
              </div>

              <button
                class="row-delete-btn"
                onclick={(e) => handleRemoveAsset(asset, e)}
                title="Remove Asset"
              >
                <Trash2 size={11} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </section>
</div>

<style>
  .media-container {
    display: flex;
    height: 100%;
    width: 100%;
    min-height: 0;
    background: var(--bg-panel);
    border-radius: var(--radius-xl);
    overflow: hidden;
    user-select: none;
  }

  /* Slim Left Dock */
  .sidebar-dock {
    width: 44px;
    height: 100%;
    min-height: 0;
    background: var(--bg-canvas);
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 10px 0;
    flex-shrink: 0;
    overflow-y: auto;
  }

  .dock-buttons {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 100%;
    align-items: center;
  }

  .dock-item {
    position: relative;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    background: transparent;
    border: none;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .dock-item:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  .dock-item.active {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  .active-indicator {
    position: absolute;
    left: -6px;
    top: 8px;
    bottom: 8px;
    width: 3px;
    background: var(--text-primary);
    border-radius: 2px;
  }

  /* Drawer Content */
  .drawer-content {
    flex: 1;
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 12px;
    min-width: 0;
    overflow: hidden;
  }

  .drawer-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 10px;
    gap: 8px;
    flex-shrink: 0;
  }

  .import-pill-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 12px;
    background: var(--bg-surface);
    border: none;
    border-radius: var(--radius-full);
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .import-pill-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .view-toggles {
    display: flex;
    align-items: center;
    background: var(--bg-surface);
    border-radius: var(--radius-full);
    padding: 2px;
  }

  .view-toggle-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: var(--radius-full);
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
  }

  .view-toggle-btn:hover {
    color: var(--text-primary);
  }

  .view-toggle-btn.active {
    color: var(--text-primary);
    background: var(--bg-surface-active);
  }

  /* Category Filter Pills */
  .category-tabs {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-bottom: 10px;
    overflow-x: auto;
    flex-shrink: 0;
  }

  .cat-pill {
    padding: 4px 10px;
    background: transparent;
    border: none;
    border-radius: var(--radius-full);
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s ease;
    white-space: nowrap;
  }

  .cat-pill:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  .cat-pill.active {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  /* Assets Scroll Area */
  .assets-scroll-area {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding-right: 4px;
  }

  .assets-scroll-area::-webkit-scrollbar {
    width: 5px;
  }

  .assets-scroll-area::-webkit-scrollbar-track {
    background: transparent;
  }

  .assets-scroll-area::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.12);
    border-radius: 4px;
  }

  .assets-scroll-area::-webkit-scrollbar-thumb:hover {
    background: rgba(255, 255, 255, 0.25);
  }

  .assets-scroll-area.drag-over {
    background: rgba(255, 255, 255, 0.03);
    border-radius: var(--radius-md);
  }

  .asset-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 10px;
    padding-bottom: 14px;
  }

  .asset-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    cursor: pointer;
    outline: none;
    transition: transform 0.15s ease;
  }

  .asset-card:hover {
    transform: translateY(-1px);
  }

  .thumb-container {
    position: relative;
    width: 100%;
    aspect-ratio: 4 / 3;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .asset-card.selected .thumb-container {
    box-shadow: 0 0 0 1.5px var(--text-primary);
  }

  .video-art, .image-art, .audio-art {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
  }

  .duration-badge {
    position: absolute;
    bottom: 4px;
    right: 4px;
    padding: 1px 4px;
    background: rgba(0, 0, 0, 0.7);
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 9px;
    color: var(--text-secondary);
  }

  .proxy-progress-overlay {
    position: absolute;
    bottom: 0;
    left: 0;
    right: 0;
    height: 16px;
    background: rgba(0, 0, 0, 0.75);
    display: flex;
    align-items: center;
    overflow: hidden;
  }

  .proxy-progress-fill {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: #3b82f6;
    opacity: 0.65;
    transition: width 0.15s ease;
  }

  .proxy-badge {
    position: relative;
    z-index: 1;
    font-size: 8px;
    font-weight: 600;
    color: #fff;
    padding-left: 4px;
    font-family: var(--font-mono);
  }

  .list-proxy-tag {
    color: #3b82f6;
    font-weight: 500;
    font-size: 10px;
  }

  .card-delete-btn {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 20px;
    height: 20px;
    border-radius: var(--radius-sm);
    background: rgba(0, 0, 0, 0.6);
    border: none;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    opacity: 0;
    transition: all 0.15s ease;
  }

  .asset-card:hover .card-delete-btn {
    opacity: 1;
  }

  .card-delete-btn:hover {
    color: #ef4444;
    background: rgba(0, 0, 0, 0.85);
  }

  .asset-title {
    font-size: 10px;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    width: 100%;
    text-align: center;
  }

  /* List View */
  .asset-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-bottom: 14px;
  }

  .list-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: var(--bg-surface);
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: background 0.15s ease;
  }

  .list-row:hover {
    background: var(--bg-surface-hover);
  }

  .list-row.selected {
    background: var(--bg-surface-active);
  }

  .list-thumb {
    width: 24px;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg-canvas);
    border-radius: var(--radius-xs);
    flex-shrink: 0;
  }

  .list-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .list-title {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .list-meta {
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .row-delete-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    opacity: 0;
    transition: all 0.15s ease;
  }

  .list-row:hover .row-delete-btn {
    opacity: 1;
  }

  .row-delete-btn:hover {
    color: #ef4444;
  }

  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    gap: 8px;
    color: var(--text-muted);
    text-align: center;
    padding: 20px;
  }

  .empty-title {
    font-size: 11px;
    font-weight: 500;
  }
</style>
