<script lang="ts">
  import { onMount } from 'svelte';
  import Header from '../components/header/Header.svelte';
  import MediaPool from '../components/media-pool/MediaPool.svelte';
  import PreviewMonitor from '../components/monitor/PreviewMonitor.svelte';
  import Inspector from '../components/inspector/Inspector.svelte';
  import Timeline from '../components/timeline/Timeline.svelte';
  import AudioMeter from '../components/audio-meter/AudioMeter.svelte';
  import { projectState } from '../state/project.svelte';
  import { playback } from '../state/playback.svelte';
  import { history } from '../state/history.svelte';

  onMount(() => {
    projectState.init();

    // Global Keyboard Shortcuts
    function handleKeyDown(e: KeyboardEvent) {
      // Avoid shortcuts when typing in inputs or textareas
      if (['INPUT', 'TEXTAREA'].includes((e.target as HTMLElement)?.tagName)) {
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
  <title>Spacebar — Minimal Video Editor</title>
</svelte:head>

<div class="app-workspace">
  <!-- Top App Header -->
  <Header />

  <!-- Main View Area (Top 55%) -->
  <main class="top-workspace">
    <!-- Left Pane: Media Pool -->
    <aside class="left-pane">
      <MediaPool />
    </aside>

    <!-- Center Pane: Preview Monitor -->
    <section class="center-pane">
      <PreviewMonitor />
    </section>

    <!-- Right Pane: Inspector & Master Audio Meter -->
    <aside class="right-pane">
      <div class="inspector-area">
        <Inspector />
      </div>
      <div class="audio-meter-area">
        <AudioMeter />
      </div>
    </aside>
  </main>

  <!-- Bottom Area: Timeline (Bottom 45%) -->
  <footer class="bottom-workspace">
    <Timeline />
  </footer>
</div>

<style>
  .app-workspace {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    background: var(--bg-app);
  }

  .top-workspace {
    display: flex;
    height: 52%;
    min-height: 260px;
    width: 100%;
    overflow: hidden;
  }

  .left-pane {
    width: 300px;
    min-width: 240px;
    max-width: 420px;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .center-pane {
    flex: 1;
    height: 100%;
    min-width: 360px;
    min-height: 0;
    overflow: hidden;
  }

  .right-pane {
    width: 340px;
    min-width: 280px;
    max-width: 460px;
    height: 100%;
    min-height: 0;
    display: flex;
    background: var(--bg-panel);
    border-left: 1px solid var(--border-subtle);
    overflow: hidden;
  }

  .inspector-area {
    flex: 1;
    height: 100%;
    min-height: 0;
    overflow: hidden;
  }

  .audio-meter-area {
    width: 36px;
    height: 100%;
    min-height: 0;
    flex-shrink: 0;
  }

  .bottom-workspace {
    flex: 1;
    min-height: 200px;
    overflow: hidden;
  }
</style>
