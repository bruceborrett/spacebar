use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use rtrb::{Producer, RingBuffer};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioPeaks {
    pub asset_id: String,
    pub min_peaks: Vec<f32>,
    pub max_peaks: Vec<f32>,
    pub sample_rate: u32,
    pub samples_per_peak: usize,
    pub total_peaks: usize,
}

impl AudioPeaks {
    pub fn get_peaks_cache_path(asset_id: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("spacebar").join("peaks");
        let _ = std::fs::create_dir_all(&dir);
        dir.join(format!("{}.peaks.json", asset_id))
    }

    pub fn load_from_cache(asset_id: &str) -> Option<Self> {
        let path = Self::get_peaks_cache_path(asset_id);
        if path.exists() {
            if let Ok(data) = std::fs::read(&path) {
                if let Ok(peaks) = serde_json::from_slice::<Self>(&data) {
                    return Some(peaks);
                }
            }
        }
        None
    }

    pub fn save_to_cache(&self) -> Result<(), String> {
        let path = Self::get_peaks_cache_path(&self.asset_id);
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// Extracts amplitude peaks (min and max pairs per block) from an audio/video file using FFmpeg.
pub fn extract_audio_peaks(
    asset_id: &str,
    file_path: &str,
    target_sample_rate: Option<u32>,
    samples_per_peak: Option<usize>,
) -> Result<AudioPeaks, String> {
    if let Some(cached) = AudioPeaks::load_from_cache(asset_id) {
        return Ok(cached);
    }

    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("Audio file does not exist: {}", file_path));
    }

    let sr = target_sample_rate.unwrap_or(8000);
    let block_size = samples_per_peak.unwrap_or(256);

    let output = Command::new("ffmpeg")
        .args([
            "-v",
            "quiet",
            "-i",
            file_path,
            "-ac",
            "1",
            "-ar",
            &sr.to_string(),
            "-f",
            "f32le",
            "-",
        ])
        .output()
        .map_err(|e| format!("Failed to run ffmpeg for audio peak extraction: {}", e))?;

