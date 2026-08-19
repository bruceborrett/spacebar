# Spacebar — Detailed Implementation Plan (IMPLEMENTATION_PLAN.md)

> This document defines the engineering steps, data structures, IPC contracts, and acceptance criteria required to implement Spacebar according to the [ROADMAP.md](./ROADMAP.md).

---

## 🎯 Architectural Principles

1. **Rust Handles Heavy Computing:** Video decoding, audio mixing, proxy transcoding, frame caching, and export rendering live strictly in native Rust threads.
2. **Svelte Handles State & Layout:** Reactive stores, input dispatching, track hierarchy, and UI state live in Svelte 5 with fine-grained runes.
3. **Strict Memory Budgeting:** On systems with 4–8 GB RAM, the active frame cache must never exceed **250 MB**, and baseline idle memory must stay under **80 MB**.
4. **Deterministic Master Clock:** The audio stream (`cpal`) acts as the timeline master clock; video frames are synced to the audio clock, dropping or duplicating frames if necessary to prevent drift.

---

## 📅 Sprint Breakdown

---

### 🟢 Phase 1: Core Media Pipeline & Frame-Accurate Playback

#### Objective
Enable importing actual video/audio files, extracting their metadata via FFmpeg, decoding frames to raw RGB, and playing video/audio synchronously on the canvas monitor.

#### Tasks

##### 1.1 Native Media Prober & Demuxer
* **Rust Backend:**
  * Add `ffmpeg-next` (or direct `ffmpeg-sys-next`) to [Cargo.toml](./src-tauri/Cargo.toml).
  * Implement `MediaMetadata` extraction in `src-tauri/src/engine/decoder.rs`:
    * Container format, total duration in microseconds/frames.
    * Video stream: codec, width, height, FPS (num/den), pixel format, rotation metadata.
    * Audio stream: codec, sample rate, channels, bit rate.
  * Register Tauri command: `probe_media_file(path: String) -> Result<MediaMetadata, String>`.
* **Frontend:**
  * Update `MediaPool.svelte` to display true dimensions, codec tags, and exact duration.

##### 1.2 Video Frame Decoder & Pixel Converter
* **Rust Backend:**
  * Create `VideoDecoder` struct managing an `avcodec::decoder::Video` instance.
  * Implement `decode_frame_at(pts: i64) -> Result<RawFrameData, DecodeError>` using `swscale` to convert native YUV to RGBA8888.
  * Implement fast I-frame seeking using `avformat::context::Input::seek`.

##### 1.3 High-Speed Frame Delivery Pipeline
* **Tauri / IPC Bridge:**
  * Implement a custom Tauri protocol or binary IPC stream (e.g. `stream_timeline_frames`) that emits raw RGBA frame buffers directly to the frontend without JSON serialization overhead.
* **Frontend:**
  * In `PreviewMonitor.svelte`, receive the RGBA buffer and render directly via `ctx.putImageData(imageData, 0, 0)` or `createImageBitmap()`.

##### 1.4 Master Audio Engine & Clock Sync
* **Rust Backend:**
  * Add `cpal` to dependencies in `src-tauri/src/engine/audio.rs`.
  * Build a sample-accurate ring buffer audio output stream.
  * Expose the monotonic playback clock timestamp to sync video frames.

#### Phase 1 Verification & Acceptance Criteria
* [x] Can import standard `.mp4`, `.mov`, `.mkv`, and `.webm` files and inspect full metadata.
* [x] Hitting `Space` starts smooth video playback with in-sync audio.
* [x] Scrubbing the playhead updates the canvas frame accurately.
* [x] Audio and video stay in frame-accurate sync for a 10-minute continuous playback test.

---

### 🟢 Phase 2: Low-Resource & Proxy Performance Engine

#### Objective
Guarantee smooth 60fps playback and scrubbing on low-spec computers (dual-core CPU, 4GB RAM, integrated graphics) by hard-budgeting memory and automating proxy creation.

#### Tasks

##### 2.1 Smart Background Proxy Generator
* **Rust Backend (`src-tauri/src/engine/proxy.rs`):**
  * Spawn a low-priority background thread using `tokio::task::spawn_blocking`.
  * Transcode imported source clips to a standardized intra-frame proxy format:
    * Resolution: 540p (`960x540`) or 360p (`640x360`).
    * Codec: MJPEG or fast intra-H.264 (GOP size = 1).
  * Emit proxy progress events (`proxy-progress-{assetId}`) to the frontend.
* **Frontend:**
  * Display a subtle progress ring on media pool cards while proxies generate.
  * Preview monitor automatically swaps to proxy stream during playback and editing.

##### 2.2 Ring-Buffer Frame Cache
* **Rust Backend (`src-tauri/src/engine/cache.rs`):**
  * Implement `RingBufferCache` with a strict limit of 60 frames (approx. 60–120 MB RAM at 540p/1080p).
  * As the playhead advances, forward frames are pre-decoded in a worker thread.
  * Expired frames behind the playhead are pruned instantly from memory.

