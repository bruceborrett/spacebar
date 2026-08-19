<script lang="ts">
  import { X, Keyboard } from '@lucide/svelte';

  let { isOpen = $bindable(false) } = $props();

  const shortcutGroups = [
    {
      category: 'Timeline & Editing',
      items: [
        { key: 'Space', desc: 'Play / Pause timeline' },
        { key: 'C', desc: 'Activate Razor Cut tool' },
        { key: 'V', desc: 'Activate Selection tool' },
        { key: 'Ctrl + B', desc: 'Split clip under playhead' },
        { key: 'N', desc: 'Toggle Magnet Snapping' },
        { key: 'Del / Backspace', desc: 'Delete selected clip/asset' },
        { key: 'Shift + Del', desc: 'Ripple delete selected clip' },
      ],
    },
    {
      category: 'Navigation & Playback',
      items: [
        { key: '← / →', desc: 'Step backward / forward 1 frame' },
        { key: 'Shift + ← / →', desc: 'Step backward / forward 10 frames' },
        { key: 'Home', desc: 'Jump to timeline start (frame 0)' },
        { key: 'Ctrl + = / -', desc: 'Zoom in / out timeline' },
        { key: 'Ctrl + 0', desc: 'Reset timeline zoom' },
      ],
    },
    {
      category: 'History & Project',
      items: [
        { key: 'Ctrl + Z', desc: 'Undo last action' },
        { key: 'Ctrl + Shift + Z / Y', desc: 'Redo last action' },
        { key: 'Ctrl + S', desc: 'Save project' },
        { key: 'Ctrl + O / I', desc: 'Import media files' },
        { key: 'Ctrl + E', desc: 'Export video project' },
        { key: 'F11', desc: 'Toggle fullscreen window' },
      ],
    },
  ];

  function close() {
    isOpen = false;
  }
</script>

{#if isOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal-backdrop" onclick={close}>
    <div class="modal-dialog" onclick={(e) => e.stopPropagation()}>
      <div class="modal-header">
        <div class="header-title">
          <Keyboard size={18} color="var(--accent-purple)" />
          <h2>Keyboard Shortcuts</h2>
        </div>
        <button class="close-btn" onclick={close} title="Close (Esc)">
          <X size={16} />
        </button>
      </div>

      <div class="modal-body">
        {#each shortcutGroups as group}
          <div class="group-section">
            <h3 class="group-title">{group.category}</h3>
            <div class="shortcuts-list">
              {#each group.items as item}
                <div class="shortcut-row">
                  <span class="shortcut-desc">{item.desc}</span>
                  <kbd class="shortcut-kbd">{item.key}</kbd>
                </div>
              {/each}
            </div>
          </div>
        {/each}
      </div>

      <div class="modal-footer">
        <span class="tip-text">Tip: Press <kbd>Esc</kbd> anytime to dismiss overlays</span>
        <button class="done-btn" onclick={close}>Got it</button>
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
    width: 580px;
    max-width: 90vw;
    max-height: 85vh;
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

  .close-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .modal-body {
    padding: 18px 20px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .group-title {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    margin-bottom: 8px;
  }

  .shortcuts-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .shortcut-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    transition: background 0.15s ease;
  }

  .shortcut-row:hover {
    background: var(--bg-surface-hover);
  }

  .shortcut-desc {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .shortcut-kbd {
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary);
    background: var(--bg-card);
    padding: 3px 8px;
    border-radius: 4px;
    border: 1px solid var(--border-medium);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
  }

  .modal-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 20px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg-card);
  }

  .tip-text {
    font-size: 11px;
    color: var(--text-muted);
  }

  .tip-text kbd {
    font-family: var(--font-mono);
    padding: 1px 4px;
    background: var(--bg-surface);
    border-radius: 3px;
    border: 1px solid var(--border-subtle);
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
