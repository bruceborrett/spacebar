# Spacebar — Technical Specification (SPEC.md)

**Version:** 0.1.0-draft  
**Target Platforms:** Linux, macOS, Windows  
**Core Stack:** Svelte 5 + TypeScript (Frontend UI) | Tauri v2 + Rust (Native Core & Video Engine)

---

## 1. Vision & Guiding Principles

Spacebar is a desktop video editor designed for creators who value **speed, clarity, and simplicity**. It is engineered from the ground up to be **ultra-lightweight**, capable of smooth editing performance on low-spec computers (e.g., dual-core CPUs, 4–8 GB RAM, integrated graphics) where traditional video editors lag or crash.

### Core Principles
1. **Low-Resource First:** Memory usage is strictly budgeted. Decoding, caching, and playback are optimized for CPU-only / integrated graphics environments.
2. **Minimal & Focused UI:** An uncluttered, elegant interface that prioritizes the timeline and preview monitor over nested menus and floating palettes.
3. **Deterministic & Frame-Accurate:** Audio/video synchronization and timeline scrubbing must be frame-accurate regardless of system load.
4. **Separation of Concerns:** Fast, reactive UI in Svelte; compute-heavy, memory-managed media processing in Rust.

---

## 2. System Architecture

```
+-------------------------------------------------------------------------+
|                              SPACEBAR UI                                |
|                 (Svelte 5 + TypeScript + HTML5 Canvas)                  |
|                                                                         |
|  +-------------------+  +-------------------+  +---------------------+  |
|  |   Media Pool      |  |  Preview Monitor  |  |  Inspector / Props  |  |
|  +-------------------+  +-------------------+  +---------------------+  |
|  +-------------------------------------------------------------------+  |
|  |           Canvas-Accelerated Non-Linear Timeline                  |  |
|  +-------------------------------------------------------------------+  |
+------------------------------------+------------------------------------+
                                     |
                          Tauri IPC / Shared Memory
                                     |
+------------------------------------+------------------------------------+
|                         RUST BACKEND CORE                               |
|                         (Tauri v2 + Rust)                               |
|                                                                         |
|  +-------------------+  +--------------------+  +--------------------+  |
|  |  Timeline & State |  |  Playback & Sync   |  |   Audio Engine     |  |
|  |  Graph (Clips)    |  |  Master Clock      |  |  (Mixing & Peaks)  |  |
|  +-------------------+  +--------------------+  +--------------------+  |
|  +-------------------+  +--------------------+  +--------------------+  |
|  |  Frame Cache &    |  |   Proxy Pipeline   |  |   Export Engine    |  |
|  |  Ring Buffer      |  |   (Background)     |  |   (FFmpeg Encode)  |  |
|  +-------------------+  +--------------------+  +--------------------+  |
|  +-------------------------------------------------------------------+  |
|  |                 FFmpeg / Hardware Decoders Bindings               |  |
|  +-------------------------------------------------------------------+  |
+-------------------------------------------------------------------------+
```

---

## 3. Tech Stack Breakdown

### Frontend (UI & Interaction)
* **Framework:** Svelte 5 (leveraging Runes for fine-grained reactivity and minimal JS overhead).
* **Language:** TypeScript.
* **Styling:** Tailwind CSS or Vanilla CSS Variables (Tokens) for an ultra-fast, modern, dark-themed UI.
* **Rendering Strategy:**
  * **Timeline Widget:** HTML5 2D Canvas (avoids thousands of DOM nodes during zoom/pan).
  * **Preview Viewport:** OffscreenCanvas / WebGL2 / WebGPU (with software fallback for zero-GPU setups).
  * **Audio Waveforms:** Precomputed peak data rendered via Canvas.

### Backend (Native Core & Media Engine)
* **Application Shell:** Tauri v2.
* **Language:** Rust (2024 edition).
* **Media Decoding/Encoding:** `ffmpeg-next` / direct `libavcodec`, `libavformat`, `libswscale`, `libswresample` bindings.
* **Audio Output & Mixing:** `cpal` / `rodio` with sample-accurate master clock synchronization.
* **Concurrency:** `tokio` (async runtime) + dedicated OS worker threads for decoding pipelines.

---

## 4. Performance & Low-Resource Strategies

Editing video on systems with **no dedicated GPU** and **limited RAM** requires specific architectural constraints:

### 4.1 Automatic Smart Proxy Workflow
* When heavy codecs (e.g., 4K H.264/H.265 with long GOPs) are imported, the background worker automatically generates lightweight editing proxies:
  * **Resolution:** 540p or 360p.
  * **Codec:** Fast-decoding intra-frame/low-complexity format (e.g., MJPEG, low-bitrate ProRes Proxy, or intermediate raw frames).
* Playback and scrubbing default to proxies; final export renders from the original source media.

