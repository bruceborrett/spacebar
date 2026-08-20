<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { history } from '../../state/history.svelte';
  import { toastState } from '../../state/toast.svelte';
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
    List,
    Sparkles,
    Film,
    FileText,
    Square
  } from '@lucide/svelte';
  import { secondsToDuration } from '../../lib/timecode';
  import type { Asset, Clip, TrackType, TransitionType } from '../../lib/types';

  let activeDockTab = $state<'media' | 'effects' | 'cut' | 'audio' | 'shapes' | 'crop' | 'text'>('media');
  let selectedCategory = $state<'all' | 'video' | 'image' | 'sound'>('all');
  let viewMode = $state<'grid' | 'list'>('grid');
  let isDraggingOver = $state(false);
  let fileInputRef = $state<HTMLInputElement | null>(null);

  const IMAGE_EXTS = new Set(['png', 'jpg', 'jpeg', 'webp', 'gif', 'svg', 'bmp', 'avif', 'tiff', 'ico']);
  const AUDIO_EXTS = new Set(['mp3', 'wav', 'aac', 'flac', 'ogg', 'm4a', 'wma', 'aiff', 'opus', 'alac']);
  const VIDEO_EXTS = new Set(['mp4', 'mov', 'mkv', 'webm', 'avi', 'wmv', 'm4v', 'flv', '3gp', 'ts']);

  function getExt(fileName: string): string {
    return (fileName || '').toLowerCase().split('.').pop() || '';
  }

  function isImageAsset(asset: Asset): boolean {
    const ext = getExt(asset.file_name);
    if (IMAGE_EXTS.has(ext)) return true;
    if (asset.video_codec && ['png', 'jpeg', 'jpg', 'webp', 'gif', 'bmp'].includes(asset.video_codec.toLowerCase())) return true;
    return false;
  }

  function isAudioAsset(asset: Asset): boolean {
    const ext = getExt(asset.file_name);
    if (AUDIO_EXTS.has(ext)) return true;
    if (!asset.has_video && asset.has_audio) return true;
    return false;
  }

  function isVideoAsset(asset: Asset): boolean {
    const ext = getExt(asset.file_name);
    if (VIDEO_EXTS.has(ext)) return true;
    if (asset.has_video && !isImageAsset(asset)) return true;
    return false;
  }

  let allAssets = $derived(projectState.project.assets);
  let totalCount = $derived(allAssets.length);
  let videoCount = $derived(allAssets.filter(isVideoAsset).length);
  let imageCount = $derived(allAssets.filter(isImageAsset).length);
  let soundCount = $derived(allAssets.filter(isAudioAsset).length);

  let filteredAssets = $derived.by(() => {
    if (selectedCategory === 'video') {
      return allAssets.filter(isVideoAsset);
    }
    if (selectedCategory === 'image') {
      return allAssets.filter(isImageAsset);
    }
    if (selectedCategory === 'sound') {
      return allAssets.filter(isAudioAsset);
    }
    return allAssets;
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

  const TRANSITION_PRESETS: { id: TransitionType; name: string; desc: string }[] = [
    { id: 'cross-dissolve', name: 'Cross Dissolve', desc: 'Smooth cross fade between clips' },
    { id: 'dip-to-black', name: 'Dip to Black', desc: 'Fade out to black then in' },
    { id: 'dip-to-white', name: 'Dip to White', desc: 'Flash transition through white' },
    { id: 'wipe-left', name: 'Wipe Left', desc: 'Linear wipe towards the left' },
    { id: 'wipe-right', name: 'Wipe Right', desc: 'Linear wipe towards the right' },
    { id: 'slide-left', name: 'Slide Left', desc: 'Slide incoming scene from right' },
    { id: 'slide-right', name: 'Slide Right', desc: 'Slide incoming scene from left' },
  ];

  const TEXT_PRESETS = [
    { title: 'Lower Third Title', duration: 150 },
    { title: 'Centered Headline', duration: 180 },
    { title: 'Subtitle Caption', duration: 120 },
    { title: 'Cinematic Credits', duration: 240 },
    { title: 'Callout Badge', duration: 150 },
  ];

  const SHAPE_PRESETS = [
    { name: 'Black Solid', duration: 180, ext: 'png' },
    { name: 'White Solid', duration: 180, ext: 'png' },
    { name: 'Color Gradient Bar', duration: 180, ext: 'png' },
    { name: 'Grid Background', duration: 180, ext: 'png' },
  ];

  function applyTransition(type: TransitionType) {
    if (!projectState.selectedClip) {
      toastState.show('Select a clip on the timeline first', 'info', 2500);
      return;
    }
    projectState.selectedClip.transition_in = {
      transition_type: type,
      duration_frames: 15,
    };
    projectState.syncBackend();
    toastState.show(`Applied ${type.replace(/-/g, ' ')}`, 'success', 2000);
  }

  function addTextPresetToTimeline(preset: { title: string; duration: number }) {
    let textTrack = projectState.project.tracks.find((t) => t.track_type === 'text' && !t.locked);
    if (!textTrack) {
      textTrack = projectState.addTrack('text');
    }
    const currentFrame = playback.currentFrame;
    const newClip: Clip = {
      id: `clip-text-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
      asset_id: `asset-text-${Date.now()}`,
      name: preset.title,
      start_in_timeline: Math.round(currentFrame),
      duration: preset.duration,
      source_in: 0,
      source_out: preset.duration,
      speed: 1.0,
      volume: 1.0,
      transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
    };
    textTrack.clips.push(newClip);
    projectState.selectClip(newClip.id);
    projectState.syncBackend();
    toastState.show(`Added "${preset.title}" to timeline`, 'success', 2000);
  }

  function addShapePresetToTimeline(preset: { name: string; duration: number; ext: string }) {
    let targetTrack = projectState.project.tracks.find((t) => t.track_type === 'video' && !t.locked);
    if (!targetTrack) {
      targetTrack = projectState.addTrack('video');
    }
    const assetId = typeof crypto !== 'undefined' && crypto.randomUUID
      ? crypto.randomUUID()
      : `asset-shape-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;

    const newAsset: Asset = {
      id: assetId,
      file_path: `/shapes/${preset.name}.${preset.ext}`,
      file_name: `${preset.name}.${preset.ext}`,
      duration_frames: preset.duration,
      duration_seconds: preset.duration / 30,
      width: 1920,
      height: 1080,
      fps: 30,
      has_audio: false,
      has_video: true,
      video_codec: preset.ext,
    };
    projectState.addAsset(newAsset);
    const currentFrame = playback.currentFrame;
    const newClip: Clip = {
      id: `clip-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
      asset_id: newAsset.id,
      name: newAsset.file_name,
      start_in_timeline: Math.round(currentFrame),
      duration: preset.duration,
      source_in: 0,
      source_out: preset.duration,
      speed: 1.0,
      volume: 1.0,
      transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
    };
    targetTrack.clips.push(newClip);
    projectState.selectClip(newClip.id);
    projectState.syncBackend();
    toastState.show(`Added "${preset.name}" to timeline`, 'success', 2000);
  }

  function addAssetToTimeline(asset: Asset) {
    const isImage = isImageAsset(asset);
    const isAudio = isAudioAsset(asset);
    const neededType: TrackType = isAudio ? 'audio' : 'video';
    let targetTrack = projectState.project.tracks.find((t) => t.track_type === neededType && !t.locked);
    if (!targetTrack) {
      targetTrack = projectState.addTrack(neededType);
    }
    const currentFrame = playback.currentFrame;
    const clipDuration = asset.duration_frames || (isImage ? 150 : 300);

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
        const fileName = file.name;
        const ext = getExt(fileName);
        const isImage = file.type.startsWith('image/') || IMAGE_EXTS.has(ext);
        const isAudio = file.type.startsWith('audio/') || AUDIO_EXTS.has(ext);
        const isVideo = file.type.startsWith('video/') || (!isImage && !isAudio);
        const uniqueId = typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
          ? crypto.randomUUID()
          : `asset-${Date.now()}-${i}-${Math.random().toString(36).slice(2, 8)}`;

        const newAsset: Asset = {
          id: uniqueId,
          file_path: file.name,
          file_name: file.name,
          duration_seconds: isImage ? 5 : 10,
          duration_frames: isImage ? 150 : 300,
          fps: 30,
          width: isAudio ? 0 : 1920,
          height: isAudio ? 0 : 1080,
          has_video: isVideo || isImage,
          has_audio: isAudio || (isVideo && !isImage),
          video_codec: isVideo ? 'H.264' : (isImage ? ext : undefined),
          audio_codec: isAudio || isVideo ? 'AAC' : undefined,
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
        const fileName = file.name;
        const ext = getExt(fileName);
        const isImage = file.type.startsWith('image/') || IMAGE_EXTS.has(ext);
        const isAudio = file.type.startsWith('audio/') || AUDIO_EXTS.has(ext);
        const isVideo = file.type.startsWith('video/') || (!isImage && !isAudio);
        const uniqueId = typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
          ? crypto.randomUUID()
          : `asset-${Date.now()}-${i}-${Math.random().toString(36).slice(2, 8)}`;

        const newAsset: Asset = {
          id: uniqueId,
          file_path: file.name,
          file_name: file.name,
          duration_seconds: isImage ? 5 : 10,
          duration_frames: isImage ? 150 : 300,
          fps: 30,
          width: isAudio ? 0 : 1920,
          height: isAudio ? 0 : 1080,
          has_video: isVideo || isImage,
          has_audio: isAudio || (isVideo && !isImage),
          video_codec: isVideo ? 'H.264' : (isImage ? ext : undefined),
          audio_codec: isAudio || isVideo ? 'AAC' : undefined,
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
        onclick={() => { activeDockTab = 'media'; }}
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
        onclick={() => { activeDockTab = 'effects'; }}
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
        onclick={() => { 
          activeDockTab = 'cut'; 
          playback.setTool('cut'); 
          toastState.show('Cut / Razor tool activated (C)', 'info', 1500); 
        }}
        title="Cut & Split (C)"
      >
        <Scissors size={15} />
        {#if activeDockTab === 'cut'}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'audio' || (activeDockTab === 'media' && selectedCategory === 'sound')}
        onclick={() => { 
          activeDockTab = 'media'; 
          selectedCategory = 'sound'; 
        }}
        title="Audio & SFX"
      >
        <Headphones size={15} />
        {#if activeDockTab === 'audio' || (activeDockTab === 'media' && selectedCategory === 'sound')}
          <span class="active-indicator"></span>
        {/if}
      </button>

      <button 
        class="dock-item" 
        class:active={activeDockTab === 'shapes'}
        onclick={() => { activeDockTab = 'shapes'; }}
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
        onclick={() => { 
          activeDockTab = 'crop';
          toastState.show('Use Inspector panel to adjust Scale & Position', 'info', 2000);
        }}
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
        onclick={() => { activeDockTab = 'text'; }}
        title="Text & Titles"
      >
        <Type size={15} />
        {#if activeDockTab === 'text'}
          <span class="active-indicator"></span>
        {/if}
      </button>
    </div>
  </nav>

  <!-- Drawer Content Area -->
  {#if activeDockTab === 'media' || activeDockTab === 'audio'}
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

      <!-- Category Filter Tabs with Exact Dynamic Counts -->
      <div class="category-tabs">
        <button 
          class="cat-pill" 
          class:active={selectedCategory === 'all'} 
          onclick={() => (selectedCategory = 'all')}
        >
          All ({totalCount})
        </button>
        <button 
          class="cat-pill" 
          class:active={selectedCategory === 'video'} 
          onclick={() => (selectedCategory = 'video')}
        >
          Video ({videoCount})
        </button>
        <button 
          class="cat-pill" 
          class:active={selectedCategory === 'image'} 
          onclick={() => (selectedCategory = 'image')}
        >
          Image ({imageCount})
        </button>
        <button 
          class="cat-pill" 
          class:active={selectedCategory === 'sound'} 
          onclick={() => (selectedCategory = 'sound')}
        >
          Sound ({soundCount})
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
            <p class="empty-title">
              {selectedCategory === 'all' ? 'No Media Found' : `No ${selectedCategory.toUpperCase()} Media`}
            </p>
            {#if selectedCategory !== 'all'}
              <button class="empty-reset-btn" onclick={() => (selectedCategory = 'all')}>
                Show All Media ({totalCount})
              </button>
            {:else}
              <button class="import-pill-btn" onclick={triggerFilePicker}>
                <Plus size={11} />
                <span>Add Media</span>
              </button>
            {/if}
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
                  {#if isAudioAsset(asset)}
                    <!-- Audio Waveform Art -->
                    <div class="audio-art">
                      <Music size={18} color="var(--text-muted)" />
                    </div>
                  {:else if isImageAsset(asset)}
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
                  {#if isAudioAsset(asset)}
                    <Music size={12} color="var(--text-muted)" />
                  {:else if isImageAsset(asset)}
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
  {:else if activeDockTab === 'effects'}
    <!-- Effects & Transitions Drawer -->
    <section class="drawer-content" aria-label="Transitions Drawer">
      <div class="drawer-header">
        <div class="section-title-tag">
          <Wand2 size={12} />
          <span>Transitions</span>
        </div>
      </div>
      <div class="presets-scroll-area">
        <div class="presets-list">
          {#each TRANSITION_PRESETS as preset}
            <div 
              class="preset-card"
              role="button"
              tabindex="0"
              onclick={() => applyTransition(preset.id)}
              onkeydown={(e) => e.key === 'Enter' && applyTransition(preset.id)}
              title="Click to apply to selected clip"
            >
              <div class="preset-icon-box">
                <Sparkles size={14} color="var(--accent-purple)" />
              </div>
              <div class="preset-info">
                <span class="preset-name">{preset.name}</span>
                <span class="preset-desc">{preset.desc}</span>
              </div>
            </div>
          {/each}
        </div>
      </div>
    </section>
  {:else if activeDockTab === 'text'}
    <!-- Text & Titles Drawer -->
    <section class="drawer-content" aria-label="Text & Titles Drawer">
      <div class="drawer-header">
        <div class="section-title-tag">
          <Type size={12} />
          <span>Titles & Text</span>
        </div>
      </div>
      <div class="presets-scroll-area">
        <div class="presets-list">
          {#each TEXT_PRESETS as preset}
            <div 
              class="preset-card"
              role="button"
              tabindex="0"
              onclick={() => addTextPresetToTimeline(preset)}
              onkeydown={(e) => e.key === 'Enter' && addTextPresetToTimeline(preset)}
              title="Click to add to text track"
            >
              <div class="preset-icon-box">
                <FileText size={14} color="var(--accent-cyan)" />
              </div>
              <div class="preset-info">
                <span class="preset-name">{preset.title}</span>
                <span class="preset-desc">{secondsToDuration(preset.duration / 30)} preset</span>
              </div>
            </div>
          {/each}
        </div>
      </div>
    </section>
  {:else if activeDockTab === 'shapes'}
    <!-- Shapes & Elements Drawer -->
    <section class="drawer-content" aria-label="Shapes Drawer">
      <div class="drawer-header">
        <div class="section-title-tag">
          <Shapes size={12} />
          <span>Solids & Elements</span>
        </div>
      </div>
      <div class="presets-scroll-area">
        <div class="presets-list">
          {#each SHAPE_PRESETS as preset}
            <div 
              class="preset-card"
              role="button"
              tabindex="0"
              onclick={() => addShapePresetToTimeline(preset)}
              onkeydown={(e) => e.key === 'Enter' && addShapePresetToTimeline(preset)}
              title="Click to add solid to video track"
            >
              <div class="preset-icon-box">
                <Square size={14} color="var(--accent-orange)" />
              </div>
              <div class="preset-info">
                <span class="preset-name">{preset.name}</span>
                <span class="preset-desc">{secondsToDuration(preset.duration / 30)} element</span>
              </div>
            </div>
          {/each}
        </div>
      </div>
    </section>
  {:else}
    <!-- Cut / Crop fallback or help Drawer -->
    <section class="drawer-content" aria-label="Tools Drawer">
      <div class="drawer-header">
        <div class="section-title-tag">
          {#if activeDockTab === 'cut'}<Scissors size={12} /><span>Cut & Split Tool</span>{/if}
          {#if activeDockTab === 'crop'}<Crop size={12} /><span>Crop & Transform</span>{/if}
        </div>
      </div>
      <div class="tool-hint-box">
        {#if activeDockTab === 'cut'}
          <p class="tool-hint-text">The razor tool is active. Click anywhere on a timeline clip to split it at that frame, or press <strong>Ctrl+B</strong>.</p>
        {:else}
          <p class="tool-hint-text">Select any clip on the timeline and use the <strong>Inspector</strong> on the right to adjust position, scale, rotation, and crop.</p>
        {/if}
        <button class="cat-pill active" onclick={() => (activeDockTab = 'media')}>
          Back to Media Library
        </button>
      </div>
    </section>
  {/if}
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

  .section-title-tag {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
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
    scrollbar-width: none;
  }

  .category-tabs::-webkit-scrollbar {
    display: none;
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
    flex-shrink: 0;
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
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding-right: 4px;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.22) transparent;
    overscroll-behavior: contain;
  }

  .assets-scroll-area::-webkit-scrollbar {
    width: 6px;
  }

  .assets-scroll-area::-webkit-scrollbar-track {
    background: transparent;
  }

  .assets-scroll-area::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.18);
    border-radius: 6px;
  }

  .assets-scroll-area::-webkit-scrollbar-thumb:hover {
    background: rgba(255, 255, 255, 0.4);
  }

  .assets-scroll-area.drag-over {
    background: rgba(255, 255, 255, 0.03);
    border-radius: var(--radius-md);
  }

  .asset-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
    padding-bottom: 20px;
  }

  .asset-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    cursor: pointer;
    outline: none;
    transition: transform 0.15s ease;
    min-width: 0;
  }

  .thumb-container {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 11;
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
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
    padding-bottom: 20px;
  }

  .list-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    background: var(--bg-surface);
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: background 0.15s ease;
    min-width: 0;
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
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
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
    flex-shrink: 0;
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
    min-height: 140px;
    gap: 8px;
    color: var(--text-muted);
    text-align: center;
    padding: 20px;
  }

  .empty-title {
    font-size: 11px;
    font-weight: 500;
  }

  .empty-reset-btn {
    padding: 4px 10px;
    background: var(--bg-surface);
    border: none;
    border-radius: var(--radius-full);
    color: var(--text-primary);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.15s ease;
  }

  .empty-reset-btn:hover {
    background: var(--bg-surface-hover);
  }

  /* Presets & Drawer Styles */
  .presets-scroll-area {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding-right: 4px;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.22) transparent;
  }

  .presets-list {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
    padding-bottom: 20px;
  }

  .preset-card {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    background: var(--bg-surface);
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: all 0.15s ease;
    min-width: 0;
  }

  .preset-card:hover {
    background: var(--bg-surface-hover);
    transform: translateY(-1px);
  }

  .preset-icon-box {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-xs);
    background: var(--bg-canvas);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .preset-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .preset-name {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .preset-desc {
    font-size: 9px;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tool-hint-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    padding: 20px;
    gap: 12px;
    text-align: center;
  }

  .tool-hint-text {
    font-size: 11px;
    color: var(--text-secondary);
    line-height: 1.5;
  }
</style>
