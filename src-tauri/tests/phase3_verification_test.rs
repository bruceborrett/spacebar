use spacebar_lib::models::{Clip, ClipTransform, Project, Track, TrackType};
use uuid::Uuid;

#[test]
fn test_phase3_multi_track_20_clip_assembly() {
    let mut project = Project::default();
    project.tracks.clear();

    // Create 2 video tracks and 2 audio tracks
    let v1 = Track {
        id: "v1".to_string(),
        name: "Video 1".to_string(),
        track_type: TrackType::Video,
        index: 0,
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: Vec::new(),
    };
    let v2 = Track {
        id: "v2".to_string(),
        name: "Video 2".to_string(),
        track_type: TrackType::Video,
        index: 1,
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: Vec::new(),
    };
    let a1 = Track {
        id: "a1".to_string(),
        name: "Audio 1".to_string(),
        track_type: TrackType::Audio,
        index: 2,
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: Vec::new(),
    };
    let a2 = Track {
        id: "a2".to_string(),
        name: "Audio 2".to_string(),
        track_type: TrackType::Audio,
        index: 3,
        muted: false,
        solo: false,
        locked: false,
        volume: 1.0,
        clips: Vec::new(),
    };

    project.tracks = vec![v1, v2, a1, a2];

    // Assemble 20 clips total (5 clips per track)
    let mut total_clips_count = 0;
    for (t_idx, track) in project.tracks.iter_mut().enumerate() {
        let mut current_timeline_pos = 0;
        for c_idx in 0..5 {
            let duration = 60 + (c_idx * 15) as i64; // 60, 75, 90, 105, 120 frames
            let clip = Clip {
                id: format!("clip_{}_{}", t_idx, c_idx),
                asset_id: format!("asset_{}", (t_idx * 5 + c_idx) % 3),
                name: format!("Track_{}_Clip_{}.mp4", t_idx + 1, c_idx + 1),
                start_in_timeline: current_timeline_pos,
                duration,
                source_in: 0,
                source_out: duration,
                speed: 1.0,
                volume: 1.0,
                fade_in_frames: 0,
                fade_out_frames: 0,
                volume_keyframes: Vec::new(),
                transform: ClipTransform::default(),
                transition_in: None,
                transition_out: None,
            };
            current_timeline_pos += duration + 10; // 10-frame transition gap
            track.clips.push(clip);
            total_clips_count += 1;
        }
    }

    assert_eq!(total_clips_count, 20, "Should have assembled exactly 20 clips");
    assert_eq!(project.tracks.len(), 4, "Should have 4 tracks");

    for track in &project.tracks {
        assert_eq!(track.clips.len(), 5);
        for i in 1..track.clips.len() {
            let prev = &track.clips[i - 1];
            let curr = &track.clips[i];
            assert!(
                curr.start_in_timeline >= prev.start_in_timeline + prev.duration,
                "Clips must not overlap without intent"
            );
        }
    }
}

