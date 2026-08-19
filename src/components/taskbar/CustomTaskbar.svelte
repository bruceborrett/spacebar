<script lang="ts">
  import { onMount } from 'svelte';
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { history } from '../../state/history.svelte';
  import { toastState } from '../../state/toast.svelte';
  import {
    minimizeWindow,
    toggleMaximizeWindow,
    isWindowMaximized,
    closeWindow,
    toggleFullscreenWindow,
  } from '../../lib/tauri/window';
  import { openFileDialogIPC, importMedia } from '../../lib/tauri/ipc';
  import ShortcutsModal from '../modals/ShortcutsModal.svelte';
  import AboutModal from '../modals/AboutModal.svelte';
  import ExportModal from '../modals/ExportModal.svelte';
  import {
    ChevronDown,
    Undo2,
    Redo2,
    Scissors,
    MousePointer,
    Magnet,
    Download,
    Minus,
    Square,
    Copy,
    X,
    Maximize2,
    Minimize2,
    FolderOpen,
    Save,
    Plus,
    Keyboard,
    Info,
    Check,
    Film,
    Play,
    Pause,
    SkipBack,
    ZoomIn,
    ZoomOut,
    Trash2,
  } from '@lucide/svelte';

  let isEditingName = $state(false);
  let editedName = $state(projectState.project.name);
  let isMaximized = $state(false);
  let isFullscreen = $state(false);

  // Active dropdown menu: null | 'file' | 'edit' | 'view' | 'playback' | 'help'
  let activeMenu = $state<string | null>(null);

  // Modals state
  let showShortcutsModal = $state(false);
  let showAboutModal = $state(false);
  let showExportModal = $state(false);

  onMount(() => {
    isWindowMaximized().then((max) => {
      isMaximized = max;
    });

    const handleResize = () => {
      isWindowMaximized().then((max) => {
        isMaximized = max;
      });
      isFullscreen = !!document.fullscreenElement;
    };

    const handleGlobalClick = (e: MouseEvent) => {
      const target = e.target as HTMLElement;
      if (!target.closest('.menu-dropdown-wrap')) {
        activeMenu = null;
      }
    };

    window.addEventListener('resize', handleResize);
    window.addEventListener('click', handleGlobalClick);

    return () => {
      window.removeEventListener('resize', handleResize);
      window.removeEventListener('click', handleGlobalClick);
    };
  });

  function saveProjectName() {
    if (editedName.trim()) {
      projectState.project.name = editedName.trim();
      projectState.syncBackend();
      toastState.show(`Project renamed to "${projectState.project.name}"`, 'info', 2000);
    }
    isEditingName = false;
  }

  async function handleMinimize() {
    await minimizeWindow();
  }

  async function handleToggleMaximize() {
    const next = await toggleMaximizeWindow();
    isMaximized = next;
  }

  async function handleToggleFullscreen() {
    const next = await toggleFullscreenWindow();
    isFullscreen = next;
  }

  async function handleClose() {
    await closeWindow();
  }

  function toggleMenu(name: string, e: MouseEvent) {
    e.stopPropagation();
    activeMenu = activeMenu === name ? null : name;
  }

  function handleMenuHover(name: string) {
    if (activeMenu !== null) {
      activeMenu = name;
    }
  }

  async function handleNewProject() {
    activeMenu = null;
    projectState.project = {
      id: `proj-${Date.now()}`,
      name: 'Untitled Project',
      fps: 30,
      width: 1920,
      height: 1080,
      sample_rate: 48000,
      duration_frames: 600,
      tracks: [
        {
          id: `v-track-1`,
          name: 'Media 1',
          track_type: 'video',
          index: 0,
          muted: false,
          solo: false,
          locked: false,
          volume: 1.0,
          clips: [],
        },
        {
          id: `a-track-1`,
          name: 'Audio 1',
          track_type: 'audio',
          index: 1,
          muted: false,
          solo: false,
          locked: false,
          volume: 1.0,
          clips: [],
        },
      ],
      assets: [],
    };
    projectState.syncBackend();
    toastState.show('Created new project', 'info', 2000);
  }

  async function handleImportMedia() {
    activeMenu = null;
    try {
      const paths = await openFileDialogIPC();
      if (paths && paths.length > 0) {
        for (const p of paths) {
          const asset = await importMedia(p);
          projectState.addAsset(asset);
        }
        toastState.show(`Imported ${paths.length} file(s)`, 'success', 2500);
      }
    } catch {
      toastState.show('Media import cancelled', 'info', 1500);
    }
  }

  function handleSaveProject() {
    activeMenu = null;
    projectState.syncBackend();
    toastState.show('Project saved successfully', 'success', 2000);
  }
