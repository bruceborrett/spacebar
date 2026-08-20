# Spacebar — Product Roadmap (ROADMAP.md)

> A prioritized roadmap for building **Spacebar**, a minimal, fast, and elegant cross-platform desktop video editor engineered for high performance on low-resource hardware.

---

## 🧭 Roadmap Overview

The development of Spacebar is strictly prioritized to solve the hardest technical challenges first: **deterministic media decoding, audio sync, and memory optimization on low-end hardware**, before layering on editing ergonomics, compositing, and creative tools.

```
┌────────────────────────────────────────────────────────────────────────────────┐
│  PHASE 1: Core Media Pipeline & Frame-Accurate Playback (Foundation)          │
├────────────────────────────────────────────────────────────────────────────────┤
│  PHASE 2: Low-Resource Performance Suite (Smooth on Weak Hardware)             │
├────────────────────────────────────────────────────────────────────────────────┤
│  PHASE 3: Non-Linear Editing & Timeline Interactions (Core Editor)             │
├────────────────────────────────────────────────────────────────────────────────┤
│  PHASE 4: Transforms, Compositing & Audio Mixing                               │
├────────────────────────────────────────────────────────────────────────────────┤
│  PHASE 5: Multi-Format Export Engine                                           │
├────────────────────────────────────────────────────────────────────────────────┤
│  PHASE 6: Creative Tools & Workflow Ergonomics (Polish & Expand)               │
└────────────────────────────────────────────────────────────────────────────────┘
```

---

## 🟢 Phase 1: Core Media Pipeline & Frame-Accurate Playback (Foundation)

_Goal: Demux, decode, and synchronously play video and audio frames with zero drift._

- [x] **1.1 Native Media Prober (`ffmpeg-next` / `libavformat`)**
  - Probes file duration, video streams, audio streams, frame rate, resolution, pixel format, and audio sample rate.
- [x] **1.2 Native Video Frame Decoder (`libavcodec` / `libswscale`)**
  - High-performance decoding pipeline converting native video formats (H.264, MP4, MOV, WebM, MKV) to RGBA raw pixel buffers.
- [x] **1.3 Zero-Overhead Frame Delivery to Webview**
  - Direct frame streaming pipeline from Rust to Svelte's HTML5 Canvas preview monitor with minimal CPU copy overhead.
- [x] **1.4 Sample-Accurate Master Audio Clock (`cpal`)**
  - Native audio playback thread providing the master monotonic clock to drive video frame sync.
- [x] **1.5 Keyframe-Aware Scrubbing & Seeking**
  - Immediate I-frame jump algorithm during scrubbing for fast response without decoding intermediate B/P frames.

---

## 🟢 Phase 2: Low-Resource Performance Suite (Smooth on Weak Hardware)

_Goal: Prevent CPU throttling, RAM spikes, and UI lag on machines with integrated graphics and 4–8 GB RAM._

- [x] **2.1 Automatic Background Smart Proxies**
  - Background worker that automatically transcodes imported heavy media into lightweight intra-frame proxies (e.g., 360p / 540p ProRes Proxy or MJPEG).
- [x] **2.2 Fixed-Size Ring-Buffer Frame Cache**
  - Strict RAM budget (e.g., maximum 60–120 frames in memory). Pre-decodes upcoming frames in a background thread and immediately evicts old frames.
- [x] **2.3 Multi-Scale Audio Waveform Peak Precomputation**
  - Precalculates min/max audio peaks into a compact binary format (`.peaks`), allowing 60fps waveform rendering during timeline zooming.
- [x] **2.4 Adaptive Scrubbing Downsampling**
  - Automatically lowers preview resolution during rapid timeline scrubbing to guarantee 60fps responsiveness, restoring full fidelity on pause.

---

## 🟢 Phase 3: Non-Linear Editing & Timeline Interactions (Core Editor)

_Goal: A responsive, modern timeline workflow for cutting, trimming, and arranging clips._

- [x] **3.1 High-Performance Multi-Track Canvas Timeline**
  - 60fps Canvas-rendered timeline tracks supporting infinite zoom, horizontal panning, and sub-frame snapping.
