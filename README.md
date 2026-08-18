# Spacebar 🎬

> A minimal, fast, and elegant cross-platform desktop video editor engineered for high performance on low-resource hardware.

---

## 🌟 Overview

**Spacebar** is a modern non-linear video editor (NLE) designed to provide an uncluttered, intuitive editing workflow while running smoothly on machines with limited RAM, modest CPUs, and no dedicated graphics card.

Built with **Svelte 5** and **Tauri v2 (Rust)**, Spacebar splits its responsibilities cleanly: an ultra-reactive webview for the user interface and a native, multi-threaded Rust media engine for frame decoding, audio mixing, and export pipelines.

---

## 🛠️ Architecture & Tech Stack

```
spacebar/
├── src/                      # Frontend UI (Svelte 5 + TypeScript + Canvas)
│   ├── components/           # UI Components (Timeline, Monitor, MediaPool, Inspector)
│   ├── lib/                  # Utilities, Canvas math, Timecode helpers, IPC client
│   ├── state/                # Project & Playback reactive stores (Svelte Runes)
│   └── styles/               # Design tokens, typography, dark theme variables
├── src-tauri/                # Native Backend (Rust + Tauri v2)
│   ├── src/
│   │   ├── commands/         # Tauri IPC Command handlers
│   │   ├── engine/           # Video decoding, proxy generator, ring-buffer cache
│   │   ├── models/           # Data models (Project, Track, Clip, Asset)
│   │   ├── main.rs           # Application entrypoint
│   │   └── lib.rs            # App setup & plugin configuration
│   ├── Cargo.toml            # Rust dependencies (ffmpeg-next, cpal, tokio, etc.)
│   └── tauri.conf.json       # Tauri window & security configurations
├── SPEC.md                   # Full Architectural & Technical Specification
└── README.md
```

* **Frontend:** [Svelte 5](https://svelte.dev/) + [TypeScript](https://www.typescriptlang.org/) + HTML5 Canvas (for 60fps timeline rendering).
* **Native Desktop Shell:** [Tauri v2](https://tauri.app/) (utilizes lightweight OS native webview: ~30-50MB RAM).
* **Video & Audio Processing Core:** [Rust](https://www.rust-lang.org/) + [FFmpeg](https://ffmpeg.org/) (`libavcodec`, `libavformat`, `libswscale`, `libswresample`).
* **Audio Playback:** `cpal` with sample-accurate master clock synchronization.

---

## ⚡ Performance Features for Low-Resource Hardware

* **Automatic Background Proxies:** Instantly generates low-resolution (360p/540p) fast-decoding proxies for smooth timeline scrubbing without CPU choking.
* **Ring-Buffer Frame Cache:** Fixed-size RAM cache decodes only frames immediately adjacent to the playhead, keeping memory footprints strictly controlled.
* **Canvas-Accelerated Timeline:** Renders multi-track timelines directly via HTML5 2D Canvas to avoid thousands of DOM elements during zooming/panning.
* **Zero-GPU Fallbacks:** Uses CPU SIMD-optimized software blitting when no hardware GPU acceleration is available.

---

## 🚀 Getting Started

### Prerequisites

1. **Node.js:** v18+ or v22+ (along with `pnpm`, `npm`, or `bun`)
2. **Rust & Cargo:** Stable Rust (1.78+) installed via [rustup](https://rustup.rs/)
3. **System Dependencies:**
   * **Ubuntu 24.04+ (Noble) / Debian 13+:**
     ```bash
     sudo apt update && sudo apt install -y \
       build-essential pkg-config libglib2.0-dev libgtk-3-dev \
       libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev \
       patchelf libssl-dev libasound2-dev libavcodec-dev libavformat-dev \
       libavutil-dev libswscale-dev libswresample-dev
     ```
   * **Ubuntu 22.04 (Jammy) / Debian 12:**
     ```bash
     sudo apt update && sudo apt install -y \
       build-essential pkg-config libglib2.0-dev libgtk-3-dev \
       libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev \
       patchelf libssl-dev libasound2-dev libavcodec-dev libavformat-dev \
       libavutil-dev libswscale-dev libswresample-dev
     ```
   * **Fedora:** `sudo dnf install @development-tools webkit2gtk4.1-devel libayatana-appindicator-devel librsvg2-devel alsa-lib-devel ffmpeg-free-devel`
   * **Arch Linux:** `sudo pacman -S base-devel webkit2gtk-4.1 libayatana-appindicator librsvg alsa-lib ffmpeg`
   * **macOS:** `brew install ffmpeg`
   * **Windows:** Install FFmpeg dev packages via `vcpkg` or pre-built binaries.

### Running Development Build

```bash
# 1. Install frontend dependencies
npm install  # or pnpm install

# 2. Run in development mode (launches Vite dev server + Tauri desktop window)
npm run tauri dev
```

---

## 📖 Documentation

For detailed technical specifications, data models, IPC protocols, and roadmap, see [SPEC.md](file:///home/bruce/Projects/spacebar/SPEC.md).

---

## 📄 License

MIT License.
