//! Spacebar Native Media Engine
//! Handles media demuxing, decoding, frame caching, audio mixing, and export pipelines.

pub mod cache;

pub mod proxy;

pub mod audio;

pub mod compositor;

pub mod decoder;

pub mod export {
    /// Final timeline render and encoder
    #[derive(Debug, Default)]
    pub struct ExportEngine;
}
