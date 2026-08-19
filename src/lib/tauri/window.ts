import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export async function minimizeWindow(): Promise<void> {
  if (isTauri) {
    try {
      await invoke('minimize_window');
    } catch {
      try {
        const win = getCurrentWindow();
        await win.minimize();
      } catch (err) {
        console.warn('Failed to minimize window:', err);
      }
    }
  } else {
    console.log('[Dev Webview] Minimize window clicked');
  }
}

export async function toggleMaximizeWindow(): Promise<boolean> {
  if (isTauri) {
    try {
      return await invoke<boolean>('toggle_maximize_window');
    } catch {
      try {
        const win = getCurrentWindow();
        await win.toggleMaximize();
        return await win.isMaximized();
      } catch (err) {
        console.warn('Failed to toggle maximize window:', err);
        return false;
      }
    }
  } else {
    console.log('[Dev Webview] Toggle maximize window clicked');
    return false;
  }
}

export async function isWindowMaximized(): Promise<boolean> {
  if (isTauri) {
    try {
      return await invoke<boolean>('is_window_maximized');
    } catch {
      try {
        const win = getCurrentWindow();
        return await win.isMaximized();
      } catch {
        return false;
      }
    }
  }
  return false;
}

export async function closeWindow(): Promise<void> {
  if (isTauri) {
    try {
      await invoke('close_window');
    } catch {
      try {
        const win = getCurrentWindow();
        await win.close();
      } catch (err) {
        console.warn('Failed to close window:', err);
      }
    }
  } else {
    console.log('[Dev Webview] Close window clicked');
  }
}

export async function toggleFullscreenWindow(): Promise<boolean> {
  if (isTauri) {
    try {
      return await invoke<boolean>('toggle_fullscreen_window');
    } catch {
      try {
        const win = getCurrentWindow();
        const full = await win.isFullscreen();
        await win.setFullscreen(!full);
        return !full;
      } catch (err) {
        console.warn('Failed to toggle fullscreen window:', err);
      }
    }
  } else {
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen().catch(() => {});
      return true;
    } else {
      document.exitFullscreen().catch(() => {});
      return false;
    }
  }
  return false;
}

export async function startDraggingWindow(): Promise<void> {
  if (isTauri) {
    try {
      const win = getCurrentWindow();
      await win.startDragging();
    } catch {
      // Handled natively by data-tauri-drag-region
    }
  }
}