- [x] **3.2 Core Editing Toolset**
  - Selection Tool (`V`): Drag, move, and snap clips across video and audio tracks.
  - Razor Blade / Split Tool (`C` / `Ctrl+B`): Frame-accurate clip cutting.
  - Trim Handles: In/Out trim handles with live preview updates.
  - Ripple Delete (`Shift+Delete`): Remove selected clip and close the timeline gap automatically.
- [x] **3.3 Media Pool Drag-and-Drop**
  - Direct drag-and-drop from the Media Pool onto timeline tracks with auto-alignment and track type validation.
- [x] **3.4 Non-Destructive Undo / Redo Command History**
  - Complete transactional command history stack for all timeline modifications (`Ctrl+Z` / `Ctrl+Y`).
- [x] **3.5 Track Controls**
  - Track add, delete, rename, reorder, mute, solo, and lock states.

---

## 🟡 Phase 4: Transforms, Compositing & Audio Mixing

_Goal: Clip layouts, layering, volume control, and clean transitions._

- [x] **4.1 Visual Transform Engine**
  - Real-time Position (X, Y), Scale (Uniform & Non-uniform), Rotation, Opacity, and Anchor points.
- [x] **4.2 Audio Mixing & Volume Envelopes**
  - Track and clip gain controls, keyframable volume curves, fade-in / fade-out handles, and stereo panning.
- [x] **4.3 CPU/Shader-Optimized Essential Transitions**
  - Cross Dissolve / Crossfade, Dip to Black / Dip to White, Push / Slide, and Wipe transitions.
- [x] **4.4 Master Limiter & Soft Clipper**
  - Built-in dynamic limiter to protect against digital audio distortion and clipping during playback and export.

---

## 🔵 Phase 5: Multi-Format Export Engine

_Goal: Fast, reliable timeline rendering to final video files._

- [ ] **5.1 Native Multi-Threaded FFmpeg Render Pipeline**
  - Composites timeline tracks and renders final video directly from original source media files.
- [ ] **5.2 Broad Codec & Container Support**
  - Video: MP4 (H.264, H.265/HEVC), WebM (VP9), ProRes.
  - Audio: AAC, MP3, WAV, FLAC.
- [ ] **5.3 Export Presets**
  - Quick presets: YouTube (1080p, 4K), TikTok / Instagram Reels (9:16 vertical 1080x1920), Discord (<25MB), and custom bitrate settings.
- [ ] **5.4 Background Export Queue with CPU Throttling**
  - Background export process with real-time percentage/time estimation and thread throttling to keep the OS responsive.

---

## 🟣 Phase 6: Creative Tools & Workflow Ergonomics

_Goal: Advanced creator features and polish._

- [ ] **6.1 Text & Titles Generator**
  - Minimalist typography overlay engine, custom fonts, text backgrounds, and animated lower-thirds.
- [ ] **6.2 Subtitle & Caption Engine**
  - Import, export, and editing of `.srt` and `.vtt` subtitles with optional burned-in rendering.
- [ ] **6.3 Speed Controls & Reverse Playback**
  - Constant speed multipliers (0.25x slow-motion to 10x fast-forward) and reverse playback.
- [ ] **6.4 Minimalist Color Grading**
  - Lift / Gamma / Gain wheels, Saturation, Contrast, Temperature, and 3D LUT (`.cube`) support.
- [ ] **6.5 Project Portability & Crash Recovery**
  - Auto-save timer, emergency recovery on crash, and single-click "Archive Project" bundling.
- [ ] **6.6 Ergonomic Context Menus & Timeline Quick Actions**
  - Right-click context menus for timeline clips and tracks (Cut/Split, Delete, Ripple Delete, Duplicate, Speed/Duration, Reset Transforms).

---

## 📄 Related Documents

- [Technical Specification (SPEC.md)](./SPEC.md)
- [Detailed Implementation Plan (IMPLEMENTATION_PLAN.md)](./IMPLEMENTATION_PLAN.md)
- [Project Overview (README.md)](./README.md)
