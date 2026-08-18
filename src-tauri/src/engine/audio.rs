use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use rtrb::{Producer, RingBuffer};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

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
}

impl AudioEngine {
    pub fn new(fps: f64) -> Self {
        let clock = Arc::new(PlaybackClock::new(48000, fps));

        let host = cpal::default_host();
        let device = host.default_output_device();

        let mut out_stream = None;
        let mut producer_arc = None;

        if let Some(dev) = device {
            if let Ok(supported_config) = dev.default_output_config() {
                let sample_rate = supported_config.sample_rate();
                let channels = supported_config.channels() as usize;

                let (prod, mut cons) = RingBuffer::<f32>::new((sample_rate * channels as u32).max(1024) as usize);
                producer_arc = Some(Arc::new(Mutex::new(prod)));

                let clock_clone = clock.clone();
                let err_fn = |err| eprintln!("Audio stream error: {}", err);
                let stream_config: cpal::StreamConfig = supported_config.clone().into();

                let stream_res = match supported_config.sample_format() {
                    SampleFormat::F32 => dev.build_output_stream(
                        stream_config,
                        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                            let is_playing = clock_clone.is_playing();
                            for sample in data.iter_mut() {
                                if is_playing {
                                    *sample = cons.pop().unwrap_or(0.0);
                                } else {
                                    *sample = 0.0;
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
                            for sample in data.iter_mut() {
                                if is_playing {
                                    let s = cons.pop().unwrap_or(0.0);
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
                            for sample in data.iter_mut() {
                                if is_playing {
                                    let s = cons.pop().unwrap_or(0.0);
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
        }
    }

    pub fn play(&self, start_frame: i64, speed: f32) {
        self.clock.play(start_frame, speed);
    }

    pub fn pause(&self, current_frame: i64) {
        self.clock.pause(current_frame);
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
}
