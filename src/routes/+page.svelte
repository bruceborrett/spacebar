<script lang="ts">
  import { onMount } from 'svelte';
  import CustomTaskbar from '../components/taskbar/CustomTaskbar.svelte';
  import BottomStatusBar from '../components/taskbar/BottomStatusBar.svelte';
  import MediaPool from '../components/media-pool/MediaPool.svelte';
  import PreviewMonitor from '../components/monitor/PreviewMonitor.svelte';
  import Inspector from '../components/inspector/Inspector.svelte';
  import Timeline from '../components/timeline/Timeline.svelte';
  import { projectState } from '../state/project.svelte';
  import { playback } from '../state/playback.svelte';
  import { history } from '../state/history.svelte';
  import { toastState } from '../state/toast.svelte';
  import { toggleFullscreenWindow } from '../lib/tauri/window';
  import { openFileDialogIPC, importMedia } from '../lib/tauri/ipc';

  onMount(() => {
    projectState.init();

    // Global Keyboard Shortcuts
    function handleKeyDown(e: KeyboardEvent) {
      if (['INPUT', 'TEXTAREA', 'SELECT'].includes((e.target as HTMLElement)?.tagName)) {
        return;
      }

      const isMeta = e.ctrlKey || e.metaKey;

      if (isMeta && e.code === 'KeyZ') {
        e.preventDefault();
        if (e.shiftKey) {
          history.redo();
        } else {
          history.undo();
        }
      } else if (isMeta && e.code === 'KeyY') {
        e.preventDefault();
        history.redo();
      } else if (isMeta && e.code === 'KeyS') {
        e.preventDefault();
        projectState.syncBackend();
        toastState.show('Project saved successfully', 'success', 2000);
      } else if (isMeta && (e.code === 'KeyO' || e.code === 'KeyI')) {
        e.preventDefault();
        openFileDialogIPC().then(async (paths) => {
          if (paths && paths.length > 0) {
            for (const p of paths) {
              const asset = await importMedia(p);
              projectState.addAsset(asset);
            }
            toastState.show(`Imported ${paths.length} file(s)`, 'success', 2000);
          }
        }).catch(() => {});
      } else if (isMeta && (e.code === 'Equal' || e.code === 'NumpadAdd')) {
        e.preventDefault();
        playback.setZoom(playback.zoomLevel * 1.25);
      } else if (isMeta && (e.code === 'Minus' || e.code === 'NumpadSubtract')) {
        e.preventDefault();
        playback.setZoom(playback.zoomLevel / 1.25);
      } else if (isMeta && (e.code === 'Digit0' || e.code === 'Numpad0')) {
        e.preventDefault();
        playback.setZoom(2.5);
      } else if (e.code === 'F11') {
        e.preventDefault();
        toggleFullscreenWindow();
      } else if (isMeta && e.code === 'KeyB') {
        e.preventDefault();
        if (projectState.selectedClipId) {
          projectState.splitClip(projectState.selectedClipId, playback.currentFrame);
        } else {
          projectState.splitAllUnderPlayhead(playback.currentFrame);
        }
      } else if (e.code === 'Space') {
        e.preventDefault();
        playback.togglePlay();
      } else if (e.code === 'KeyC') {
        playback.setTool('cut');
      } else if (e.code === 'KeyV') {
        playback.setTool('select');
      } else if (e.code === 'KeyN') {
        projectState.snappingEnabled = !projectState.snappingEnabled;
        toastState.show(`Magnet Snapping ${projectState.snappingEnabled ? 'ON' : 'OFF'}`, 'info', 1500);
      } else if (e.code === 'ArrowLeft') {
        e.preventDefault();
        playback.stepBackward(e.shiftKey ? 10 : 1);
      } else if (e.code === 'ArrowRight') {
        e.preventDefault();
        playback.stepForward(e.shiftKey ? 10 : 1);
      } else if (e.code === 'Home') {
        e.preventDefault();
        playback.seek(0);
      } else if (e.code === 'Delete' || e.code === 'Backspace') {
        e.preventDefault();
        if (projectState.selectedAssetId) {
          projectState.deleteSelectedAsset();
        } else if (e.shiftKey) {
          projectState.rippleDeleteSelectedClip();
        } else {
          projectState.deleteSelectedClip();
        }
      }
    }

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  });
</script>

<svelte:head>
  <title>Spacebar — Video Editor</title>
</svelte:head>

<div class="app-shell">
  <!-- Custom Frameless Desktop Taskbar / Titlebar -->
  <CustomTaskbar />

  <!-- Workspace Container with Island Layout -->
  <div class="workspace-grid">
    <!-- Top Row: Left Drawer + Center Preview + Right Inspector -->
    <div class="top-row-layout">
      <div class="left-island">
        <MediaPool />
      </div>

      <div class="center-island">
        <PreviewMonitor />
      </div>

      <div class="right-island">
        <Inspector />
      </div>
    </div>

    <!-- Bottom Row: Timeline Island -->
    <div class="bottom-row-layout">
      <Timeline />
    </div>
  </div>

  <!-- Bottom Workspace Status Bar -->
  <BottomStatusBar />
</div>

<style>
  .app-shell {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    background: var(--bg-app);
    padding: 12px 14px 14px 14px;
    gap: 12px;
    box-sizing: border-box;
  }

  .workspace-grid {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow: hidden;
  }

  .top-row-layout {
    display: flex;
    gap: 12px;
    height: 58%;
    min-height: 280px;
    overflow: hidden;
  }

  .left-island {
    width: 320px;
    min-width: 280px;
    max-width: 380px;
    height: 100%;
    min-height: 0;
    overflow: hidden;
  }

  .center-island {
    flex: 1;
    height: 100%;
    min-width: 360px;
    min-height: 0;
    overflow: hidden;
  }

  .right-island {
    width: 300px;
    min-width: 260px;
    max-width: 340px;
    height: 100%;
    min-height: 0;
    overflow: hidden;
  }

  .bottom-row-layout {
    flex: 1;
    min-height: 180px;
    overflow: hidden;
  }
</style>
