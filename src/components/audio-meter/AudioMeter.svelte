<script lang="ts">
  import { playback } from '../../state/playback.svelte';
  import { getAudioMeterLevelsIPC } from '../../lib/tauri/ipc';

  let leftLevel = $state(-60);
  let rightLevel = $state(-60);
  let leftPeakHold = $state(-60);
  let rightPeakHold = $state(-60);

  $effect(() => {
    if (playback.isPlaying) {
      let active = true;
      const pollMeter = async () => {
        if (!active || !playback.isPlaying) return;
        try {
          const levels = await getAudioMeterLevelsIPC();
          leftLevel = levels.left_db;
          rightLevel = levels.right_db;
          leftPeakHold = levels.left_peak_hold;
          rightPeakHold = levels.right_peak_hold;
        } catch {
          // fallback simulation if IPC fails
          leftLevel = -12 + (Math.random() * 8 - 4);
          rightLevel = -14 + (Math.random() * 8 - 4);
          leftPeakHold = Math.max(leftPeakHold, leftLevel);
          rightPeakHold = Math.max(rightPeakHold, rightLevel);
        }
      };

      const interval = setInterval(pollMeter, 45);
      return () => {
        active = false;
        clearInterval(interval);
      };
    } else {
      // Smooth decay on pause
      const decayInterval = setInterval(() => {
        leftLevel = Math.max(-60, leftLevel - 3);
        rightLevel = Math.max(-60, rightLevel - 3);
        leftPeakHold = Math.max(-60, leftPeakHold - 1.5);
        rightPeakHold = Math.max(-60, rightPeakHold - 1.5);
        if (leftLevel <= -60 && rightLevel <= -60 && leftPeakHold <= -60 && rightPeakHold <= -60) {
          clearInterval(decayInterval);
        }
      }, 50);
      return () => clearInterval(decayInterval);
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
      <div class="peak-hold-line" style="bottom: {dbToHeight(leftPeakHold)};"></div>
    </div>
    <span class="channel-label">L</span>
  </div>

  <div class="meter-channel">
    <div class="meter-bar-container">
      <div class="meter-bar right" style="height: {dbToHeight(rightLevel)};"></div>
      <div class="peak-hold-line" style="bottom: {dbToHeight(rightPeakHold)};"></div>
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
    position: relative;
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
    transition: height 0.05s ease-out;
  }

  .peak-hold-line {
    position: absolute;
    left: 0;
    right: 0;
    height: 2px;
    background: #ffffff;
    border-radius: 1px;
    box-shadow: 0 0 2px rgba(255, 255, 255, 0.8);
    pointer-events: none;
    transition: bottom 0.08s ease-out;
  }

  .channel-label {
    font-size: 8px;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }
</style>