</script>

<!-- Top Frameless Desktop Taskbar / Titlebar -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<header class="custom-taskbar" data-tauri-drag-region ondblclick={handleToggleMaximize}>
  <!-- Left Region: Logo + Desktop Menu Bar + Quick Tools -->
  <div class="taskbar-left" data-tauri-drag-region>
    <!-- Brand / Logo -->
    <div class="brand-item" title="Spacebar Video Editor" data-tauri-drag-region>
      <div class="logo-mark">
        <span class="logo-dot dot-1"></span>
        <span class="logo-dot dot-2"></span>
        <span class="logo-dot dot-3"></span>
      </div>
      <div class="brand-text">
        <span class="app-name">SPACEBAR</span>
      </div>
    </div>

    <!-- Desktop Application Menu Bar Dropdowns -->
    <nav class="app-menu-bar" data-tauri-drag-region="false">
      <!-- File Menu -->
      <div class="menu-dropdown-wrap">
        <button
          class="menu-item-btn"
          class:active={activeMenu === 'file'}
          onclick={(e) => toggleMenu('file', e)}
          onmouseenter={() => handleMenuHover('file')}
        >
          File
        </button>
        {#if activeMenu === 'file'}
          <div class="dropdown-panel">
            <button class="dropdown-item" onclick={handleNewProject}>
              <div class="item-left">
                <Plus size={13} />
                <span>New Project</span>
              </div>
              <kbd class="item-shortcut">Ctrl+N</kbd>
            </button>

            <button class="dropdown-item" onclick={handleImportMedia}>
              <div class="item-left">
                <FolderOpen size={13} />
                <span>Import Media...</span>
              </div>
              <kbd class="item-shortcut">Ctrl+I</kbd>
            </button>

            <button class="dropdown-item" onclick={handleSaveProject}>
              <div class="item-left">
                <Save size={13} />
                <span>Save Project</span>
              </div>
              <kbd class="item-shortcut">Ctrl+S</kbd>
            </button>

            <button class="dropdown-item" onclick={() => { activeMenu = null; showExportModal = true; }}>
              <div class="item-left">
                <Download size={13} />
                <span>Export Video...</span>
              </div>
              <kbd class="item-shortcut">Ctrl+E</kbd>
            </button>

            <div class="dropdown-sep"></div>

            <button class="dropdown-item item-danger" onclick={handleClose}>
              <div class="item-left">
                <X size={13} />
                <span>Exit Spacebar</span>
              </div>
              <kbd class="item-shortcut">Alt+F4</kbd>
            </button>
          </div>
        {/if}
      </div>

      <!-- Edit Menu -->
      <div class="menu-dropdown-wrap">
        <button
          class="menu-item-btn"
          class:active={activeMenu === 'edit'}
          onclick={(e) => toggleMenu('edit', e)}
          onmouseenter={() => handleMenuHover('edit')}
        >
          Edit
        </button>
        {#if activeMenu === 'edit'}
          <div class="dropdown-panel">
            <button 
              class="dropdown-item" 
              disabled={!history.canUndo}
              onclick={() => { activeMenu = null; history.undo(); }}
            >
              <div class="item-left">
                <Undo2 size={13} />
                <span>Undo</span>
              </div>
              <kbd class="item-shortcut">Ctrl+Z</kbd>
            </button>

            <button 
              class="dropdown-item" 
              disabled={!history.canRedo}
              onclick={() => { activeMenu = null; history.redo(); }}
            >
              <div class="item-left">
                <Redo2 size={13} />
                <span>Redo</span>
              </div>
              <kbd class="item-shortcut">Ctrl+Shift+Z</kbd>
            </button>

            <div class="dropdown-sep"></div>

            <button 
              class="dropdown-item"
              onclick={() => {
                activeMenu = null;
                if (projectState.selectedClipId) {
                  projectState.splitClip(projectState.selectedClipId, playback.currentFrame);
                } else {
                  projectState.splitAllUnderPlayhead(playback.currentFrame);
                }
              }}
            >
              <div class="item-left">
                <Scissors size={13} />
                <span>Split at Playhead</span>
              </div>
              <kbd class="item-shortcut">Ctrl+B</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => {
                activeMenu = null;
                if (projectState.selectedAssetId) {
                  projectState.deleteSelectedAsset();
                } else {
                  projectState.deleteSelectedClip();
                }
              }}
            >
              <div class="item-left">
                <Trash2 size={13} />
                <span>Delete Selected</span>
              </div>
              <kbd class="item-shortcut">Del</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => {
                activeMenu = null;
                projectState.rippleDeleteSelectedClip();
              }}
            >
              <div class="item-left">
                <Scissors size={13} />
                <span>Ripple Delete</span>
              </div>
              <kbd class="item-shortcut">Shift+Del</kbd>
            </button>

            <div class="dropdown-sep"></div>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.setTool('select'); }}
            >
              <div class="item-left">
                <MousePointer size={13} />
                <span>Select Tool</span>
              </div>
              <kbd class="item-shortcut">V</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.setTool('cut'); }}
            >
              <div class="item-left">
                <Scissors size={13} />
                <span>Razor Cut Tool</span>
              </div>
              <kbd class="item-shortcut">C</kbd>
            </button>
          </div>
        {/if}
      </div>

      <!-- View Menu -->
      <div class="menu-dropdown-wrap">
        <button
          class="menu-item-btn"
          class:active={activeMenu === 'view'}
          onclick={(e) => toggleMenu('view', e)}
          onmouseenter={() => handleMenuHover('view')}
        >
          View
        </button>
        {#if activeMenu === 'view'}
          <div class="dropdown-panel">
            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; projectState.snappingEnabled = !projectState.snappingEnabled; }}
            >
              <div class="item-left">
                <Magnet size={13} />
                <span>Magnet Snapping</span>
              </div>
              <div class="item-right-wrap">
                {#if projectState.snappingEnabled}<Check size={12} color="var(--accent-green)" />{/if}
                <kbd class="item-shortcut">N</kbd>
              </div>
            </button>

            <div class="dropdown-sep"></div>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.setZoom(playback.zoomLevel * 1.25); }}
            >
              <div class="item-left">
                <ZoomIn size={13} />
                <span>Zoom In</span>
              </div>
              <kbd class="item-shortcut">Ctrl++</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.setZoom(playback.zoomLevel / 1.25); }}
            >
              <div class="item-left">
                <ZoomOut size={13} />
                <span>Zoom Out</span>
              </div>
              <kbd class="item-shortcut">Ctrl+-</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.setZoom(2.5); }}
            >
              <div class="item-left">
                <Film size={13} />
                <span>Reset Zoom (100%)</span>
              </div>
              <kbd class="item-shortcut">Ctrl+0</kbd>
            </button>

            <div class="dropdown-sep"></div>

            <button class="dropdown-item" onclick={() => { activeMenu = null; handleToggleFullscreen(); }}>
              <div class="item-left">
                <Maximize2 size={13} />
                <span>Toggle Fullscreen</span>
              </div>
              <kbd class="item-shortcut">F11</kbd>
            </button>
          </div>
        {/if}
      </div>

      <!-- Playback Menu -->
      <div class="menu-dropdown-wrap">
        <button
          class="menu-item-btn"
          class:active={activeMenu === 'playback'}
          onclick={(e) => toggleMenu('playback', e)}
          onmouseenter={() => handleMenuHover('playback')}
        >
          Playback
        </button>
        {#if activeMenu === 'playback'}
          <div class="dropdown-panel">
            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.togglePlay(); }}
            >
              <div class="item-left">
                {#if playback.isPlaying}
                  <Pause size={13} />
                  <span>Pause</span>
                {:else}
                  <Play size={13} />
                  <span>Play</span>
                {/if}
              </div>
              <kbd class="item-shortcut">Space</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.seek(0); }}
            >
              <div class="item-left">
                <SkipBack size={13} />
                <span>Jump to Start</span>
              </div>
              <kbd class="item-shortcut">Home</kbd>
            </button>

            <div class="dropdown-sep"></div>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.stepBackward(1); }}
            >
              <div class="item-left">
                <span>Step Backward 1 Frame</span>
              </div>
              <kbd class="item-shortcut">←</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.stepForward(1); }}
            >
              <div class="item-left">
                <span>Step Forward 1 Frame</span>
              </div>
              <kbd class="item-shortcut">→</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.stepBackward(10); }}
            >
              <div class="item-left">
                <span>Step Backward 10 Frames</span>
              </div>
              <kbd class="item-shortcut">Shift+←</kbd>
            </button>

            <button 
              class="dropdown-item"
              onclick={() => { activeMenu = null; playback.stepForward(10); }}
            >
              <div class="item-left">
                <span>Step Forward 10 Frames</span>
              </div>
              <kbd class="item-shortcut">Shift+→</kbd>
            </button>
          </div>
        {/if}
      </div>

      <!-- Help Menu -->
      <div class="menu-dropdown-wrap">
        <button
          class="menu-item-btn"
          class:active={activeMenu === 'help'}
          onclick={(e) => toggleMenu('help', e)}
          onmouseenter={() => handleMenuHover('help')}
        >
          Help
        </button>
        {#if activeMenu === 'help'}
          <div class="dropdown-panel">
            <button class="dropdown-item" onclick={() => { activeMenu = null; showShortcutsModal = true; }}>
              <div class="item-left">
                <Keyboard size={13} />
                <span>Keyboard Shortcuts</span>
              </div>
              <kbd class="item-shortcut">F1</kbd>
            </button>

            <button class="dropdown-item" onclick={() => { activeMenu = null; showAboutModal = true; }}>
              <div class="item-left">
                <Info size={13} />
                <span>About Spacebar</span>
              </div>
            </button>
          </div>
        {/if}
      </div>
    </nav>

    <!-- Quick Tools Pill -->
    <div class="tools-pill" data-tauri-drag-region="false">
      <button 
        class="tool-btn" 
        class:active={playback.activeTool === 'select'} 
        onclick={() => playback.setTool('select')} 
        title="Selection Tool (V)"
      >
        <MousePointer size={12} />
      </button>

      <button 
        class="tool-btn" 
        class:active={playback.activeTool === 'cut'} 
        onclick={() => playback.setTool('cut')} 
        title="Razor Cut Tool (C)"
      >
        <Scissors size={12} />
      </button>

      <button 
        class="tool-btn" 
        class:active={projectState.snappingEnabled} 
        onclick={() => projectState.snappingEnabled = !projectState.snappingEnabled} 
        title="Magnet Snapping (N)"
      >
        <Magnet size={12} />
      </button>

      <div class="tool-sep"></div>

      <button 
        class="tool-btn" 
        disabled={!history.canUndo}
        onclick={() => history.undo()} 
        title="Undo (Ctrl+Z)"
      >
        <Undo2 size={12} />
      </button>

      <button 
        class="tool-btn" 
        disabled={!history.canRedo}
        onclick={() => history.redo()} 
        title="Redo (Ctrl+Shift+Z)"
      >
        <Redo2 size={12} />
      </button>
    </div>
  </div>

  <!-- Center Region: Project Breadcrumb / Draggable Title -->
  <div class="taskbar-center" data-tauri-drag-region>
    <div class="project-breadcrumb" data-tauri-drag-region="false">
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
        <span 
          class="project-name" 
          onclick={() => { editedName = projectState.project.name; isEditingName = true; }} 
          title="Click to rename project"
        >
          {projectState.project.name}
        </span>
        <ChevronDown size={12} color="var(--text-muted)" />
      {/if}
    </div>
  </div>

  <!-- Right Region: Status, Export, and Frameless OS Window Controls -->
  <div class="taskbar-right" data-tauri-drag-region>
    <!-- Live FPS Status -->
    <div class="status-indicator" title="Engine: High-Performance Zero-GPU Canvas" data-tauri-drag-region="false">
      <span class="pulse-dot"></span>
      <span class="status-text">{projectState.project.fps} FPS</span>
    </div>

    <!-- Export Action Button -->
    <button 
      class="export-btn" 
      title="Export Video Project (Ctrl+E)" 
      onclick={() => showExportModal = true}
      data-tauri-drag-region="false"
    >
      <Download size={12} />
      <span>Export</span>
    </button>

    <div class="taskbar-sep"></div>

    <!-- Custom Frameless Window Controls -->
    <div class="window-controls" data-tauri-drag-region="false">
      <!-- Minimize Button -->
      <button 
        class="win-btn win-minimize" 
        onclick={handleMinimize} 
        title="Minimize Window"
        aria-label="Minimize Window"
      >
        <Minus size={13} strokeWidth={2.2} />
      </button>

      <!-- Maximize / Restore Button -->
      <button 
        class="win-btn win-maximize" 
        onclick={handleToggleMaximize} 
        title={isMaximized ? "Restore Window" : "Maximize Window"}
        aria-label={isMaximized ? "Restore Window" : "Maximize Window"}
      >
        {#if isMaximized}
          <Copy size={11} strokeWidth={2} />
        {:else}
          <Square size={11} strokeWidth={2} />
        {/if}
      </button>

      <!-- Close Button -->
      <button 
        class="win-btn win-close" 
        onclick={handleClose} 
        title="Close Window (Alt+F4)"
        aria-label="Close Window"
      >
        <X size={14} strokeWidth={2.2} />
      </button>
    </div>
  </div>
</header>

<!-- Floating Toast Notifications Pill Container -->
<div class="toast-container" data-tauri-drag-region="false">
  {#each toastState.toasts as toast (toast.id)}
    <div class="toast-pill toast-{toast.type || 'info'}">
      {#if toast.type === 'success'}
        <Check size={13} color="var(--accent-green)" />
      {:else}
        <Info size={13} color="var(--accent-cyan)" />
      {/if}
      <span>{toast.message}</span>
    </div>
  {/each}
</div>

<!-- Modals -->
<ShortcutsModal bind:isOpen={showShortcutsModal} />
<AboutModal bind:isOpen={showAboutModal} />
<ExportModal bind:isOpen={showExportModal} />

<style>
  .custom-taskbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 44px;
    padding: 0 8px 0 14px;
    background: var(--bg-panel);
    border-radius: var(--radius-xl);
    flex-shrink: 0;
    user-select: none;
    box-shadow: var(--shadow-sm);
    border: 1px solid var(--border-subtle);
    position: relative;
    z-index: 100;
  }

  .taskbar-left {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .brand-item {
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: default;
  }

  .logo-mark {
    display: flex;
    align-items: center;
    gap: 3px;
  }

  .logo-dot {
    width: 5.5px;
    height: 5.5px;
    border-radius: 50%;
  }

  .dot-1 { background: #e2e8f0; }
  .dot-2 { background: #94a3b8; }
  .dot-3 { background: #64748b; }

  .brand-text {
    display: flex;
    flex-direction: column;
  }

  .app-name {
    font-family: var(--font-heading);
    font-size: 12.5px;
    font-weight: 800;
    letter-spacing: 0.05em;
    color: var(--text-primary);
  }

  /* Desktop Menu Bar */
  .app-menu-bar {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .menu-dropdown-wrap {
    position: relative;
  }

  .menu-item-btn {
    background: transparent;
    border: none;
    color: var(--text-secondary);
    font-size: 11.5px;
    font-weight: 600;
    padding: 4px 8px;
    border-radius: var(--radius-xs);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .menu-item-btn:hover,
  .menu-item-btn.active {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .dropdown-panel {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    min-width: 190px;
    background: var(--bg-panel);
    border: 1px solid var(--border-medium);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-lg);
    padding: 5px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    z-index: 1000;
    animation: menuFadeIn 0.12s ease;
  }

  .dropdown-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 10px;
    background: transparent;
    border: none;
    border-radius: var(--radius-xs);
    color: var(--text-primary);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    width: 100%;
    text-align: left;
    transition: all 0.12s ease;
  }

  .dropdown-item:hover:not(:disabled) {
    background: var(--bg-surface-hover);
  }

  .dropdown-item:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .dropdown-item.item-danger:hover {
    background: rgba(239, 68, 68, 0.15);
    color: #ef4444;
  }

  .item-left {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .item-right-wrap {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .item-shortcut {
    font-family: var(--font-mono);
    font-size: 9.5px;
    color: var(--text-muted);
    background: var(--bg-surface);
    padding: 1px 5px;
    border-radius: 3px;
  }

  .dropdown-sep {
    height: 1px;
    background: var(--border-subtle);
    margin: 3px 0;
  }

  /* Quick Tools */
  .tools-pill {
    display: flex;
    align-items: center;
    gap: 2px;
    background: var(--bg-surface);
    padding: 2px 5px;
    border-radius: var(--radius-full);
  }

  .tool-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 22px;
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
    height: 10px;
    background: var(--border-medium);
    margin: 0 3px;
  }

  /* Center Breadcrumb */
  .taskbar-center {
    display: flex;
    align-items: center;
    justify-content: center;
    flex: 1;
    cursor: default;
  }

  .project-breadcrumb {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 12px;
    background: var(--bg-surface);
    border-radius: var(--radius-full);
    font-size: 11px;
    border: 1px solid var(--border-subtle);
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

  /* Right Section */
  .taskbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .status-indicator {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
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

  .export-btn {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px 12px;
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
    transform: translateY(-0.5px);
  }

  .taskbar-sep {
    width: 1px;
    height: 16px;
    background: var(--border-medium);
    margin: 0 2px;
  }

  /* Window Management Controls */
  .window-controls {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .win-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 26px;
    border-radius: var(--radius-sm);
    background: transparent;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .win-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .win-close:hover {
    background: #e11d48;
    color: #ffffff;
  }

  /* Toast Notification */
  .toast-container {
    position: fixed;
    bottom: 42px;
    right: 20px;
    z-index: 99999;
    display: flex;
    flex-direction: column;
    gap: 8px;
    pointer-events: none;
  }

  .toast-pill {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 14px;
    background: var(--bg-panel);
    border: 1px solid var(--border-medium);
    border-radius: var(--radius-full);
    box-shadow: var(--shadow-lg);
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-primary);
    animation: toastPop 0.2s cubic-bezier(0.16, 1, 0.3, 1);
  }

  @keyframes menuFadeIn {
    from { opacity: 0; transform: translateY(-4px); }
    to { opacity: 1; transform: translateY(0); }
  }

  @keyframes toastPop {
    from { opacity: 0; transform: translateY(10px) scale(0.95); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }
</style>
