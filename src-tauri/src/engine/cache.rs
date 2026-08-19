use crate::engine::decoder::VideoDecoder;
use base64::Engine;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct CachedFrame {
    pub width: u32,
    pub height: u32,
    pub frame_idx: i64,
    pub rgba_data: Vec<u8>,
    pub base64: String,
    pub size_bytes: usize,
}

impl CachedFrame {
    pub fn new(width: u32, height: u32, frame_idx: i64, rgba_data: Vec<u8>, base64: String) -> Self {
        let size_bytes = rgba_data.len() + base64.len();
        Self {
            width,
            height,
            frame_idx,
            rgba_data,
            base64,
            size_bytes,
        }
    }
}

/// Fixed-size Ring-Buffer frame cache with memory budgeting (strict < 250MB limit, default 120MB cap / 60 frames).
pub struct FrameCache {
    max_frames: usize,
    max_bytes: usize,
    current_bytes: Mutex<usize>,
    cache: Mutex<HashMap<String, CachedFrame>>,
    order: Mutex<VecDeque<String>>,
    prefetch_in_flight: Arc<AtomicBool>,
}

impl Default for FrameCache {
    fn default() -> Self {
        // Strict limit: 60 frames or 120MB RAM (whichever is reached first)
        Self::new(60, 120 * 1024 * 1024)
    }
}