#[test]
fn test_phase3_razor_split_and_trim_preservation() {
    let original_clip = Clip {
        id: "source_clip_01".to_string(),
        asset_id: "asset_01".to_string(),
        name: "Interview_Clip.mp4".to_string(),
        start_in_timeline: 100,
        duration: 200,
        source_in: 50,
        source_out: 250,
        speed: 1.0,
        volume: 0.9,
        fade_in_frames: 0,
        fade_out_frames: 0,
        volume_keyframes: Vec::new(),
        transform: ClipTransform {
            x: 10.0,
            y: -5.0,
            scale_x: 1.1,
            scale_y: 1.1,
            rotation: 0.0,
            opacity: 0.95,
        },
        transition_in: None,
        transition_out: None,
    };

    // Razor cut at timeline frame 180 (80 frames into the clip)
    let split_frame = 180i64;
    assert!(
        split_frame > original_clip.start_in_timeline
            && split_frame < original_clip.start_in_timeline + original_clip.duration
    );

    let first_duration = split_frame - original_clip.start_in_timeline; // 80 frames
    let second_duration = original_clip.duration - first_duration;      // 120 frames

    let clip1 = Clip {
        id: original_clip.id.clone(),
        asset_id: original_clip.asset_id.clone(),
        name: original_clip.name.clone(),
        start_in_timeline: original_clip.start_in_timeline,
        duration: first_duration,
        source_in: original_clip.source_in,
        source_out: original_clip.source_in + first_duration,
        speed: original_clip.speed,
        volume: original_clip.volume,
        fade_in_frames: original_clip.fade_in_frames,
        fade_out_frames: original_clip.fade_out_frames,
        volume_keyframes: original_clip.volume_keyframes.clone(),
        transform: original_clip.transform.clone(),
        transition_in: original_clip.transition_in.clone(),
        transition_out: original_clip.transition_out.clone(),
    };

    let clip2 = Clip {
        id: Uuid::new_v4().to_string(),
        asset_id: original_clip.asset_id.clone(),
        name: original_clip.name.clone(),
        start_in_timeline: split_frame,
        duration: second_duration,
        source_in: original_clip.source_in + first_duration,
        source_out: original_clip.source_out,
        speed: original_clip.speed,
        volume: original_clip.volume,
        fade_in_frames: original_clip.fade_in_frames,
        fade_out_frames: original_clip.fade_out_frames,
        volume_keyframes: original_clip.volume_keyframes.clone(),
        transform: original_clip.transform.clone(),
        transition_in: original_clip.transition_in.clone(),
        transition_out: original_clip.transition_out.clone(),
    };

    // Verifications:
    assert_eq!(clip1.duration + clip2.duration, original_clip.duration);
    assert_eq!(clip1.start_in_timeline, 100);
    assert_eq!(clip1.duration, 80);
    assert_eq!(clip1.source_in, 50);
    assert_eq!(clip1.source_out, 130);

    assert_eq!(clip2.start_in_timeline, 180);
    assert_eq!(clip2.duration, 120);
    assert_eq!(clip2.source_in, 130);
    assert_eq!(clip2.source_out, 250);

    // Source in/out continuity preserved
    assert_eq!(clip1.source_out, clip2.source_in);
}

#[test]
fn test_phase3_ripple_delete_gap_closure() {
    let mut clips = vec![
        Clip {
            id: "c0".to_string(),
            asset_id: "a0".to_string(),
            name: "Clip 0".to_string(),
            start_in_timeline: 0,
            duration: 100,
            source_in: 0,
            source_out: 100,
            speed: 1.0,
            volume: 1.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            volume_keyframes: Vec::new(),
            transform: ClipTransform::default(),
            transition_in: None,
            transition_out: None,
        },
        Clip {
            id: "c1".to_string(),
            asset_id: "a1".to_string(),
            name: "Clip 1".to_string(),
            start_in_timeline: 100,
            duration: 80,
            source_in: 0,
            source_out: 80,
            speed: 1.0,
            volume: 1.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            volume_keyframes: Vec::new(),
            transform: ClipTransform::default(),
            transition_in: None,
            transition_out: None,
        },
        Clip {
            id: "c2".to_string(),
            asset_id: "a2".to_string(),
            name: "Clip 2".to_string(),
            start_in_timeline: 180,
            duration: 120,
            source_in: 0,
            source_out: 120,
            speed: 1.0,
            volume: 1.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            volume_keyframes: Vec::new(),
            transform: ClipTransform::default(),
            transition_in: None,
            transition_out: None,
        },
        Clip {
            id: "c3".to_string(),
            asset_id: "a3".to_string(),
            name: "Clip 3".to_string(),
            start_in_timeline: 300,
            duration: 50,
            source_in: 0,
            source_out: 50,
            speed: 1.0,
            volume: 1.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            volume_keyframes: Vec::new(),
            transform: ClipTransform::default(),
            transition_in: None,
            transition_out: None,
        },
    ];

    // Ripple delete "c1" (starts at 100, duration 80)
    let delete_id = "c1";
    let index = clips.iter().position(|c| c.id == delete_id).unwrap();
    let deleted_clip = clips.remove(index);
    let gap = deleted_clip.duration; // 80 frames

    // Shift all subsequent clips left by `gap`
    for c in clips.iter_mut() {
        if c.start_in_timeline >= deleted_clip.start_in_timeline + deleted_clip.duration {
            c.start_in_timeline -= gap;
        }
    }

    assert_eq!(clips.len(), 3);
    assert_eq!(clips[0].id, "c0");
    assert_eq!(clips[0].start_in_timeline, 0);
    assert_eq!(clips[0].duration, 100);

    assert_eq!(clips[1].id, "c2");
    assert_eq!(clips[1].start_in_timeline, 100); // Shifted from 180 to 100 (180 - 80)
    assert_eq!(clips[1].duration, 120);

    assert_eq!(clips[2].id, "c3");
    assert_eq!(clips[2].start_in_timeline, 220); // Shifted from 300 to 220 (300 - 80)
    assert_eq!(clips[2].duration, 50);

    // Continuous timeline with no gaps: 0..100, 100..220, 220..270
    assert_eq!(clips[0].start_in_timeline + clips[0].duration, clips[1].start_in_timeline);
    assert_eq!(clips[1].start_in_timeline + clips[1].duration, clips[2].start_in_timeline);
}

