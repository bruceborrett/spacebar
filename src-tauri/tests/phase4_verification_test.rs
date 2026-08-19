use spacebar_lib::engine::audio::{
    calculate_clip_gain_at_frame, mix_and_limit_audio_tracks,
};
use spacebar_lib::engine::compositor::{CanvasBuffer, Compositor};
use spacebar_lib::models::{
    Clip, ClipTransform, Transition, TransitionType, VolumeKeyframe,
};

#[test]
fn test_phase4_multi_track_picture_in_picture_compositing() {
    let width = 640;
    let height = 360;

    let mut canvas = CanvasBuffer::new(width, height);
    // Base canvas dark background
    canvas.clear(6, 7, 10, 255);

    // 1. Layer Track V1 (Background: Fullscreen solid blue)
    let mut v1_source = CanvasBuffer::new(640, 360);
    for y in 0..360 {
        for x in 0..640 {
            v1_source.set_pixel(x, y, 20, 50, 200, 255);
        }
    }
    let v1_transform = ClipTransform {
        x: 0.0,
        y: 0.0,
        scale_x: 1.0,
        scale_y: 1.0,
        rotation: 0.0,
        opacity: 1.0,
    };
    let v1_clip = Clip::new("v1-clip".into(), "asset-v1".into(), "V1".into(), 0, 300);
    Compositor::render_clip_layer(
        &mut canvas,
        &v1_source.rgba,
        640,
        360,
        &v1_transform,
        &v1_clip,
        0,
    );

    // Verify background is blue
    let p_bg = canvas.get_pixel(50, 50);
    assert_eq!(p_bg, (20, 50, 200, 255));

    // 2. Layer Track V2 (Foreground Picture-in-Picture: Solid green, 50% scale, positioned at x=100, y=50)
    let mut v2_source = CanvasBuffer::new(640, 360);
    for y in 0..360 {
        for x in 0..640 {
            v2_source.set_pixel(x, y, 30, 220, 40, 255);
        }
    }
    let v2_transform = ClipTransform {
        x: 100.0,
        y: 50.0,
        scale_x: 0.5,
        scale_y: 0.5,
        rotation: 0.0,
        opacity: 1.0,
    };
    let v2_clip = Clip::new("v2-clip".into(), "asset-v2".into(), "V2".into(), 0, 300);
    Compositor::render_clip_layer(
        &mut canvas,
        &v2_source.rgba,
        640,
        360,
        &v2_transform,
        &v2_clip,
        0,
    );

    // Point outside PIP box should remain background blue
    let p_outside = canvas.get_pixel(50, 50);
    assert_eq!(p_outside, (20, 50, 200, 255), "Outside PIP should be background blue");

    // Point at center of PIP box (width/2 + 100 = 420, height/2 + 50 = 230) should be foreground green
    let p_inside = canvas.get_pixel(420, 230);
    assert_eq!(p_inside, (30, 220, 40, 255), "Inside PIP should be foreground green");
}

#[test]
fn test_phase4_transitions_smooth_alpha_blending() {
    let width = 200;
    let height = 200;

    let transitions = [
        TransitionType::CrossDissolve,
        TransitionType::DipToBlack,
        TransitionType::DipToWhite,
        TransitionType::WipeLeft,
        TransitionType::WipeRight,
        TransitionType::SlideLeft,
        TransitionType::SlideRight,
    ];

    for t_type in transitions {
        let mut canvas = CanvasBuffer::new(width, height);
        canvas.clear(0, 0, 0, 255);

        let mut clip_buf = CanvasBuffer::new(width, height);
        for y in 0..height {
            for x in 0..width {
                clip_buf.set_pixel(x, y, 200, 200, 200, 255);
            }
        }

        let transform = ClipTransform::default();
        let mut clip = Clip::new("trans-clip".into(), "asset-t".into(), "Trans".into(), 0, 100);
        clip.transition_in = Some(Transition {
            transition_type: t_type.clone(),
            duration_frames: 30,
        });

        // Render at midpoint frame 15 (t = 0.5)
        Compositor::render_clip_layer(
            &mut canvas,
            &clip_buf.rgba,
            width,
            height,
            &transform,
            &clip,
            15,
        );

        // Verify pixel buffer contains valid RGBA bytes without underflow or NaN
        for y in (0..height).step_by(20) {
            for x in (0..width).step_by(20) {
                let p = canvas.get_pixel(x, y);
                assert_eq!(p.3, 255, "Alpha must stay fully opaque");
            }
        }
    }
}

#[test]
fn test_phase4_master_audio_summing_and_soft_limiter() {
    // 3 active audio tracks, each pushing 0.8 peak amplitude (total unconstrained sum = 2.4)
    let samples_count = 480;
    let t1 = vec![0.8f32; samples_count];
    let t2 = vec![0.8f32; samples_count];
    let t3 = vec![0.8f32; samples_count];

    let track_streams: Vec<&[f32]> = vec![&t1, &t2, &t3];
    let track_volumes = vec![1.0f32, 1.0f32, 1.0f32];

    let output = mix_and_limit_audio_tracks(&track_streams, &track_volumes, 1.0);
    assert_eq!(output.len(), samples_count);

    for (i, &s) in output.iter().enumerate() {
        // Output must never exceed 1.0 (0 dBFS digital ceiling)
        assert!(
            s > 0.8 && s <= 1.0,
            "Sample at {} was {}, expected soft compression <= 1.0",
            i,
            s
        );
    }
}

#[test]
fn test_phase4_audio_volume_curves_and_keyframes() {
    let mut clip = Clip::new("audio-test".into(), "asset-1".into(), "Clip1".into(), 0, 120);
    clip.volume = 1.0;
    clip.fade_in_frames = 30;
    clip.fade_out_frames = 30;
    clip.volume_keyframes = vec![
        VolumeKeyframe {
            frame_offset: 40,
            volume: 1.0,
        },
        VolumeKeyframe {
            frame_offset: 80,
            volume: 0.2,
        },
    ];

    // Frame 0: Start of fade in -> gain ~ 0.0
    let gain_0 = calculate_clip_gain_at_frame(&clip, 0);
    assert!(gain_0 < 0.001);

    // Frame 15: Mid of fade in -> gain ~ 0.5
    let gain_15 = calculate_clip_gain_at_frame(&clip, 15);
    assert!((gain_15 - 0.5).abs() < 0.05);

    // Frame 30: End of fade in -> gain is 1.0
    let gain_30 = calculate_clip_gain_at_frame(&clip, 30);
    assert!((gain_30 - 1.0).abs() < 0.01);

    // Frame 60: Mid keyframe (halfway between 1.0 and 0.2) -> gain is 0.6
    let gain_60 = calculate_clip_gain_at_frame(&clip, 60);
    assert!((gain_60 - 0.6).abs() < 0.02);

    // Frame 80: At keyframe 2 -> gain is 0.2
    let gain_80 = calculate_clip_gain_at_frame(&clip, 80);
    assert!((gain_80 - 0.2).abs() < 0.01);

    // Frame 120: End of fade out -> gain ~ 0.0
    let gain_120 = calculate_clip_gain_at_frame(&clip, 120);
    assert!(gain_120 < 0.001);
}
