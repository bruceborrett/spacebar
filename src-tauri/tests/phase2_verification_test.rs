use spacebar_lib::engine::audio::{extract_audio_peaks, AudioPeaks};
use spacebar_lib::engine::cache::{CachedFrame, FrameCache};
use spacebar_lib::engine::decoder::VideoDecoder;
use spacebar_lib::engine::proxy::{ProxyConfig, ProxyGenerator};
use std::path::Path;

#[test]
fn test_phase2_proxy_generation_and_playback_pipeline() {
    let formats = [
        "../samples/test_video.mp4",
        "../samples/test_video.webm",
        "../samples/test_video.mkv",
        "../samples/test_video.mov",
    ];

    let temp_dir = std::env::temp_dir().join("spacebar_phase2_test");
    let generator = ProxyGenerator::new(temp_dir.clone(), ProxyConfig::default());
    let decoder = VideoDecoder::new();

    for (idx, sample) in formats.iter().enumerate() {
        if Path::new(sample).exists() {
            let asset_id = format!("phase2_test_asset_{}", idx);
            let res = generator.generate_proxy(&asset_id, sample, 5.0, |_| {});
            assert!(res.is_ok(), "Proxy generation failed for {}", sample);

            let proxy_path = res.unwrap();
            assert!(Path::new(&proxy_path).exists(), "Proxy file missing for {}", sample);

            // Test decoding frames from proxy file
            let frame = decoder
                .decode_frame_at(&proxy_path, 1.0, Some(480), Some(270))
                .expect(&format!("Frame decode from proxy failed for {}", sample));

            assert_eq!(frame.width, 480);
            assert_eq!(frame.height, 270);
            assert_eq!(frame.rgba_data.len(), 480 * 270 * 4);

            // Clean up proxy
            let _ = std::fs::remove_file(proxy_path);
        }
    }

    let _ = std::fs::remove_dir_all(temp_dir);
}

#[test]
fn test_phase2_strict_memory_budgeting_under_heavy_scrub() {
    // Phase 2 hard budget requirement: active frame cache memory must stay below 120MB (< 250MB system budget)
    let max_budget_bytes = 120 * 1024 * 1024; // 120MB
    let cache = FrameCache::new(60, max_budget_bytes);

    // Simulate 300 rapid scrub steps with 1080p frames (approx 8.3 MB per frame)
    let frame_bytes_len = 1920 * 1080 * 4; // ~8.29 MB
    for frame_idx in 0..300 {
        let dummy_rgba = vec![128u8; frame_bytes_len];
        let dummy_b64 = "x".repeat(100);
        let cached = CachedFrame::new(1920, 1080, frame_idx, dummy_rgba, dummy_b64);
        cache.insert(format!("frame_{}", frame_idx), cached);

        // Verify that memory never exceeds budget
        assert!(
            cache.memory_usage_bytes() <= max_budget_bytes,
            "Memory usage {} exceeded budget {}",
            cache.memory_usage_bytes(),
            max_budget_bytes
        );
        assert!(
            cache.len() <= 60,
            "Frame cache length {} exceeded max 60 frames",
            cache.len()
        );
    }

    // Verify playhead window pruning
    cache.prune_behind_playhead(290, 15);
    assert!(cache.get("frame_200").is_none());
    assert!(cache.memory_usage_bytes() <= max_budget_bytes);
}

#[test]
fn test_phase2_audio_waveform_peaks_and_caching() {
    let sample = "../samples/test_video.mp4";
    if Path::new(sample).exists() {
        let asset_id = "phase2_audio_test_asset";
        let peaks = extract_audio_peaks(asset_id, sample, Some(8000), Some(256))
            .expect("Audio peak extraction failed");

        assert!(peaks.total_peaks > 0);
        assert_eq!(peaks.min_peaks.len(), peaks.total_peaks);
        assert_eq!(peaks.max_peaks.len(), peaks.total_peaks);

        for (min, max) in peaks.min_peaks.iter().zip(peaks.max_peaks.iter()) {
            assert!(*min <= 0.0, "Min peak should be <= 0.0, got {}", min);
            assert!(*max >= 0.0, "Max peak should be >= 0.0, got {}", max);
        }

        // Verify disk cache retrieval
        let cached = AudioPeaks::load_from_cache(asset_id).expect("Cache file should exist");
        assert_eq!(cached.total_peaks, peaks.total_peaks);
    }
}
