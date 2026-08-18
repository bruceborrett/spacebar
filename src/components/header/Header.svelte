<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { history } from '../../state/history.svelte';
  import { Play, Pause, Scissors, MousePointer, ZoomIn, ZoomOut, Download, Film, Music, Undo2, Redo2 } from '@lucide/svelte';
</script>

<header class="app-header">
  <div class="brand">
    <div class="logo-mark">
      <div class="logo-bar"></div>
    </div>
    <span class="app-name">SPACEBAR</span>
    <span class="version-badge">v0.1.0-alpha</span>
  </div>

  <div class="project-info">
    <span class="project-name">{projectState.project.name}</span>
    <span class="format-badge">{projectState.project.width}x{projectState.project.height}</span>
    <span class="format-badge">{projectState.project.fps} FPS</span>
  </div>

  <div class="toolbar-center">
    <div class="tool-group">
      <button 
        class="tool-btn" 
        class:active={playback.activeTool === 'select'}
        onclick={() => playback.setTool('select')}
        title="Selection Tool (V)"
      >
        <MousePointer size={15} />
      </button>
      <button 
        class="tool-btn" 
        class:active={playback.activeTool === 'cut'}
        onclick={() => playback.setTool('cut')}
        title="Razor Blade Tool (C)"
      >
        <Scissors size={15} />
      </button>
    </div>

    <div class="divider"></div>

    <div class="tool-group">
      <button 
        class="tool-btn" 
        disabled={!history.canUndo}
        onclick={() => history.undo()}
        title="Undo (Ctrl+Z)"
      >
        <Undo2 size={15} />
      </button>
      <button 
        class="tool-btn" 
        disabled={!history.canRedo}
        onclick={() => history.redo()}
        title="Redo (Ctrl+Y / Ctrl+Shift+Z)"
      >
        <Redo2 size={15} />
      </button>
    </div>
  </div>

  <div class="actions-right">
    <button class="action-btn secondary" onclick={() => projectState.addTrack('video')}>
      <Film size={14} />
      <span>+ Video</span>
    </button>
    <button class="action-btn secondary" onclick={() => projectState.addTrack('audio')}>
      <Music size={14} />
      <span>+ Audio</span>
    </button>
    <button class="action-btn primary" title="Export Timeline to MP4">
      <Download size={14} />
      <span>Export</span>
    </button>
  </div>
</header>

<style>
  .app-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 42px;
    padding: 0 16px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border-subtle);
    z-index: 100;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .logo-mark {
    width: 20px;
    height: 20px;
    background: var(--accent-primary);
    border-radius: var(--radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 0 12px var(--accent-glow);
  }

  .logo-bar {
    width: 10px;
    height: 3px;
    background: #ffffff;
    border-radius: 2px;
  }

  .app-name {
    font-weight: 700;
    font-size: 13px;
    letter-spacing: 0.08em;
    color: var(--text-primary);
  }

  .version-badge {
    font-size: 10px;
    font-family: var(--font-mono);
    color: var(--text-muted);
    background: var(--bg-surface);
    padding: 2px 6px;
    border-radius: var(--radius-sm);
  }

  .project-info {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .project-name {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .format-badge {
    font-size: 10px;
    font-family: var(--font-mono);
    color: var(--text-muted);
    border: 1px solid var(--border-subtle);
    padding: 1px 5px;
    border-radius: var(--radius-sm);
  }

  .toolbar-center {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .tool-group {
    display: flex;
    background: var(--bg-surface);
    border-radius: var(--radius-sm);
    padding: 2px;
    gap: 2px;
    border: 1px solid var(--border-subtle);
  }

  .tool-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 24px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .tool-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .tool-btn.active {
    color: var(--text-primary);
    background: var(--accent-primary);
  }

  .divider {
    width: 1px;
    height: 16px;
    background: var(--border-subtle);
  }

  .actions-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .action-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border-radius: var(--radius-sm);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .action-btn.secondary {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .action-btn.secondary:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .action-btn.primary {
    background: var(--accent-primary);
    border: none;
    color: #ffffff;
    box-shadow: 0 0 10px var(--accent-glow);
  }

  .action-btn.primary:hover {
    background: var(--accent-primary-hover);
  }
</style>
