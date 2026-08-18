<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { importMedia } from '../../lib/tauri/ipc';
  import { Plus, Video, Music, Image, FolderOpen, Clock } from '@lucide/svelte';
  import { secondsToDuration } from '../../lib/timecode';

  let isDraggingOver = $state(false);

  async function handleImportClick() {
    // In demo / browser mode, trigger sample import
    const newAsset = await importMedia(`/media/Clip_${Date.now().toString().slice(-4)}.mp4`);
    projectState.addAsset(newAsset);
  }
</script>

<div class="media-pool">
  <div class="panel-header">
    <div class="title-group">
      <FolderOpen size={14} class="text-accent" />
      <span class="panel-title">Media Pool</span>
    </div>
    <button class="icon-btn" onclick={handleImportClick} title="Import Media">
      <Plus size={14} />
    </button>
  </div>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div 
    class="asset-grid" 
    class:drag-over={isDraggingOver}
    ondragover={(e) => { e.preventDefault(); isDraggingOver = true; }}
    ondragleave={() => { isDraggingOver = false; }}
    ondrop={(e) => { e.preventDefault(); isDraggingOver = false; handleImportClick(); }}
  >
    {#if projectState.project.assets.length === 0}
      <div class="empty-state">
        <div class="drop-icon">
          <Video size={24} />
        </div>
        <p class="empty-title">No Media Imported</p>
        <p class="empty-sub">Drag & drop video, audio, or image files here</p>
        <button class="import-cta" onclick={handleImportClick}>
          <Plus size={13} />
          <span>Browse Files</span>
        </button>
      </div>
    {:else}
      {#each projectState.project.assets as asset (asset.id)}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div 
          class="asset-card" 
          draggable="true"
          ondragstart={(e) => {
            if (e.dataTransfer) {
              e.dataTransfer.setData('text/plain', JSON.stringify(asset));
            }
          }}
        >
          <div class="thumbnail-placeholder">
            {#if asset.has_video}
              <Video size={20} class="type-icon video" />
            {:else}
              <Music size={20} class="type-icon audio" />
            {/if}
            <span class="duration-tag">
              <Clock size={10} />
              {secondsToDuration(asset.duration_frames / asset.fps)}
            </span>
          </div>
          <div class="asset-meta">
            <span class="asset-name" title={asset.file_name}>{asset.file_name}</span>
            <span class="asset-specs">{asset.width > 0 ? `${asset.width}x${asset.height}` : 'Audio Wave'}</span>
          </div>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .media-pool {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-panel);
    border-right: 1px solid var(--border-subtle);
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    padding: 0 12px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border-subtle);
  }

  .title-group {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .panel-title {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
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
  }

  .icon-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .asset-grid {
    flex: 1;
    overflow-y: auto;
    padding: 10px;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 10px;
    align-content: start;
  }

  .empty-state {
    grid-column: 1 / -1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 30px 10px;
    text-align: center;
    border: 1px dashed var(--border-strong);
    border-radius: var(--radius-md);
    margin-top: 10px;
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
  }

  .asset-card:hover {
    border-color: var(--accent-primary);
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  }

  .thumbnail-placeholder {
    height: 64px;
    background: #090a0d;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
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
  }

  .asset-name {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .asset-specs {
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }
</style>
