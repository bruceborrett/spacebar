use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct CachedFrame {
    pub width: u32,
    pub height: u32,
    pub rgba_data: Vec<u8>,
    pub base64: String,
}

/// Fixed-size Ring-Buffer / LRU frame cache for low-resource memory budgeting (strict < 250MB limit).
pub struct FrameCache {
    max_frames: usize,
    cache: Mutex<HashMap<String, CachedFrame>>,
    order: Mutex<VecDeque<String>>,
}

impl Default for FrameCache {
    fn default() -> Self {
        Self::new(60) // Store up to 60 frames in RAM (approx 50-80MB at 640x360)
    }
}

impl FrameCache {
    pub fn new(max_frames: usize) -> Self {
        Self {
            max_frames: max_frames.max(1),
            cache: Mutex::new(HashMap::new()),
            order: Mutex::new(VecDeque::new()),
        }
    }

    pub fn get(&self, key: &str) -> Option<CachedFrame> {
        let cache = self.cache.lock().ok()?;
        cache.get(key).cloned()
    }

    pub fn insert(&self, key: String, frame: CachedFrame) {
        if let (Ok(mut cache), Ok(mut order)) = (self.cache.lock(), self.order.lock()) {
            if cache.contains_key(&key) {
                cache.insert(key.clone(), frame);
                return;
            }

            while order.len() >= self.max_frames {
                if let Some(old_key) = order.pop_front() {
                    cache.remove(&old_key);
                }
            }

            order.push_back(key.clone());
            cache.insert(key, frame);
        }
    }

    pub fn clear(&self) {
        if let (Ok(mut cache), Ok(mut order)) = (self.cache.lock(), self.order.lock()) {
            cache.clear();
            order.clear();
        }
    }

    pub fn len(&self) -> usize {
        self.cache.lock().map(|c| c.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_cache_eviction() {
        let cache = FrameCache::new(3);
        for i in 0..5 {
            let dummy = CachedFrame {
                width: 10,
                height: 10,
                rgba_data: vec![0; 400],
                base64: format!("data_{}", i),
            };
            cache.insert(format!("frame_{}", i), dummy);
        }

        assert_eq!(cache.len(), 3);
        assert!(cache.get("frame_0").is_none());
        assert!(cache.get("frame_1").is_none());
        assert!(cache.get("frame_2").is_some());
        assert!(cache.get("frame_3").is_some());
        assert!(cache.get("frame_4").is_some());
    }
}
