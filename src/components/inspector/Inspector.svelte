<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import {
    Sliders,
    Trash2,
    Move,
    RotateCw,
    Film,
    Volume2,
    Eye,
    Layers,
    Clock,
    Scissors,
    Gauge,
    Sparkles
  } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';

  const clip = $derived(projectState.selectedClip);
  const fps = $derived(projectState.project.fps || 30);
</script>

<div class="inspector-container">
  <!-- Header -->
  <div class="panel-header">
    <div class="header-left">
      <Sliders size={13} color="var(--text-muted)" />
      <span class="panel-title">Inspector</span>
    </div>
    {#if clip}
      <button 
        class="delete-icon-btn" 
        onclick={() => projectState.deleteSelectedClip()} 
        title="Delete Selected Clip (Del)"
      >
        <Trash2 size={13} />
      </button>
    {/if}
  </div>

  <div class="inspector-scroll-area">
    {#if !clip}
      <div class="empty-state">
        <Layers size={24} color="var(--text-muted)" />
        <p class="empty-title">No Clip Selected</p>
        <span class="empty-sub">Select a clip on the timeline to edit its transform, timing, and properties</span>
      </div>
    {:else}
      <!-- Clip Info Section -->
      <section class="prop-section">
        <div class="section-header">
          <Film size={12} />
          <span class="section-title">Clip Info</span>
        </div>

        <div class="field-row">
          <span class="field-label">Name</span>
          <div class="input-pill">
            <input 
              type="text" 
              bind:value={clip.name} 
              oninput={() => projectState.syncBackend()}
              class="pill-input text-left"
            />
          </div>
        </div>

        <div class="field-grid">
          <div class="field-col">
            <div class="field-label-row">
              <span class="field-label">Start Frame</span>
              <span class="field-hint">{framesToTimecode(clip.start_in_timeline, fps)}</span>
            </div>
            <div class="input-pill">
              <input 
                type="number" 
                bind:value={clip.start_in_timeline} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>

          <div class="field-col">
            <div class="field-label-row">
              <span class="field-label">Duration</span>
              <span class="field-hint">{framesToTimecode(clip.duration, fps)}</span>
            </div>
            <div class="input-pill">
              <input 
                type="number" 
                min="1"
                bind:value={clip.duration} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>
        </div>
      </section>

      <!-- Source Trim Points -->
      <section class="prop-section">
        <div class="section-header">
          <Scissors size={12} />
          <span class="section-title">Trim Points</span>
        </div>

        <div class="field-grid">
          <div class="field-col">
            <span class="field-label">Source In</span>
            <div class="input-pill">
              <input 
                type="number" 
                min="0"
                bind:value={clip.source_in} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>

          <div class="field-col">
            <span class="field-label">Source Out</span>
            <div class="input-pill">
              <input 
                type="number" 
                min="0"
                bind:value={clip.source_out} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>
        </div>
      </section>

      <!-- Transform Section -->
      <section class="prop-section">
        <div class="section-header">
          <Move size={12} />
          <span class="section-title">Transform</span>
        </div>

        <div class="field-grid">
          <div class="field-col">
            <span class="field-label">Position X</span>
            <div class="input-pill">
              <input 
                type="number" 
                bind:value={clip.transform.x} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">px</span>
            </div>
          </div>

          <div class="field-col">
            <span class="field-label">Position Y</span>
            <div class="input-pill">
              <input 
                type="number" 
                bind:value={clip.transform.y} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">px</span>
            </div>
          </div>
        </div>

        <div class="field-grid">
          <div class="field-col">
            <span class="field-label">Scale</span>
            <div class="input-pill">
              <input 
                type="number" 
                step="0.05"
                bind:value={clip.transform.scale_x} 
                oninput={() => {
                  clip.transform.scale_y = clip.transform.scale_x;
                  projectState.syncBackend();
                }}
                class="pill-input"
              />
              <span class="pill-unit">x</span>
            </div>
          </div>

          <div class="field-col">
            <span class="field-label">Rotation</span>
            <div class="input-pill">
              <input 
                type="number" 
                step="1"
                bind:value={clip.transform.rotation} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">°</span>
            </div>
          </div>
        </div>

        <div class="field-grid">
          <div class="field-col">
            <span class="field-label">Speed</span>
            <div class="input-pill">
              <input 
                type="number" 
                step="0.1"
                min="0.1"
                max="10"
                bind:value={clip.speed} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">x</span>
            </div>
          </div>
        </div>
      </section>

      <!-- Compositing & Opacity -->
      <section class="prop-section">
        <div class="section-header">
          <Eye size={12} />
          <span class="section-title">Compositing</span>
        </div>

        <div class="slider-field">
          <div class="slider-header">
            <span class="field-label">Opacity</span>
            <span class="slider-value">{Math.round(clip.transform.opacity * 100)}%</span>
          </div>
          <input 
            type="range" 
            min="0" 
            max="1" 
            step="0.01" 
            bind:value={clip.transform.opacity} 
            oninput={() => projectState.syncBackend()}
            class="monotone-slider"
          />
        </div>
      </section>

      <!-- Video Transitions Section -->
      <section class="prop-section">
        <div class="section-header">
          <Sparkles size={12} />
          <span class="section-title">Transitions</span>
        </div>

        <!-- Transition In -->
        <div class="field-row">
          <span class="field-label">Transition In</span>
          <div class="input-pill select-pill">
            <select
              value={clip.transition_in?.transition_type || 'none'}
              onchange={(e) => {
                const val = (e.target as HTMLSelectElement).value;
                if (val === 'none') {
                  clip.transition_in = null;
                } else {
                  clip.transition_in = {
                    transition_type: val as any,
                    duration_frames: clip.transition_in?.duration_frames || 15,
                  };
                }
                projectState.syncBackend();
              }}
              class="pill-select"
            >
              <option value="none">None</option>
              <option value="cross-dissolve">Cross Dissolve</option>
              <option value="dip-to-black">Dip to Black</option>
              <option value="dip-to-white">Dip to White</option>
              <option value="wipe-left">Wipe Left</option>
              <option value="wipe-right">Wipe Right</option>
              <option value="slide-left">Slide Left</option>
              <option value="slide-right">Slide Right</option>
            </select>
          </div>
        </div>

        {#if clip.transition_in}
          <div class="field-row">
            <span class="field-label">In Duration</span>
            <div class="input-pill">
              <input
                type="number"
                min="1"
                max={clip.duration}
                bind:value={clip.transition_in.duration_frames}
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>
        {/if}

        <!-- Transition Out -->
        <div class="field-row">
          <span class="field-label">Transition Out</span>
          <div class="input-pill select-pill">
            <select
              value={clip.transition_out?.transition_type || 'none'}
              onchange={(e) => {
                const val = (e.target as HTMLSelectElement).value;
                if (val === 'none') {
                  clip.transition_out = null;
                } else {
                  clip.transition_out = {
                    transition_type: val as any,
                    duration_frames: clip.transition_out?.duration_frames || 15,
                  };
                }
                projectState.syncBackend();
              }}
              class="pill-select"
            >
              <option value="none">None</option>
              <option value="cross-dissolve">Cross Dissolve</option>
              <option value="dip-to-black">Dip to Black</option>
              <option value="dip-to-white">Dip to White</option>
              <option value="wipe-left">Wipe Left</option>
              <option value="wipe-right">Wipe Right</option>
              <option value="slide-left">Slide Left</option>
              <option value="slide-right">Slide Right</option>
            </select>
          </div>
        </div>

        {#if clip.transition_out}
          <div class="field-row">
            <span class="field-label">Out Duration</span>
            <div class="input-pill">
              <input
                type="number"
                min="1"
                max={clip.duration}
                bind:value={clip.transition_out.duration_frames}
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>
        {/if}
      </section>

      <!-- Audio & Fades Section -->
      <section class="prop-section">
        <div class="section-header">
          <Volume2 size={12} />
          <span class="section-title">Audio & Envelopes</span>
        </div>

        <div class="slider-field">
          <div class="slider-header">
            <span class="field-label">Volume</span>
            <span class="slider-value">{Math.round(clip.volume * 100)}%</span>
          </div>
          <input 
            type="range" 
            min="0" 
            max="2" 
            step="0.05" 
            bind:value={clip.volume} 
            oninput={() => projectState.syncBackend()}
            class="monotone-slider"
          />
        </div>

        <div class="field-grid">
          <div class="field-col">
            <span class="field-label">Fade In</span>
            <div class="input-pill">
              <input 
                type="number" 
                min="0"
                max={clip.duration}
                bind:value={clip.fade_in_frames} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>

          <div class="field-col">
            <span class="field-label">Fade Out</span>
            <div class="input-pill">
              <input 
                type="number" 
                min="0"
                max={clip.duration}
                bind:value={clip.fade_out_frames} 
                oninput={() => projectState.syncBackend()}
                class="pill-input"
              />
              <span class="pill-unit">f</span>
            </div>
          </div>
        </div>
      </section>
    {/if}
  </div>
</div>

<style>
  .inspector-container {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
    background: var(--bg-panel);
    border-radius: var(--radius-xl);
    overflow: hidden;
    padding: 14px;
    box-sizing: border-box;
    user-select: none;
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
    flex-shrink: 0;
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .panel-title {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.04em;
    color: var(--text-secondary);
    text-transform: uppercase;
  }

  .delete-icon-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: var(--radius-full);
    background: var(--bg-surface);
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .delete-icon-btn:hover {
    color: #ef4444;
    background: var(--bg-surface-hover);
  }

  .inspector-scroll-area {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-right: 2px;
  }

  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    gap: 6px;
    color: var(--text-muted);
    text-align: center;
    padding: 20px;
  }

  .empty-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .empty-sub {
    font-size: 10px;
    color: var(--text-muted);
    line-height: 1.4;
    max-width: 190px;
  }

  /* Property Sections */
  .prop-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: var(--bg-surface);
    padding: 10px 12px;
    border-radius: var(--radius-md);
  }

  .section-header {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-muted);
    margin-bottom: 2px;
  }

  .section-title {
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--text-secondary);
  }

  .field-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .field-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .field-col {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .field-label-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
  }

  .field-label {
    font-size: 10px;
    font-weight: 500;
    color: var(--text-muted);
  }

  .field-hint {
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .input-pill {
    position: relative;
    display: flex;
    align-items: center;
    background: var(--bg-app);
    border-radius: var(--radius-sm);
    height: 28px;
    padding: 0 8px;
    transition: background 0.15s ease;
  }

  .input-pill:focus-within {
    background: var(--bg-canvas);
  }

  .pill-input {
    flex: 1;
    width: 100%;
    min-width: 0;
    background: transparent;
    border: none;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 500;
    outline: none;
    text-align: right;
  }

  .pill-input.text-left {
    text-align: left;
    font-family: var(--font-sans);
  }

  .pill-input::-webkit-inner-spin-button,
  .pill-input::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  .pill-unit {
    font-size: 10px;
    font-family: var(--font-mono);
    color: var(--text-muted);
    margin-left: 4px;
  }

  /* Sliders */
  .slider-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .slider-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .slider-value {
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .monotone-slider {
    width: 100%;
    height: 4px;
    accent-color: #ffffff;
    cursor: pointer;
  }

  .pill-select {
    width: 100%;
    background: transparent;
    border: none;
    color: var(--text-primary);
    font-family: var(--font-sans);
    font-size: 11px;
    font-weight: 500;
    outline: none;
    cursor: pointer;
  }

  .pill-select option {
    background: var(--bg-surface);
    color: var(--text-primary);
  }
</style>