##### 2.3 Audio Waveform Peak Precomputation
* **Rust Backend (`src-tauri/src/engine/audio.rs`):**
  * During file import, extract audio amplitude peaks (min/max pairs per 256 samples).
  * Save cached `.peaks` binary file alongside proxies in the app cache directory.
* **Frontend:**
  * Timeline canvas reads peak arrays to render audio waveforms instantly at any zoom level without audio re-decoding.

##### 2.4 Adaptive Scrubbing Downsampler
* **Frontend (`src/state/playback.svelte.ts`):**
  * Detect high scrub velocity (> 15 frames per second mouse movement).
  * During high-velocity scrub, request half-resolution frames; when mouse stops, render full resolution frame.

#### Phase 2 Verification & Acceptance Criteria
* [x] System RAM usage stays strictly under 250MB during active editing.
* [x] CPU usage on integrated graphics systems stays below 35% during continuous playback.
* [x] Scrubbing backwards and forwards produces zero UI freezes.

---

### 🟢 Phase 3: Non-Linear Editing & Timeline Interactions

#### Objective
Build a fluid, responsive multi-track editing workspace with standard keyboard shortcuts, clip manipulation, split/trim tools, and unlimited non-destructive undo/redo.

#### Tasks

##### 3.1 Canvas Multi-Track Timeline Engine
* **Frontend (`src/components/timeline/`):**
  * Replace DOM-based clip containers with an optimized HTML5 2D Canvas track renderer.
  * Support sub-pixel horizontal scrolling, pinch-to-zoom, and mini-map navigation.
  * Render clip handles, cut lines, audio waveforms, and clip name overlays on canvas.

##### 3.2 Editing Toolset Implementation
* **Svelte State (`src/state/project.svelte.ts`):**
  * **Selection Tool (`V`):** Drag clips across tracks, snap to adjacent clip edges or playhead with magnet threshold (8px).
  * **Razor Tool (`C` / `Ctrl+B`):** Split selected clip or all track clips under the playhead into two independent clips with preserved trim offsets.
  * **Trim In / Trim Out:** Drag left/right edge of clip to adjust `source_in` / `source_out` with live preview.
  * **Ripple Delete (`Shift+Delete`):** Delete selected clip and shift all subsequent clips on that track to the left.

##### 3.3 Transactional Undo / Redo Stack
* **Frontend (`src/state/history.svelte.ts`):**
  * Implement an immutable Command Pattern history stack:
    * `execute(command: Command)`
    * `undo()`
    * `redo()`
  * Cap history depth to 100 actions.

##### 3.4 Track Graph Management
* **Frontend & Backend:**
  * Add video tracks (V1, V2, V3...) and audio tracks (A1, A2, A3...).
  * Implement track mute, solo, and lock toggles.

#### Phase 3 Verification & Acceptance Criteria
* [x] Can assemble a 20-clip sequence across multiple tracks smoothly.
* [x] Splitting, moving, and trimming clips updates the preview monitor instantly.
* [x] `Ctrl+Z` reliably undoes cuts, trims, and moves without corrupting project state.

---

### 🟢 Phase 4: Transforms, Compositing & Audio Mixing (Completed)

#### Objective
Implement clip-level positioning, scaling, opacity compositing, audio volume curves, and basic transitions.

#### Tasks

##### 4.1 Transform & Compositing Pipeline
* **Rust Compositing Engine (`src-tauri/src/engine/compositor.rs`):**
  * [x] Apply affine transformations: Translation `(x, y)`, Scale `(sx, sy)`, Rotation `(theta)`, Opacity `(alpha)` with high-quality bilinear interpolation.
  * [x] Layer multiple video tracks from bottom to top (V1 under V2) with Porter-Duff alpha compositing.
* **Frontend (`PreviewMonitor.svelte` & `Inspector.svelte`):**
  * [x] Interactive on-screen transform gizmo in the preview monitor (bounding box with move, 4 corner scale handles, and rotation handle).
  * [x] Numeric scrub inputs for Position X/Y, Scale, Rotation, Opacity, Speed, and Transitions in Inspector.

##### 4.2 Audio Mixer & Keyframable Volume Envelopes
* **Rust Backend (`src-tauri/src/engine/audio.rs`):**
  * [x] Multi-track audio summing and per-track volume scaling.
  * [x] Dynamic soft saturation limiter on the master output to eliminate digital clipping past 0dBFS.
  * [x] S-curve fade-in and fade-out envelope calculation and linear keyframe volume interpolation.
* **Frontend (`Timeline.svelte` & `AudioMeter.svelte`):**
  * [x] Render interactive volume envelope line on audio clips with draggable fade-in and fade-out handles.
  * [x] Real-time stereo dB peak meters with peak hold indicators connected to backend audio engine.

