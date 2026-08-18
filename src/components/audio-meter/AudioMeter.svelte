<script lang="ts">
  import { playback } from '../../state/playback.svelte';

  let leftLevel = $state(-24);
  let rightLevel = $state(-26);

  $effect(() => {
    if (playback.isPlaying) {
      const interval = setInterval(() => {
        leftLevel = -12 + (Math.random() * 8 - 4);
        rightLevel = -14 + (Math.random() * 8 - 4);
      }, 80);
      return () => clearInterval(interval);
    } else {
      leftLevel = -60;
      rightLevel = -60;
    }
  });

  function dbToHeight(db: number): string {
    const percent = Math.max(0, Math.min(100, ((db + 60) / 60) * 100));
    return `${percent}%`;
  }
</script>

<div class="audio-meter">
  <div class="meter-channel">
    <div class="meter-bar-container">
      <div class="meter-bar left" style="height: {dbToHeight(leftLevel)};"></div>
    </div>
    <span class="channel-label">L</span>
  </div>

  <div class="meter-channel">
    <div class="meter-bar-container">
      <div class="meter-bar right" style="height: {dbToHeight(rightLevel)};"></div>
    </div>
    <span class="channel-label">R</span>
  </div>
</div>

<style>
  .audio-meter {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 100%;
    padding: 6px 8px;
    background: var(--bg-panel);
    border-left: 1px solid var(--border-subtle);
  }

  .meter-channel {
    display: flex;
    flex-direction: column;
    align-items: center;
    height: 100%;
    gap: 4px;
  }

  .meter-bar-container {
    width: 6px;
    flex: 1;
    background: #090a0d;
    border-radius: 2px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    border: 1px solid var(--border-subtle);
  }

  .meter-bar {
    width: 100%;
    background: linear-gradient(0deg, #10b981 60%, #f59e0b 85%, #ef4444 100%);
    border-radius: 1px;
    transition: height 0.08s ease-out;
  }

  .channel-label {
    font-size: 8px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }
</style>