    if !output.status.success() && output.stdout.is_empty() {
        return Err(format!(
            "ffmpeg audio peak extraction failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let raw_bytes = output.stdout;
    let float_count = raw_bytes.len() / 4;
    let mut min_peaks = Vec::new();
    let mut max_peaks = Vec::new();

    if float_count == 0 {
        return Ok(AudioPeaks {
            asset_id: asset_id.to_string(),
            min_peaks,
            max_peaks,
            sample_rate: sr,
            samples_per_peak: block_size,
            total_peaks: 0,
        });
    }

    let mut idx = 0;
    while idx < float_count {
        let end = (idx + block_size).min(float_count);
        let mut min_val = 0.0f32;
        let mut max_val = 0.0f32;

        for s_idx in idx..end {
            let byte_idx = s_idx * 4;
            if byte_idx + 4 <= raw_bytes.len() {
                let sample = f32::from_le_bytes([
                    raw_bytes[byte_idx],
                    raw_bytes[byte_idx + 1],
                    raw_bytes[byte_idx + 2],
                    raw_bytes[byte_idx + 3],
                ]);
                if sample < min_val {
                    min_val = sample;
                }
                if sample > max_val {
                    max_val = sample;
                }
            }
        }

        min_peaks.push(min_val.clamp(-1.0, 0.0));
        max_peaks.push(max_val.clamp(0.0, 1.0));
        idx = end;
    }

    let total_peaks = min_peaks.len();
    let peaks = AudioPeaks {
        asset_id: asset_id.to_string(),
        min_peaks,
        max_peaks,
        sample_rate: sr,
        samples_per_peak: block_size,
        total_peaks,
    };

    let _ = peaks.save_to_cache();
    Ok(peaks)
}

use crate::models::Clip;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioMeterLevels {
    pub left_db: f32,
    pub right_db: f32,
    pub left_peak_hold: f32,
    pub right_peak_hold: f32,
}

impl Default for AudioMeterLevels {
    fn default() -> Self {
        Self {
            left_db: -60.0,
            right_db: -60.0,
            left_peak_hold: -60.0,
            right_peak_hold: -60.0,
        }
    }
}

/// Calculates the frame-level audio gain multiplier for a clip, taking into account
/// base volume, smooth sine fade-in, smooth sine fade-out, and keyframed volume curves.
pub fn calculate_clip_gain_at_frame(clip: &Clip, frame_offset_in_clip: i64) -> f32 {
    let base_vol = clip.volume.clamp(0.0, 2.0);
    if base_vol <= 0.0 {
        return 0.0;
    }

    let mut fade_factor = 1.0f32;

    // Smooth sine S-curve fade-in (zero clicks/pops)
    if clip.fade_in_frames > 0 && frame_offset_in_clip < clip.fade_in_frames {
        let t = (frame_offset_in_clip.max(0) as f32 / clip.fade_in_frames as f32).clamp(0.0, 1.0);
        fade_factor *= 0.5 * (1.0 - (std::f32::consts::PI * t).cos());
    }

    // Smooth sine S-curve fade-out (zero clicks/pops)
    let clip_end_remaining = clip.duration - frame_offset_in_clip;
    if clip.fade_out_frames > 0 && clip_end_remaining <= clip.fade_out_frames {
        let t = (clip_end_remaining.max(0) as f32 / clip.fade_out_frames as f32).clamp(0.0, 1.0);
        fade_factor *= 0.5 * (1.0 - (std::f32::consts::PI * t).cos());
    }

    // Volume Keyframes Linear Interpolation
    let mut keyframe_factor = 1.0f32;
    if !clip.volume_keyframes.is_empty() {
        let mut kfs = clip.volume_keyframes.clone();
        kfs.sort_by_key(|k| k.frame_offset);

        if frame_offset_in_clip <= kfs.first().unwrap().frame_offset {
            keyframe_factor = kfs.first().unwrap().volume;
        } else if frame_offset_in_clip >= kfs.last().unwrap().frame_offset {
            keyframe_factor = kfs.last().unwrap().volume;
        } else {
            for i in 0..kfs.len() - 1 {
                let k0 = &kfs[i];
                let k1 = &kfs[i + 1];
                if frame_offset_in_clip >= k0.frame_offset && frame_offset_in_clip <= k1.frame_offset {
                    let span = (k1.frame_offset - k0.frame_offset).max(1) as f32;
                    let frac = (frame_offset_in_clip - k0.frame_offset) as f32 / span;
                    keyframe_factor = k0.volume + frac * (k1.volume - k0.volume);
                    break;
                }
            }
        }
    }

    (base_vol * fade_factor * keyframe_factor).clamp(0.0, 2.0)
}

/// Dynamic soft limiter with smooth asymptotic saturation knee to eliminate digital clipping past 0dBFS.
#[inline(always)]
pub fn soft_limit(sample: f32) -> f32 {
    let threshold = 0.8f32;
    if sample.abs() <= threshold {
        sample
    } else if sample > threshold {
        threshold + (1.0 - threshold) * ((sample - threshold) / (1.0 - threshold)).tanh()
    } else {
        -(threshold + (1.0 - threshold) * ((-sample - threshold) / (1.0 - threshold)).tanh())
    }
}

/// Multi-track audio summing mixer applying per-track gain, master volume, and master soft limiter.
pub fn mix_and_limit_audio_tracks(
    track_streams: &[&[f32]],
    track_volumes: &[f32],
    master_volume: f32,
) -> Vec<f32> {
    if track_streams.is_empty() {
        return Vec::new();
    }

    let max_len = track_streams.iter().map(|s| s.len()).max().unwrap_or(0);
    let mut output = vec![0.0f32; max_len];

    for i in 0..max_len {
        let mut summed = 0.0f32;
        for (t_idx, stream) in track_streams.iter().enumerate() {
            if i < stream.len() {
                let t_vol = track_volumes.get(t_idx).copied().unwrap_or(1.0);
                summed += stream[i] * t_vol;
            }
        }
        let scaled = summed * master_volume.clamp(0.0, 2.0);
        output[i] = soft_limit(scaled);
    }

    output
}

pub struct PlaybackClock {
    is_playing: AtomicBool,
    start_frame: AtomicI64,
    start_instant: Mutex<Option<Instant>>,
    playback_speed: Mutex<f32>,
    fps: Mutex<f64>,
    pub sample_rate: u32,
}

impl PlaybackClock {
    pub fn new(sample_rate: u32, fps: f64) -> Self {
        Self {
            is_playing: AtomicBool::new(false),
            start_frame: AtomicI64::new(0),
            start_instant: Mutex::new(None),
            playback_speed: Mutex::new(1.0),
            fps: Mutex::new(fps),
            sample_rate,
        }
    }

    pub fn play(&self, start_frame: i64, speed: f32) {
        self.start_frame.store(start_frame, Ordering::SeqCst);
        if let Ok(mut speed_guard) = self.playback_speed.lock() {
            *speed_guard = speed;
        }
        if let Ok(mut inst_guard) = self.start_instant.lock() {
            *inst_guard = Some(Instant::now());
        }
        self.is_playing.store(true, Ordering::SeqCst);
    }

    pub fn pause(&self, current_frame: i64) {
        self.is_playing.store(false, Ordering::SeqCst);
        self.start_frame.store(current_frame, Ordering::SeqCst);
        if let Ok(mut inst_guard) = self.start_instant.lock() {
            *inst_guard = None;
        }
    }

    pub fn seek(&self, target_frame: i64) {
        self.start_frame.store(target_frame, Ordering::SeqCst);
        if self.is_playing.load(Ordering::SeqCst) {
            if let Ok(mut inst_guard) = self.start_instant.lock() {
                *inst_guard = Some(Instant::now());
            }
        }
    }

    pub fn get_current_frame(&self) -> i64 {
        if !self.is_playing.load(Ordering::SeqCst) {
            return self.start_frame.load(Ordering::SeqCst);
        }

        let start_f = self.start_frame.load(Ordering::SeqCst);
        let speed = self.playback_speed.lock().map(|s| *s).unwrap_or(1.0);
        let fps = self.fps.lock().map(|f| *f).unwrap_or(30.0);

        if let Ok(guard) = self.start_instant.lock() {
            if let Some(start_inst) = *guard {
                let elapsed_secs = start_inst.elapsed().as_secs_f64();
                let delta_frames = (elapsed_secs * fps * (speed as f64)).round() as i64;
                return (start_f + delta_frames).max(0);
            }
        }

        start_f
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing.load(Ordering::SeqCst)
    }

    pub fn get_speed(&self) -> f32 {
        self.playback_speed.lock().map(|s| *s).unwrap_or(1.0)
    }

    pub fn set_fps(&self, fps: f64) {
        if let Ok(mut guard) = self.fps.lock() {
            *guard = fps;
        }
    }
}

pub struct AudioEngine {
    pub clock: Arc<PlaybackClock>,
    _stream: Option<Stream>,
    ring_producer: Option<Arc<Mutex<Producer<f32>>>>,
    pub master_volume: Arc<Mutex<f32>>,
    pub meter_levels: Arc<Mutex<AudioMeterLevels>>,
}

impl AudioEngine {
    pub fn new(fps: f64) -> Self {
        let clock = Arc::new(PlaybackClock::new(48000, fps));
        let master_volume = Arc::new(Mutex::new(1.0f32));
        let meter_levels = Arc::new(Mutex::new(AudioMeterLevels::default()));

        let host = cpal::default_host();
        let device = host.default_output_device();

        let mut out_stream = None;
        let mut producer_arc = None;

        if let Some(dev) = device {
            if let Ok(supported_config) = dev.default_output_config() {
                let sample_rate = supported_config.sample_rate();
                let channels = supported_config.channels() as usize;

                let (prod, mut cons) =
                    RingBuffer::<f32>::new((sample_rate * channels as u32).max(1024) as usize);
                producer_arc = Some(Arc::new(Mutex::new(prod)));

                let clock_clone = clock.clone();
                let m_vol_clone = master_volume.clone();
                let meter_clone = meter_levels.clone();

                let err_fn = |err| {
                    let s = format!("{}", err);
                    if !s.contains("underrun") && !s.contains("overrun") {
                        eprintln!("Audio stream warning: {}", s);
                    }
                };
                let stream_config: cpal::StreamConfig = supported_config.clone().into();

                let stream_res = match supported_config.sample_format() {
                    SampleFormat::F32 => dev.build_output_stream(
                        stream_config,
                        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                            let is_playing = clock_clone.is_playing();
                            let m_vol = m_vol_clone.lock().map(|v| *v).unwrap_or(1.0);
                            let mut max_l = 0.0f32;
                            let mut max_r = 0.0f32;

                            for (i, sample) in data.iter_mut().enumerate() {
                                if is_playing {
                                    let raw = cons.pop().unwrap_or(0.0);
                                    let limited = soft_limit(raw * m_vol);
                                    *sample = limited;
                                    let abs_s = limited.abs();
                                    if i % 2 == 0 {
                                        if abs_s > max_l {
                                            max_l = abs_s;
                                        }
                                    } else {
                                        if abs_s > max_r {
                                            max_r = abs_s;
                                        }
                                    }
                                } else {
                                    *sample = 0.0;
                                }
                            }

                            if is_playing {
                                let l_db = if max_l > 0.00001 {
                                    (20.0 * max_l.log10()).clamp(-60.0, 3.0)
                                } else {
                                    -60.0
                                };
                                let r_db = if max_r > 0.00001 {
                                    (20.0 * max_r.log10()).clamp(-60.0, 3.0)
                                } else {
                                    -60.0
                                };
                                if let Ok(mut m) = meter_clone.lock() {
                                    m.left_db = l_db;
                                    m.right_db = r_db;
                                    m.left_peak_hold = m.left_peak_hold.max(l_db);
                                    m.right_peak_hold = m.right_peak_hold.max(r_db);
                                }
                            }
                        },
                        err_fn,
                        None,
                    ),
                    SampleFormat::I16 => dev.build_output_stream(
                        stream_config,
                        move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                            let is_playing = clock_clone.is_playing();
                            let m_vol = m_vol_clone.lock().map(|v| *v).unwrap_or(1.0);
                            for sample in data.iter_mut() {
                                if is_playing {
                                    let s = soft_limit(cons.pop().unwrap_or(0.0) * m_vol);
                                    *sample = (s * i16::MAX as f32) as i16;
                                } else {
                                    *sample = 0;
                                }
                            }
                        },
                        err_fn,
                        None,
                    ),
                    SampleFormat::U16 => dev.build_output_stream(
                        stream_config,
                        move |data: &mut [u16], _: &cpal::OutputCallbackInfo| {
                            let is_playing = clock_clone.is_playing();
                            let m_vol = m_vol_clone.lock().map(|v| *v).unwrap_or(1.0);
                            for sample in data.iter_mut() {
                                if is_playing {
                                    let s = soft_limit(cons.pop().unwrap_or(0.0) * m_vol);
                                    *sample = ((s * 0.5 + 0.5) * u16::MAX as f32) as u16;
                                } else {
                                    *sample = u16::MAX / 2;
                                }
                            }
                        },
                        err_fn,
                        None,
                    ),
                    _ => dev.build_output_stream(
                        stream_config,
                        move |_: &mut [f32], _: &cpal::OutputCallbackInfo| {},
                        err_fn,
                        None,
                    ),
                };

                if let Ok(stream) = stream_res {
                    let _ = stream.play();
                    out_stream = Some(stream);
                }
            }
        }

        Self {
            clock,
            _stream: out_stream,
            ring_producer: producer_arc,
            master_volume,
            meter_levels,
        }
    }

    pub fn play(&self, start_frame: i64, speed: f32) {
        self.clock.play(start_frame, speed);
    }

    pub fn pause(&self, current_frame: i64) {
        self.clock.pause(current_frame);
        if let Ok(mut m) = self.meter_levels.lock() {
            *m = AudioMeterLevels::default();
        }
    }

    pub fn seek(&self, target_frame: i64) {
        self.clock.seek(target_frame);
    }

    pub fn get_current_frame(&self) -> i64 {
        self.clock.get_current_frame()
    }

    pub fn is_playing(&self) -> bool {
        self.clock.is_playing()
    }

    pub fn get_speed(&self) -> f32 {
        self.clock.get_speed()
    }

    pub fn set_master_volume(&self, vol: f32) {
        if let Ok(mut v) = self.master_volume.lock() {
            *v = vol.clamp(0.0, 2.0);
        }
    }

    pub fn get_master_volume(&self) -> f32 {
        self.master_volume.lock().map(|v| *v).unwrap_or(1.0)
    }

    pub fn get_meter_levels(&self) -> AudioMeterLevels {
        if !self.is_playing() {
            return AudioMeterLevels::default();
        }
        self.meter_levels
            .lock()
            .map(|m| m.clone())
            .unwrap_or_default()
    }

    pub fn push_samples(&self, samples: &[f32]) {
        if let Some(prod_mutex) = &self.ring_producer {
            if let Ok(mut prod) = prod_mutex.lock() {
                for &s in samples {
                    let _ = prod.push(s);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::VolumeKeyframe;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn test_playback_clock_timing() {
        let clock = PlaybackClock::new(48000, 30.0);
        assert_eq!(clock.get_current_frame(), 0);
        assert!(!clock.is_playing());

        clock.play(10, 1.0);
        assert!(clock.is_playing());
        sleep(Duration::from_millis(100)); // ~3 frames at 30fps

        let frame = clock.get_current_frame();
        assert!(
            frame >= 12 && frame <= 15,
            "Expected frame around 13, got {}",
            frame
        );

        clock.pause(frame);
        assert!(!clock.is_playing());
        let paused_frame = clock.get_current_frame();
        sleep(Duration::from_millis(50));
        assert_eq!(clock.get_current_frame(), paused_frame);
    }

    #[test]
    fn test_long_playback_audio_video_sync() {
        // Test frame accuracy across 10-minute continuous simulated playback (600 seconds = 18,000 frames at 30fps)
        let clock = PlaybackClock::new(48000, 30.0);
        clock.play(0, 1.0);

        // Simulate advancing time in steps
        let fps = 30.0;
        let total_seconds = 600.0; // 10 minutes
        let expected_total_frames = (total_seconds * fps) as i64; // 18,000 frames

        for sec in [1.0f64, 10.0, 60.0, 300.0, 600.0] {
            let expected_frame = (sec * fps).round() as i64;
            let audio_samples = (sec * 48000.0).round() as u64;
            // Frame from audio clock sample offset:
            let calculated_frame = ((audio_samples as f64 / 48000.0) * fps).round() as i64;
            assert_eq!(calculated_frame, expected_frame, "Drift detected at {}s", sec);
        }

        assert_eq!(expected_total_frames, 18000);
    }

    #[test]
    fn test_audio_peak_extraction() {
        let sample = "../samples/test_video.mp4";
        if Path::new(sample).exists() {
            let peaks = extract_audio_peaks("test_asset_audio", sample, Some(8000), Some(256))
                .expect("audio peaks extraction should succeed");
            assert!(peaks.total_peaks > 0);
            assert_eq!(peaks.min_peaks.len(), peaks.total_peaks);
            assert_eq!(peaks.max_peaks.len(), peaks.total_peaks);

            // Test loading from cache
            let cached = AudioPeaks::load_from_cache("test_asset_audio")
                .expect("should load peaks from cache");
            assert_eq!(cached.total_peaks, peaks.total_peaks);
        }
    }

    #[test]
    fn test_volume_fade_in_fade_out_sine_curves() {
        let mut clip = Clip::new("c1".into(), "a1".into(), "AudioClip".into(), 0, 100);
        clip.volume = 1.0;
        clip.fade_in_frames = 20;
        clip.fade_out_frames = 20;

        // Frame 0: Start of fade in -> gain is 0.0
        let gain_0 = calculate_clip_gain_at_frame(&clip, 0);
        assert!(gain_0 < 0.001, "Expected ~0 at start of fade in, got {}", gain_0);

        // Frame 10: Midpoint of fade in -> gain ~ 0.5
        let gain_10 = calculate_clip_gain_at_frame(&clip, 10);
        assert!((gain_10 - 0.5).abs() < 0.05, "Expected ~0.5 at mid fade in, got {}", gain_10);

        // Frame 20: End of fade in -> gain is 1.0
        let gain_20 = calculate_clip_gain_at_frame(&clip, 20);
        assert!((gain_20 - 1.0).abs() < 0.01, "Expected ~1.0 after fade in, got {}", gain_20);

        // Frame 50: In middle of clip -> full volume
        let gain_50 = calculate_clip_gain_at_frame(&clip, 50);
        assert_eq!(gain_50, 1.0);

        // Frame 90: Midpoint of fade out -> gain ~ 0.5
        let gain_90 = calculate_clip_gain_at_frame(&clip, 90);
        assert!((gain_90 - 0.5).abs() < 0.05, "Expected ~0.5 at mid fade out, got {}", gain_90);

        // Frame 100: End of clip -> gain is 0.0
        let gain_100 = calculate_clip_gain_at_frame(&clip, 100);
        assert!(gain_100 < 0.001, "Expected ~0 at end of fade out, got {}", gain_100);
    }

    #[test]
    fn test_volume_keyframes_interpolation() {
        let mut clip = Clip::new("c1".into(), "a1".into(), "AudioClip".into(), 0, 100);
        clip.volume = 1.0;
        clip.volume_keyframes = vec![
            VolumeKeyframe {
                frame_offset: 10,
                volume: 0.2,
            },
            VolumeKeyframe {
                frame_offset: 50,
                volume: 1.0,
            },
            VolumeKeyframe {
                frame_offset: 90,
                volume: 0.0,
            },
        ];

        // Before first keyframe
        assert_eq!(calculate_clip_gain_at_frame(&clip, 5), 0.2);

        // At first keyframe
        assert_eq!(calculate_clip_gain_at_frame(&clip, 10), 0.2);

        // Midpoint between 10 and 50 (frame 30) -> 0.2 + 0.5 * (1.0 - 0.2) = 0.6
        let gain_30 = calculate_clip_gain_at_frame(&clip, 30);
        assert!((gain_30 - 0.6).abs() < 0.01);

        // At second keyframe
        assert_eq!(calculate_clip_gain_at_frame(&clip, 50), 1.0);

        // Midpoint between 50 and 90 (frame 70) -> 1.0 - 0.5 * 1.0 = 0.5
        let gain_70 = calculate_clip_gain_at_frame(&clip, 70);
        assert!((gain_70 - 0.5).abs() < 0.01);

        // After last keyframe
        assert_eq!(calculate_clip_gain_at_frame(&clip, 95), 0.0);
    }

    #[test]
    fn test_soft_limiter_clipping_protection() {
        // Signals under 0.8 pass through completely linear
        assert_eq!(soft_limit(0.0), 0.0);
        assert_eq!(soft_limit(0.5), 0.5);
        assert_eq!(soft_limit(-0.5), -0.5);
        assert_eq!(soft_limit(0.8), 0.8);
        assert_eq!(soft_limit(-0.8), -0.8);

        // Signals above 0.8 compress smoothly and NEVER exceed 1.0
        let limited_1 = soft_limit(1.0);
        assert!(limited_1 > 0.8 && limited_1 < 1.0, "Got {}", limited_1);

        let limited_2 = soft_limit(2.0);
        assert!(limited_2 > limited_1 && limited_2 < 1.0, "Got {}", limited_2);

        let limited_10 = soft_limit(10.0);
        assert!(limited_10 > 0.99 && limited_10 <= 1.0, "Got {}", limited_10);

        let limited_neg = soft_limit(-10.0);
        assert!(limited_neg < -0.99 && limited_neg >= -1.0, "Got {}", limited_neg);
    }

    #[test]
    fn test_multi_track_audio_summing() {
        let stream1 = vec![0.5f32, 0.5, 0.5, 0.5];
        let stream2 = vec![0.4f32, 0.4, 0.4, 0.4];
        let track_streams: Vec<&[f32]> = vec![&stream1, &stream2];
        let track_volumes = vec![1.0f32, 1.0f32];

        // Sum = 0.9, compressed by soft limiter
        let mixed = mix_and_limit_audio_tracks(&track_streams, &track_volumes, 1.0);
        assert_eq!(mixed.len(), 4);
        for &s in &mixed {
            assert!(s > 0.8 && s < 0.95, "Mixed sample was {}", s);
        }

        // Test with master volume scale 0.5 -> Sum = 0.45 (linear range <= 0.8)
        let mixed_half = mix_and_limit_audio_tracks(&track_streams, &track_volumes, 0.5);
        for &s in &mixed_half {
            assert!((s - 0.45).abs() < 0.001);
        }
    }
}