##### 4.3 Essential Video Transitions
* **Rust Backend & Compositor (`src-tauri/src/engine/compositor.rs`):**
  * [x] **Cross Dissolve** (smooth alpha blend).
  * [x] **Dip to Black / Dip to White**.
  * [x] **Wipe Left / Wipe Right**.
  * [x] **Slide Left / Slide Right**.
* **Frontend (`Timeline.svelte` & `Inspector.svelte`):**
  * [x] Visual transition in/out badges and diagonal slice rendering on timeline video clips.
  * [x] Inspector dropdowns and frame duration configuration for In/Out transitions.

#### Phase 4 Verification & Acceptance Criteria
* [x] Multi-track picture-in-picture (two overlapping video tracks) composites cleanly.
* [x] Audio fades in and out smoothly with zero clicks/pops via smooth sine curves.
* [x] Audio meters accurately reflect master gain changes and peak levels.
* [x] End-to-end Rust integration test suite (`tests/phase4_verification_test.rs`) passing 100%.

---

### 🔵 Phase 5: Multi-Format Export Engine

#### Objective
Render the composed timeline to final video files directly from original source media using multi-threaded FFmpeg encoding.

#### Tasks

##### 5.1 Native Timeline Render Graph
* **Rust Backend (`src-tauri/src/engine/export.rs`):**
  * Build a deterministic frame render iterator that walks the timeline from Frame 0 to Frame N.
  * For each frame:
    1. Read original source clips (bypassing proxies).
    2. Apply transforms, compositing, and active transitions.
    3. Mix corresponding audio samples.
    4. Send raw video/audio frames to the FFmpeg output encoder.

##### 5.2 Format & Preset Manager
* **Encoding Configurations:**
  * **MP4 (H.264 / AAC):** Hardware-accelerated (VAAPI/NVENC/QuickSync) with CPU software fallback (`libx264`).
  * **WebM (VP9 / Opus):** Web-optimized format.
  * **ProRes / DNxHR:** High-quality master export.
* **Platform Presets:**
  * YouTube 1080p / 4K.
  * TikTok / Instagram Reels (1080x1920 vertical).
  * Discord Web (<25 MB target bitrate).

##### 5.3 Export Progress & CPU Throttling
* **Rust / Tauri IPC:**
  * Emit export progress events (`{ current_frame, total_frames, fps, eta_seconds }`).
  * Add configurable thread count limiter to prevent system freezing on weak CPUs.
* **Frontend (`ExportModal.svelte`):**
  * Export configuration dialog with resolution, framerate, and preset dropdowns.
  * Real-time progress bar with cancel button.

#### Phase 5 Verification & Acceptance Criteria
* [ ] Can export a multi-track project with transitions to a valid MP4 file playable in VLC / QuickTime / Chrome.
* [ ] Export speed is optimized and does not freeze the host operating system.
* [ ] Output video matches the preview timeline frame-for-frame.

---

### 🟣 Phase 6: Creative Tools & Workflow Ergonomics

#### Objective
Add title cards, subtitle generation, speed ramping, color correction, context menus, and project archiving.

#### Tasks

##### 6.1 Text & Titles Generator
* Lightweight vector/canvas text generator rendering onto video tracks with custom fonts, colors, and shadows.

##### 6.2 Subtitle & Caption Engine
* Import and export `.srt` and `.vtt` files.
* Synchronized subtitle track on the timeline with editable caption blocks.

##### 6.3 Speed Ramping & Reverse Playback
* Variable clip speed multiplier (0.25x to 10x) and reverse decode index.

##### 6.4 Minimalist Color Grading
* Lift, Gamma, Gain color wheels.
* 3D LUT loader (`.cube` file parser) applied via 3D texture lookup.

##### 6.5 Project Portability & Auto-Recovery
* Periodic auto-save to `.spacebar` project file.
* "Export Project Bundle" utility to zip the project file and all linked media into a portable folder.

##### 6.6 Ergonomic Context Menus & Timeline Quick Actions
* **Frontend (`src/components/timeline/` & `src/components/ui/`):**
  * Implement lightweight, dark-themed context menu component responding to right-click events on timeline canvas clips and tracks.
  * Clip actions: Split at Playhead, Delete, Ripple Delete, Duplicate, Speed/Duration dialog trigger, Reset Transform.
  * Track actions: Add Track, Delete Track, Rename Track, Mute/Solo/Lock toggles.

---

## 🛠️ Next Sprint: Starting Phase 4
 
To begin **Phase 4 (Transforms, Compositing & Audio Mixing)**, the next implementation sprint will:
1. Implement Transform & visual compositing pipeline (Position, Scale, Rotation, Opacity).
2. Implement Multi-track audio summing mixer, soft limiter, and volume envelope curves.
3. Build essential video transition shaders (Cross Dissolve, Dip to Black/White, Wipe/Slide).

