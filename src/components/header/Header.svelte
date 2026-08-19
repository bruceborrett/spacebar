<script lang="ts">
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { history } from '../../state/history.svelte';
  import {
    ChevronDown,
    Cloud,
    Undo2,
    Redo2,
    Scissors,
    MousePointer,
    Magnet,
    Download
  } from '@lucide/svelte';

  let isEditingName = $state(false);
  let editedName = $state(projectState.project.name);

  function saveProjectName() {
    if (editedName.trim()) {
      projectState.project.name = editedName.trim();
      projectState.syncBackend();
    }
    isEditingName = false;
  }
</script>

<header class="app-header">
  <div class="left-section">
    <!-- Brand / Logo -->
    <div class="brand">
      <div class="logo-mark">
        <span class="logo-dot dot-1"></span>
        <span class="logo-dot dot-2"></span>
        <span class="logo-dot dot-3"></span>
      </div>
      <div class="brand-text">
        <span class="app-name">SPACEBAR</span>
        <span class="app-subtitle">Video Editor</span>
      </div>
    </div>

    <!-- Quick Tools Pill -->
    <div class="tools-pill">
      <button 
        class="tool-btn" 
        class:active={playback.activeTool === 'select'} 
        onclick={() => playback.setTool('select')} 
        title="Selection Tool (V)"
      >
        <MousePointer size={13} />
      </button>

      <button 
        class="tool-btn" 
        class:active={playback.activeTool === 'cut'} 
        onclick={() => playback.setTool('cut')} 
        title="Razor Cut Tool (C)"
      >
        <Scissors size={13} />
      </button>

      <button 
        class="tool-btn" 
        class:active={projectState.snappingEnabled} 
        onclick={() => projectState.snappingEnabled = !projectState.snappingEnabled} 
        title="Magnet Snapping (N)"
      >
        <Magnet size={13} />
      </button>

      <div class="tool-sep"></div>

      <button 
        class="tool-btn" 
        disabled={!history.canUndo}
        onclick={() => history.undo()} 
        title="Undo (Ctrl+Z)"
      >
        <Undo2 size={13} />
      </button>

      <button 
        class="tool-btn" 
        disabled={!history.canRedo}
        onclick={() => history.redo()} 
        title="Redo (Ctrl+Shift+Z)"
      >
        <Redo2 size={13} />
      </button>
    </div>
  </div>

  <!-- Center: Project Breadcrumb / Name -->
  <div class="center-section">
    <div class="project-breadcrumb">
      <span class="breadcrumb-prefix">Projects</span>
      <span class="breadcrumb-slash">/</span>
      {#if isEditingName}
        <!-- svelte-ignore a11y_autofocus -->
        <input 
          type="text" 
          bind:value={editedName} 
          class="name-input" 
          onblur={saveProjectName}
          onkeydown={(e) => e.key === 'Enter' && saveProjectName()}
          autofocus
        />
      {:else}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <span class="project-name" onclick={() => { editedName = projectState.project.name; isEditingName = true; }} title="Click to rename">
          {projectState.project.name}
        </span>
        <ChevronDown size={13} color="var(--text-muted)" />
      {/if}
    </div>
  </div>

  <!-- Right Section: Auto-proxy, Cloud, Avatar, Export Pill -->
  <div class="right-section">
    <div class="status-indicator" title="Engine: High-Performance Canvas Renderer">
      <span class="pulse-dot"></span>
      <span class="status-text">{projectState.project.fps} FPS</span>
    </div>

    <button class="icon-pill-btn" title="Cloud Sync Connected">
      <Cloud size={13} />
    </button>

    <div class="user-avatar" title="Editor Profile">
      <div class="avatar-fallback">B</div>
    </div>

    <button class="export-btn" title="Export Video Project">
      <Download size={13} />
      <span>Export</span>
    </button>
  </div>
</header>

<style>
  .app-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 48px;
    padding: 0 16px;
    background: var(--bg-panel);
    border-radius: var(--radius-xl);
    flex-shrink: 0;
    user-select: none;
    box-shadow: var(--shadow-sm);
  }

  .left-section {
    display: flex;
    align-items: center;
    gap: 20px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: default;
  }

  .logo-mark {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .logo-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }

  .dot-1 { background: #e2e8f0; }
  .dot-2 { background: #94a3b8; }
  .dot-3 { background: #64748b; }

  .brand-text {
    display: flex;
    flex-direction: column;
    line-height: 1.1;
  }

  .app-name {
    font-family: var(--font-heading);
    font-size: 13px;
    font-weight: 800;
    letter-spacing: 0.04em;
    color: var(--text-primary);
  }

  .app-subtitle {
    font-size: 9px;
    color: var(--text-muted);
    font-weight: 500;
  }

  .tools-pill {
    display: flex;
    align-items: center;
    gap: 2px;
    background: var(--bg-surface);
    padding: 3px 6px;
    border-radius: var(--radius-full);
  }

  .tool-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 24px;
    border-radius: var(--radius-full);
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .tool-btn:hover:not(:disabled) {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .tool-btn.active {
    color: var(--text-primary);
    background: var(--bg-surface-active);
  }

  .tool-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .tool-sep {
    width: 1px;
    height: 12px;
    background: var(--border-medium);
    margin: 0 4px;
  }

  .center-section {
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .project-breadcrumb {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 14px;
    background: var(--bg-surface);
    border-radius: var(--radius-full);
    font-size: 11px;
  }

  .breadcrumb-prefix {
    color: var(--text-muted);
    font-weight: 500;
  }

  .breadcrumb-slash {
    color: var(--border-strong);
    font-size: 10px;
  }

  .project-name {
    color: var(--text-primary);
    font-weight: 600;
    cursor: pointer;
    transition: color 0.15s ease;
  }

  .project-name:hover {
    color: #ffffff;
  }

  .name-input {
    background: transparent;
    border: none;
    color: var(--text-primary);
    font-family: inherit;
    font-size: 11px;
    font-weight: 600;
    outline: none;
    border-bottom: 1px solid var(--text-primary);
    padding: 0 2px;
  }

  .right-section {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .status-indicator {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    background: var(--bg-surface);
    border-radius: var(--radius-full);
  }

  .pulse-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: #10b981;
  }

  .status-text {
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .icon-pill-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    background: var(--bg-surface);
    border: none;
    color: var(--text-secondary);
    border-radius: 50%;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .icon-pill-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .user-avatar {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    overflow: hidden;
    background: var(--bg-surface);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .avatar-fallback {
    font-size: 11px;
    font-weight: 700;
    color: var(--text-secondary);
  }

  .export-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 14px;
    background: #ffffff;
    border: none;
    border-radius: var(--radius-full);
    color: #000000;
    font-size: 11px;
    font-weight: 700;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .export-btn:hover {
    background: #e2e8f0;
    transform: translateY(-1px);
  }
</style>