impl FrameCache {
    pub fn new(max_frames: usize, max_bytes: usize) -> Self {
        Self {
            max_frames: max_frames.max(1),
            max_bytes: max_bytes.max(1),
            current_bytes: Mutex::new(0),
            cache: Mutex::new(HashMap::new()),
            order: Mutex::new(VecDeque::new()),
            prefetch_in_flight: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn get(&self, key: &str) -> Option<CachedFrame> {
        let cache = self.cache.lock().ok()?;
        cache.get(key).cloned()
    }

    pub fn contains(&self, key: &str) -> bool {
        let cache = self.cache.lock().ok();
        cache.map(|c| c.contains_key(key)).unwrap_or(false)
    }

    pub fn insert(&self, key: String, frame: CachedFrame) {
        if let (Ok(mut cache), Ok(mut order), Ok(mut cur_bytes)) = (
            self.cache.lock(),
            self.order.lock(),
            self.current_bytes.lock(),
        ) {
            let frame_size = frame.size_bytes;

            if let Some(existing) = cache.get(&key) {
                *cur_bytes = cur_bytes.saturating_sub(existing.size_bytes) + frame_size;
                cache.insert(key, frame);
                return;
            }

            // Evict oldest frames if frame count or memory budget exceeded
            while (order.len() >= self.max_frames || *cur_bytes + frame_size > self.max_bytes)
                && !order.is_empty()
            {
                if let Some(old_key) = order.pop_front() {
                    if let Some(removed) = cache.remove(&old_key) {
                        *cur_bytes = cur_bytes.saturating_sub(removed.size_bytes);
                    }
                }
            }

            *cur_bytes += frame_size;
            order.push_back(key.clone());
            cache.insert(key, frame);
        }
    }

    /// Prune frames behind the playhead that are further than `max_behind` frames away
    pub fn prune_behind_playhead(&self, current_frame: i64, max_behind: i64) {
        if let (Ok(mut cache), Ok(mut order), Ok(mut cur_bytes)) = (
            self.cache.lock(),
            self.order.lock(),
            self.current_bytes.lock(),
        ) {
            let min_allowed_frame = current_frame - max_behind;
            let mut retained_order = VecDeque::new();

            while let Some(key) = order.pop_front() {
                if let Some(frame) = cache.get(&key) {
                    if frame.frame_idx < min_allowed_frame {
                        if let Some(removed) = cache.remove(&key) {
                            *cur_bytes = cur_bytes.saturating_sub(removed.size_bytes);
                        }
                    } else {
                        retained_order.push_back(key);
                    }
                }
            }

            *order = retained_order;
        }
    }

    /// Pre-decode upcoming frames ahead of the current playhead in a single batch
    pub fn prefetch_ahead(
        self: &Arc<Self>,
        decoder: Arc<VideoDecoder>,
        file_path: String,
        current_frame: i64,
        count: usize,
        asset_fps: f64,
        target_w: u32,
        target_h: u32,
    ) {
        // Prevent concurrent prefetch workers from piling up and pegging CPU
        if self
            .prefetch_in_flight
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }

        let cache_clone = self.clone();
        let in_flight = self.prefetch_in_flight.clone();

        std::thread::spawn(move || {
            let fps = if asset_fps > 0.0 { asset_fps } else { 30.0 };
            let start_frame = current_frame + 1;
            let start_time_secs = (start_frame as f64) / fps;

            // Batch decode all upcoming frames in 1 single fast FFmpeg process
            if let Ok(frames) = decoder.decode_batch_frames(
                &file_path,
                start_time_secs,
                count,
                fps,
                target_w,
                target_h,
            ) {
                for (offset, raw_frame) in frames.into_iter().enumerate() {
                    let frame_idx = start_frame + (offset as i64);
                    let key = format!("{}:{}:{}:{}", file_path, frame_idx, target_w, target_h);
                    if !cache_clone.contains(&key) {
                        let base64_str = base64::engine::general_purpose::STANDARD.encode(&raw_frame.rgba_data);
                        let cached = CachedFrame::new(
                            raw_frame.width,
                            raw_frame.height,
                            frame_idx,
                            raw_frame.rgba_data,
                            base64_str,
                        );
                        cache_clone.insert(key, cached);
                    }
                }
            }

            in_flight.store(false, Ordering::SeqCst);
        });
    }

    pub fn clear(&self) {
        if let (Ok(mut cache), Ok(mut order), Ok(mut cur_bytes)) = (
            self.cache.lock(),
            self.order.lock(),
            self.current_bytes.lock(),
        ) {
            cache.clear();
            order.clear();
            *cur_bytes = 0;
        }
    }

    pub fn len(&self) -> usize {
        self.cache.lock().map(|c| c.len()).unwrap_or(0)
    }

    pub fn memory_usage_bytes(&self) -> usize {
        self.current_bytes.lock().map(|b| *b).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_cache_count_eviction() {
        let cache = FrameCache::new(3, 100 * 1024 * 1024);
        for i in 0..5 {
            let dummy = CachedFrame::new(
                10,
                10,
                i,
                vec![0; 400],
                format!("data_{}", i),
            );
            cache.insert(format!("frame_{}", i), dummy);
        }

        assert_eq!(cache.len(), 3);
        assert!(cache.get("frame_0").is_none());
        assert!(cache.get("frame_1").is_none());
        assert!(cache.get("frame_2").is_some());
        assert!(cache.get("frame_3").is_some());
        assert!(cache.get("frame_4").is_some());
    }

    #[test]
    fn test_frame_cache_memory_budget_eviction() {
        // Max memory budget 1000 bytes, each frame is ~400 bytes
        let cache = FrameCache::new(10, 1000);
        for i in 0..4 {
            let dummy = CachedFrame::new(
                10,
                10,
                i,
                vec![0; 400],
                format!("data_{}", i),
            );
            cache.insert(format!("frame_{}", i), dummy);
        }

        // 4 frames * 400 bytes = 1600 bytes, which exceeds 1000, so only <= 2 frames should remain
        assert!(cache.memory_usage_bytes() <= 1000);
        assert!(cache.len() <= 2);
    }

    #[test]
    fn test_prune_behind_playhead() {
        let cache = FrameCache::new(10, 100 * 1024 * 1024);
        for i in 0..10 {
            let dummy = CachedFrame::new(
                10,
                10,
                i,
                vec![0; 100],
                format!("d{}", i),
            );
            cache.insert(format!("frame_{}", i), dummy);
        }

        assert_eq!(cache.len(), 10);
        // Playhead is at frame 8, prune anything older than 8 - 3 = 5
        cache.prune_behind_playhead(8, 3);

        assert!(cache.get("frame_0").is_none());
        assert!(cache.get("frame_4").is_none());
        assert!(cache.get("frame_5").is_some());
        assert!(cache.get("frame_9").is_some());
    }
}
