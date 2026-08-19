<script lang="ts">
  import { X, Film, Cpu, HardDrive, Zap, ShieldCheck } from '@lucide/svelte';

  let { isOpen = $bindable(false) } = $props();

  function close() {
    isOpen = false;
  }
</script>

{#if isOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal-backdrop" onclick={close}>
    <div class="modal-dialog" onclick={(e) => e.stopPropagation()}>
      <div class="modal-header">
        <div class="header-brand">
          <div class="logo-mark">
            <span class="logo-dot dot-1"></span>
            <span class="logo-dot dot-2"></span>
            <span class="logo-dot dot-3"></span>
          </div>
          <div>
            <h2 class="app-name">SPACEBAR</h2>
            <span class="version-tag">Version 0.1.0-alpha</span>
          </div>
        </div>
        <button class="close-btn" onclick={close} title="Close (Esc)">
          <X size={16} />
        </button>
      </div>

      <div class="modal-body">
        <p class="app-desc">
          A minimal, fast, and elegant cross-platform desktop video editor engineered for high performance on low-resource hardware.
        </p>

        <div class="specs-grid">
          <div class="spec-card">
            <Cpu size={16} color="var(--accent-purple)" />
            <div class="spec-info">
              <span class="spec-title">Frontend Shell</span>
              <span class="spec-val">Svelte 5 Runes + Canvas</span>
            </div>
          </div>

          <div class="spec-card">
            <Zap size={16} color="var(--accent-cyan)" />
            <div class="spec-info">
              <span class="spec-title">Native Desktop Core</span>
              <span class="spec-val">Tauri v2 + Rust</span>
            </div>
          </div>

          <div class="spec-card">
            <Film size={16} color="var(--accent-green)" />
            <div class="spec-info">
              <span class="spec-title">Media Engine</span>
              <span class="spec-val">FFmpeg (Direct Bindings)</span>
            </div>
          </div>

          <div class="spec-card">
            <HardDrive size={16} color="var(--accent-orange)" />
            <div class="spec-info">
              <span class="spec-title">Memory Architecture</span>
              <span class="spec-val">Ring-Buffer Cache & Proxies</span>
            </div>
          </div>
        </div>

        <div class="credits-box">
          <div class="credit-row">
            <ShieldCheck size={14} color="var(--accent-green)" />
            <span>Frameless Custom Desktop Shell with Zero OS Window Overheads</span>
          </div>
          <p class="license-info">
            Spacebar is open-source software released under the MIT License.
          </p>
        </div>
      </div>

      <div class="modal-footer">
        <span class="legal-text">© 2026 Spacebar Contributors</span>
        <button class="done-btn" onclick={close}>Close</button>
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
    padding: 18px 20px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .header-brand {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .logo-mark {
    display: flex;
    align-items: center;
    gap: 4px;
    background: var(--bg-surface);
    padding: 8px;
    border-radius: 50%;
  }

  .logo-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }

  .dot-1 { background: #e2e8f0; }
  .dot-2 { background: #94a3b8; }
  .dot-3 { background: #64748b; }

  .app-name {
    font-family: var(--font-heading);
    font-size: 15px;
    font-weight: 800;
    letter-spacing: 0.04em;
    color: var(--text-primary);
    line-height: 1.1;
  }

  .version-tag {
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-muted);
    font-weight: 500;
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

  .close-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .modal-body {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .app-desc {
    font-size: 12px;
    line-height: 1.5;
    color: var(--text-secondary);
  }

  .specs-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .spec-card {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }

  .spec-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .spec-title {
    font-size: 10px;
    color: var(--text-muted);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .spec-val {
    font-size: 11px;
    color: var(--text-primary);
    font-weight: 600;
  }

  .credits-box {
    background: var(--bg-card);
    border-radius: var(--radius-md);
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .credit-row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    color: var(--text-primary);
    font-weight: 600;
  }

  .license-info {
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.4;
  }

  .modal-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 20px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg-card);
  }

  .legal-text {
    font-size: 11px;
    color: var(--text-muted);
  }

  .done-btn {
    padding: 6px 16px;
    background: var(--text-primary);
    color: var(--text-inverse);
    border: none;
    border-radius: var(--radius-full);
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .done-btn:hover {
    background: #e2e8f0;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: scale(0.98); }
    to { opacity: 1; transform: scale(1); }
  }
</style>
