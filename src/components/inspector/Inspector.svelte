<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { Sliders, Trash2, Eye, Volume2, Move, RotateCw, Layers } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';

  const clip = $derived(projectState.selectedClip);
</script>

<div class="inspector-panel">
  <div class="panel-header">
    <div class="title-group">
      <Sliders size={14} />
      <span class="panel-title">Inspector</span>
    </div>
    {#if clip}
      <button 
        class="delete-btn" 
        onclick={() => projectState.deleteSelectedClip()}
        title="Delete Selected Clip (Del)"
      >
        <Trash2 size={13} />
      </button>
    {/if}
  </div>

  <div class="inspector-content">
    {#if !clip}
      <div class="empty-selection">
        <Layers size={24} class="empty-icon" />
        <p class="empty-text">No Clip Selected</p>
        <span class="empty-sub">Click a clip on the timeline to edit its properties</span>
      </div>
    {:else}
      <div class="section">
        <span class="section-title">Clip Info</span>
        <div class="prop-row">
          <span class="prop-label">Name</span>
          <input class="text-input" type="text" bind:value={clip.name} oninput={() => projectState.syncBackend()} />
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <span class="prop-label">Start Frame</span>
            <input class="num-input" type="number" bind:value={clip.start_in_timeline} oninput={() => projectState.syncBackend()} />
          </div>
          <div class="prop-col">
            <span class="prop-label">Duration</span>
            <input class="num-input" type="number" bind:value={clip.duration} oninput={() => projectState.syncBackend()} />
          </div>
        </div>
      </div>

      <div class="section">
        <div class="section-header">
          <Move size={13} />
          <span class="section-title">Transform</span>
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <span class="prop-label">Position X</span>
            <input class="num-input" type="number" bind:value={clip.transform.x} oninput={() => projectState.syncBackend()} />
          </div>
          <div class="prop-col">
            <span class="prop-label">Position Y</span>
            <input class="num-input" type="number" bind:value={clip.transform.y} oninput={() => projectState.syncBackend()} />
          </div>
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <span class="prop-label">Scale X</span>
            <input class="num-input" type="number" step="0.1" bind:value={clip.transform.scale_x} oninput={() => projectState.syncBackend()} />
          </div>
          <div class="prop-col">
            <span class="prop-label">Scale Y</span>
            <input class="num-input" type="number" step="0.1" bind:value={clip.transform.scale_y} oninput={() => projectState.syncBackend()} />
          </div>
        </div>
      </div>

      <div class="section">
        <div class="section-header">
          <Eye size={13} />
          <span class="section-title">Compositing</span>
        </div>
        <div class="slider-row">
          <div class="slider-meta">
            <span class="prop-label">Opacity</span>
            <span class="slider-val">{Math.round(clip.transform.opacity * 100)}%</span>
          </div>
          <input 
            type="range" 
            min="0" 
            max="1" 
            step="0.01" 
            bind:value={clip.transform.opacity}
            oninput={() => projectState.syncBackend()}
            class="range-slider"
          />
        </div>
      </div>

      <div class="section">
        <div class="section-header">
          <Volume2 size={13} />
          <span class="section-title">Audio Gain</span>
        </div>
        <div class="slider-row">
          <div class="slider-meta">
            <span class="prop-label">Volume</span>
            <span class="slider-val">{Math.round(clip.volume * 100)}%</span>
          </div>
          <input 
            type="range" 
            min="0" 
            max="2" 
            step="0.05" 
            bind:value={clip.volume}
            oninput={() => projectState.syncBackend()}
            class="range-slider"
          />
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .inspector-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    background: var(--bg-panel);
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    min-height: 36px;
    flex-shrink: 0;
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

  .delete-btn {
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
    transition: all 0.15s ease;
  }

  .delete-btn:hover {
    color: var(--accent-rose);
    background: rgba(244, 63, 94, 0.1);
  }

  .inspector-content {
    flex: 1 1 0%;
    min-height: 0;
    overflow-y: auto;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .empty-selection {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    text-align: center;
    padding: 20px;
    color: var(--text-muted);
  }

  .empty-text {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .empty-sub {
    font-size: 11px;
    color: var(--text-muted);
    margin-top: 4px;
    max-width: 160px;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: var(--bg-surface);
    padding: 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
  }

  .section-header {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-secondary);
  }

  .section-title {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
  }

  .prop-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .prop-label {
    font-size: 10px;
    font-weight: 500;
    color: var(--text-muted);
  }

  .prop-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .prop-col {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .text-input, .num-input {
    background: var(--bg-app);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    padding: 4px 8px;
    font-size: 11px;
    font-family: var(--font-mono);
    outline: none;
    transition: border-color 0.15s ease;
  }

  .text-input:focus, .num-input:focus {
    border-color: var(--accent-primary);
  }

  .slider-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .slider-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .slider-val {
    font-size: 10px;
    font-family: var(--font-mono);
    color: var(--accent-primary-hover);
  }

  .range-slider {
    width: 100%;
    accent-color: var(--accent-primary);
    cursor: pointer;
  }
</style>
