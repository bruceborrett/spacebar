<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { Sliders, Trash2, Eye, Volume2, Move, RotateCw, Layers, Gauge, Film, Scissors } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';

  const clip = $derived(projectState.selectedClip);
  const fps = $derived(projectState.project.fps || 30);
</script>

<div class="inspector-panel">
  <div class="panel-header">
    <div class="title-group">
      <Sliders size={14} color="var(--accent-primary)" />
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
        <Layers size={28} color="var(--text-muted)" />
        <p class="empty-text">No Clip Selected</p>
        <span class="empty-sub">Click a clip on the timeline to edit its properties</span>
      </div>
    {:else}
      <!-- Clip Info Section -->
      <div class="section">
        <div class="section-header">
          <Film size={13} />
          <span class="section-title">Clip Info</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Name</span>
          <div class="input-wrapper">
            <input 
              class="text-input" 
              type="text" 
              bind:value={clip.name} 
              oninput={() => projectState.syncBackend()} 
            />
          </div>
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <div class="label-row">
              <span class="prop-label">Start Frame</span>
              <span class="timecode-hint">{framesToTimecode(clip.start_in_timeline, fps)}</span>
            </div>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                bind:value={clip.start_in_timeline} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">f</span>
            </div>
          </div>
          <div class="prop-col">
            <div class="label-row">
              <span class="prop-label">Duration</span>
              <span class="timecode-hint">{framesToTimecode(clip.duration, fps)}</span>
            </div>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                min="1"
                bind:value={clip.duration} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">f</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Trim / Source Section -->
      <div class="section">
        <div class="section-header">
          <Scissors size={13} />
          <span class="section-title">Trim Points</span>
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <span class="prop-label">Source In</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                min="0"
                bind:value={clip.source_in} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">f</span>
            </div>
          </div>
          <div class="prop-col">
            <span class="prop-label">Source Out</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                min="0"
                bind:value={clip.source_out} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">f</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Transform Section -->
      <div class="section">
        <div class="section-header">
          <Move size={13} />
          <span class="section-title">Transform</span>
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <span class="prop-label">Position X</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                bind:value={clip.transform.x} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">px</span>
            </div>
          </div>
          <div class="prop-col">
            <span class="prop-label">Position Y</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                bind:value={clip.transform.y} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">px</span>
            </div>
          </div>
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <span class="prop-label">Scale X</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                step="0.05" 
                bind:value={clip.transform.scale_x} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">x</span>
            </div>
          </div>
          <div class="prop-col">
            <span class="prop-label">Scale Y</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                step="0.05" 
                bind:value={clip.transform.scale_y} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">x</span>
            </div>
          </div>
        </div>
        <div class="prop-grid">
          <div class="prop-col">
            <span class="prop-label">Rotation</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                step="1" 
                bind:value={clip.transform.rotation} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">°</span>
            </div>
          </div>
          <div class="prop-col">
            <span class="prop-label">Speed</span>
            <div class="input-wrapper">
              <input 
                class="num-input" 
                type="number" 
                step="0.1" 
                min="0.1" 
                max="10" 
                bind:value={clip.speed} 
                oninput={() => projectState.syncBackend()} 
              />
              <span class="input-unit">x</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Compositing Section -->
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

      <!-- Audio Section -->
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
    width: 100%;
    box-sizing: border-box;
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
    box-sizing: border-box;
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
    padding: 0;
  }

  .delete-btn:hover {
    color: var(--accent-rose);
    background: rgba(244, 63, 94, 0.1);
  }

  .inspector-content {
    flex: 1 1 0%;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    box-sizing: border-box;
  }

  .inspector-content::-webkit-scrollbar {
    width: 6px;
  }

  .inspector-content::-webkit-scrollbar-track {
    background: transparent;
  }

  .inspector-content::-webkit-scrollbar-thumb {
    background: var(--border-strong);
    border-radius: var(--radius-full);
  }

  .inspector-content::-webkit-scrollbar-thumb:hover {
    background: var(--text-muted);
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
    margin-top: 8px;
  }

  .empty-sub {
    font-size: 11px;
    color: var(--text-muted);
    margin-top: 4px;
    max-width: 180px;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: var(--bg-surface);
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
  }

  .section-header {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-secondary);
    margin-bottom: 2px;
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
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
  }

  .prop-label {
    font-size: 10px;
    font-weight: 500;
    color: var(--text-muted);
  }

  .label-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
  }

  .timecode-hint {
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .prop-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
  }

  .prop-col {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    width: 100%;
    box-sizing: border-box;
  }

  .input-wrapper {
    display: flex;
    align-items: center;
    background: var(--bg-app);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    transition: all 0.15s ease;
  }

  .input-wrapper:focus-within {
    border-color: var(--accent-primary);
    box-shadow: 0 0 0 1px var(--accent-primary);
  }

  .text-input, .num-input {
    flex: 1;
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    background: transparent;
    border: none;
    color: var(--text-primary);
    padding: 5px 8px;
    font-size: 11px;
    font-family: var(--font-mono);
    outline: none;
  }

  .num-input::-webkit-inner-spin-button,
  .num-input::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  .num-input {
    -moz-appearance: textfield;
    appearance: textfield;
  }

  .input-unit {
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--text-muted);
    padding-right: 8px;
    user-select: none;
    flex-shrink: 0;
  }

  .slider-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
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
    min-width: 0;
    box-sizing: border-box;
    accent-color: var(--accent-primary);
    cursor: pointer;
  }
</style>