### 4.2 Ring-Buffer Frame Cache
* Rather than loading long frame sequences into memory, Spacebar maintains a small, fixed-size **Ring Buffer** in Rust (e.g., max 60–120 frames in memory).
* As the playhead moves, forward frames are pre-decoded in a background thread and past frames are evicted to prevent memory leaks.

### 4.3 Canvas-Driven Timeline
* Multi-track timelines with hundreds of cuts cause DOM thrashing in traditional web apps. Spacebar renders tracks, clips, cut lines, handles, and timecode rulers onto an HTML5 Canvas at 60 FPS.

### 4.4 Fast Seeking & Keyframe Indexing
* A lightweight index of GOP keyframes (I-frames) is created on import to allow instantaneous rough scrubbing without decoding every inter-frame (B/P frames).

---

## 5. Core Data Models

```typescript
// Timeline Project Definition
interface Project {
  id: string;
  name: string;
  fps: number; // 24, 25, 30, 60
  width: number; // e.g., 1920
  height: number; // e.g., 1080
  sampleRate: number; // e.g., 48000
  tracks: Track[];
  assets: Asset[];
}

interface Track {
  id: string;
  name: string;
  type: 'video' | 'audio';
  index: number;
  muted: boolean;
  locked: boolean;
  volume: number; // 0.0 - 2.0
  clips: Clip[];
}

interface Clip {
  id: string;
  assetId: string;
  startInTimeline: number; // Time in microseconds / frames
  duration: number;        // Duration in microseconds / frames
  sourceIn: number;        // Trim start in source asset
  sourceOut: number;       // Trim end in source asset
  speed: number;           // Playback speed multiplier (1.0 = normal)
  transform?: ClipTransform;
  volume?: number;
}

interface ClipTransform {
  x: number;
  y: number;
  scaleX: number;
  scaleY: number;
  opacity: number;
}

interface Asset {
  id: string;
  filePath: string;
  proxyPath?: string;
  duration: number;
  width: number;
  height: number;
  fps: number;
  hasAudio: boolean;
  hasVideo: boolean;
  waveformPeaks?: Float32Array;
}
```

---

## 6. Tauri IPC Protocol

| Channel / Command | Payload | Return / Event | Description |
| :--- | :--- | :--- | :--- |
| `import_asset` | `{ path: string }` | `AssetMetadata` | Inspects file, starts peak extraction and proxy generation. |
| `seek_frame` | `{ frame: number, highQuality: boolean }` | `RenderedFrame` (Buffer/Texture) | Requests a specific timeline frame. |
| `play_timeline` | `{ startFrame: number, speed: number }` | Stream of frame notifications | Starts the master clock and audio/video playback thread. |
| `pause_timeline` | `void` | `void` | Stops playback thread and holds current frame. |
| `render_project` | `{ outputPath: string, settings: ExportSettings }` | Progress event stream | Renders timeline to disk using original source files. |

---

## 7. UI/UX Design System Guidelines

* **Theme:** Deep charcoal/neutral dark palette (e.g., `#121214`, `#1A1A1E`, `#26262B`). Minimal color distraction, high contrast for media.
* **Accent Color:** Focused subtle accent (e.g., Electric Blue `#3B82F6` or Clean Cyan `#06B6D4`) for playhead, selection rings, and active states.
* **Typography:** Clean sans-serif with tabular numeric figures (`Inter` / `JetBrains Mono` for timecodes).
* **Keyboard First:**
  * `Space`: Play / Pause
  * `J` / `K` / `L`: Shuttle backward / Pause / Shuttle forward
  * `C` / `Cmd+B` / `Ctrl+B`: Split clip at playhead
  * `I` / `O`: Set In / Out points
  * `Backspace` / `Delete`: Delete selected clip (Ripple delete with `Shift+Delete`)
  * `+` / `-` or `Ctrl+Wheel`: Zoom timeline

---

## 8. Development Phases & Roadmap

* **Phase 1: Project Skeleton & IPC Bridge**
  * Tauri v2 + Svelte 5 boilerplate.
  * Native file open dialogs and asset inspector.
* **Phase 2: Video Decoding & Preview Engine**
  * Rust FFmpeg pipeline: Demuxing, decoding, and piping RGB frame data to Svelte Canvas.
  * Audio synchronization and playback clock.
* **Phase 3: Interactive Canvas Timeline**
  * Multi-track rendering on Canvas.
  * Clip dragging, trimming, splitting, snapping, and zooming.
* **Phase 4: Optimization & Proxy Engine**
  * Background low-res proxy generation.
  * Ring-buffer frame caching and zero-GPU software fallbacks.
* **Phase 5: Audio Mixer, Transitions & Export**
  * Waveform visualization and volume envelopes.
  * Timeline rendering to MP4/H.264 export.
