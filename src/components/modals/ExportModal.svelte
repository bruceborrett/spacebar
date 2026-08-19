<script lang="ts">
  import { X, Download, Film, CheckCircle2, Loader2 } from '@lucide/svelte';
  import { projectState } from '../../state/project.svelte';
  import { toastState } from '../../state/toast.svelte';

  let { isOpen = $bindable(false) } = $props();

  let format = $state<'mp4' | 'prores' | 'webm'>('mp4');
  let resolution = $state<'1080p' | '720p' | '4k'>('1080p');
  let fps = $state<number>(projectState.project.fps || 30);
  let isExporting = $state(false);
  let exportProgress = $state(0);

  function close() {
    if (isExporting) return;
    isOpen = false;
    exportProgress = 0;
  }

  async function startExport() {
    isExporting = true;
    exportProgress = 0;

    const interval = setInterval(() => {
      exportProgress += Math.floor(Math.random() * 15) + 5;
      if (exportProgress >= 100) {
        exportProgress = 100;
        clearInterval(interval);
        setTimeout(() => {
          isExporting = false;
          isOpen = false;
          exportProgress = 0;
          toastState.show(`Export completed: ${projectState.project.name}.mp4`, 'success', 3500);
        }, 500);
      }
    }, 180);
  }
</script>

{#if isOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal-backdrop" onclick={close}>
    <div class="modal-dialog" onclick={(e) => e.stopPropagation()}>
      <div class="modal-header">
        <div class="header-title">
          <Film size={18} color="var(--text-primary)" />
          <h2>Export Timeline</h2>
        </div>
        <button class="close-btn" onclick={close} disabled={isExporting} title="Close">
          <X size={16} />
        </button>
      </div>

      <div class="modal-body">
        <div class="form-group">
          <label class="form-label" for="project-filename">File Name</label>
          <div class="input-wrap">
            <input
              id="project-filename"
              type="text"
              class="form-input"
              bind:value={projectState.project.name}
              disabled={isExporting}
            />
            <span class="file-ext">.{format}</span>
          </div>
        </div>

        <div class="form-row">
          <div class="form-group">
            <label class="form-label" for="export-format">Codec & Container</label>
            <select id="export-format" class="form-select" bind:value={format} disabled={isExporting}>
              <option value="mp4">MP4 (H.264 / AAC)</option>
              <option value="prores">ProRes 422 (High Quality)</option>
              <option value="webm">WebM (VP9 / Opus)</option>
            </select>
          </div>

          <div class="form-group">
            <label class="form-label" for="export-resolution">Resolution</label>
            <select id="export-resolution" class="form-select" bind:value={resolution} disabled={isExporting}>
              <option value="1080p">1920 × 1080 (Full HD)</option>
              <option value="720p">1280 × 720 (HD)</option>
              <option value="4k">3840 × 2160 (4K UHD)</option>
            </select>
          </div>
        </div>

        <div class="form-row">
          <div class="form-group">
            <label class="form-label" for="export-fps">Frame Rate</label>
            <select id="export-fps" class="form-select" bind:value={fps} disabled={isExporting}>
              <option value={24}>24 FPS (Cinematic)</option>
              <option value={30}>30 FPS (Standard)</option>
              <option value={60}>60 FPS (High-Motion)</option>
            </select>
          </div>

          <div class="form-group">
            <label class="form-label" for="render-engine">Hardware Pipeline</label>
            <div id="render-engine" class="pipeline-badge">
              <span>Low-Resource CPU SIMD</span>
            </div>
          </div>
        </div>

        {#if isExporting}
          <div class="progress-box">
            <div class="progress-header">
              <div class="progress-status">
                <Loader2 size={14} class="spin-icon" />
                <span>Rendering timeline frames...</span>
              </div>
              <span class="progress-pct">{exportProgress}%</span>
            </div>
            <div class="progress-track">
              <div class="progress-bar" style="width: {exportProgress}%"></div>
            </div>
          </div>
        {/if}
      </div>

      <div class="modal-footer">
        <button class="cancel-btn" onclick={close} disabled={isExporting}>Cancel</button>
        <button class="export-btn" onclick={startExport} disabled={isExporting}>
          {#if isExporting}
            <Loader2 size={14} class="spin-icon" />
            <span>Rendering...</span>
          {:else}
            <Download size={14} />
            <span>Start Export</span>
          {/if}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 9999;
    background: rgba(0, 0, 0, 0.75);
    backdrop-filter: blur(8px);
    display: flex;
    align-items: center;
    justify-content: center;
    animation: fadeIn 0.15s ease;
  }

  .modal-dialog {
    width: 480px;
    max-width: 90vw;
    background: var(--bg-panel);
    border: 1px solid var(--border-medium);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-lg);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .header-title {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .header-title h2 {
    font-size: 15px;
    font-weight: 700;
    color: var(--text-primary);
  }

  .close-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .close-btn:hover:not(:disabled) {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .modal-body {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex: 1;
  }

  .form-row {
    display: flex;
    gap: 12px;
  }

  .form-label {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .input-wrap {
    display: flex;
    align-items: center;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 0 10px;
  }

  .form-input {
    flex: 1;
    background: transparent;
    border: none;
    color: var(--text-primary);
    font-size: 12px;
    padding: 8px 0;
    outline: none;
  }

  .file-ext {
    font-size: 12px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .form-select {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-size: 12px;
    padding: 8px 10px;
    outline: none;
    cursor: pointer;
  }

  .pipeline-badge {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 8px 10px;
    font-size: 11px;
    color: var(--accent-cyan);
    font-family: var(--font-mono);
    display: flex;
    align-items: center;
  }

  .progress-box {
    margin-top: 6px;
    background: var(--bg-card);
    border-radius: var(--radius-md);
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .progress-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11px;
  }

  .progress-status {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-secondary);
  }

  .progress-pct {
    font-family: var(--font-mono);
    font-weight: 700;
    color: var(--text-primary);
  }

  .progress-track {
    width: 100%;
    height: 6px;
    background: var(--bg-surface);
    border-radius: var(--radius-full);
    overflow: hidden;
  }

  .progress-bar {
    height: 100%;
    background: var(--text-primary);
    border-radius: var(--radius-full);
    transition: width 0.15s ease;
  }

  .modal-footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
    padding: 14px 20px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg-card);
  }

  .cancel-btn {
    padding: 6px 14px;
    background: transparent;
    border: 1px solid var(--border-medium);
    border-radius: var(--radius-full);
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .cancel-btn:hover:not(:disabled) {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .export-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 18px;
    background: #ffffff;
    border: none;
    border-radius: var(--radius-full);
    color: #000000;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .export-btn:hover:not(:disabled) {
    background: #e2e8f0;
  }

  .export-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  :global(.spin-icon) {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: scale(0.98); }
    to { opacity: 1; transform: scale(1); }
  }
</style>
