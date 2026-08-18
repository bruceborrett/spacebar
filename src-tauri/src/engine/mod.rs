//! Spacebar Native Media Engine
//! Handles media demuxing, decoding, frame caching, audio mixing, and export pipelines.

pub mod cache;

pub mod proxy {
    /// Background proxy generator for low-spec playback
    #[derive(Debug, Default)]
    pub struct ProxyGenerator;
}

pub mod audio;

pub mod decoder;

pub mod export {
    /// Final timeline render and encoder
    #[derive(Debug, Default)]
    pub struct ExportEngine;
}