#[test]
fn test_phase3_multi_track_rendering_solo_mute_hierarchy() {
    let v1_clip = Clip {
        id: "v1_clip".to_string(),
        asset_id: "asset_1".to_string(),
        name: "Base Video".to_string(),
        start_in_timeline: 0,
        duration: 100,
        source_in: 0,
        source_out: 100,
        speed: 1.0,
        volume: 1.0,
        fade_in_frames: 0,
        fade_out_frames: 0,
        volume_keyframes: Vec::new(),
        transform: ClipTransform::default(),
        transition_in: None,
        transition_out: None,
    };

    let v2_clip = Clip {
        id: "v2_clip".to_string(),
        asset_id: "asset_2".to_string(),
        name: "Overlay Video".to_string(),
        start_in_timeline: 0,
        duration: 100,
        source_in: 0,
        source_out: 100,
        speed: 1.0,
        volume: 1.0,
        fade_in_frames: 0,
        fade_out_frames: 0,
        volume_keyframes: Vec::new(),
        transform: ClipTransform::default(),
        transition_in: None,
        transition_out: None,
    };

    let mut project = Project {
        tracks: vec![
            Track {
                id: "v1".to_string(),
                name: "Video 1".to_string(),
                track_type: TrackType::Video,
                index: 0,
                muted: false,
                solo: false,
                locked: false,
                volume: 1.0,
                clips: vec![v1_clip.clone()],
            },
            Track {
                id: "v2".to_string(),
                name: "Video 2".to_string(),
                track_type: TrackType::Video,
                index: 1,
                muted: false,
                solo: false,
                locked: false,
                volume: 1.0,
                clips: vec![v2_clip.clone()],
            },
        ],
        ..Project::default()
    };

    // Helper to evaluate active topmost video clip
    let get_active_clip = |proj: &Project, frame: i64| -> Option<Clip> {
        let any_solo = proj.tracks.iter().any(|t| t.track_type == TrackType::Video && t.solo);
        for track in proj.tracks.iter().rev() {
            if track.track_type == TrackType::Video {
                if any_solo && !track.solo {
                    continue;
                }
                if track.muted {
                    continue;
                }
                for clip in &track.clips {
                    if frame >= clip.start_in_timeline && frame < clip.start_in_timeline + clip.duration {
                        return Some(clip.clone());
                    }
                }
            }
        }
        None
    };

    // Case 1: Both unmuted, no solo -> V2 (topmost) is selected
    let res = get_active_clip(&project, 50);
    assert_eq!(res.unwrap().id, "v2_clip");

    // Case 2: V2 muted -> V1 is selected
    project.tracks[1].muted = true;
    let res = get_active_clip(&project, 50);
    assert_eq!(res.unwrap().id, "v1_clip");

    // Case 3: V1 soloed, V2 unmuted -> V1 is selected because V1 is soloed
    project.tracks[1].muted = false;
    project.tracks[0].solo = true;
    let res = get_active_clip(&project, 50);
    assert_eq!(res.unwrap().id, "v1_clip");

    // Case 4: Both muted -> None
    project.tracks[0].solo = false;
    project.tracks[0].muted = true;
    project.tracks[1].muted = true;
    let res = get_active_clip(&project, 50);
    assert!(res.is_none());
}
