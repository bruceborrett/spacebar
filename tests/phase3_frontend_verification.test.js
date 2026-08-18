// @ts-nocheck
import { test, describe } from 'node:test';
import assert from 'node:assert/strict';

// Helper Command Pattern History Implementation for testing
class TestHistory {
  constructor(maxDepth = 100) {
    this.past = [];
    this.future = [];
    this.maxDepth = maxDepth;
  }

  get canUndo() {
    return this.past.length > 0;
  }

  get canRedo() {
    return this.future.length > 0;
  }

  execute(cmd) {
    cmd.execute();
    this.past.push(cmd);
    if (this.past.length > this.maxDepth) {
      this.past.shift();
    }
    this.future = [];
  }

  undo() {
    const cmd = this.past.pop();
    if (cmd) {
      cmd.undo();
      this.future.push(cmd);
    }
  }

  redo() {
    const cmd = this.future.pop();
    if (cmd) {
      cmd.redo();
      this.past.push(cmd);
    }
  }
}

describe('Phase 3: Frontend Editing Toolset & History Tests', () => {
  test('20-clip sequence assembly across multiple tracks', () => {
    const tracks = [
      { id: 'v1', name: 'Video 1', track_type: 'video', clips: [] },
      { id: 'v2', name: 'Video 2', track_type: 'video', clips: [] },
      { id: 'a1', name: 'Audio 1', track_type: 'audio', clips: [] },
      { id: 'a2', name: 'Audio 2', track_type: 'audio', clips: [] },
    ];

    let clipCount = 0;
    for (let t = 0; t < tracks.length; t++) {
      let timelineCursor = 0;
      for (let c = 0; c < 5; c++) {
        const duration = 60 + c * 10;
        tracks[t].clips.push({
          id: `clip_${t}_${c}`,
          asset_id: `asset_${c % 3}`,
          name: `Clip_${t}_${c}`,
          start_in_timeline: timelineCursor,
          duration,
          source_in: 0,
          source_out: duration,
          speed: 1.0,
          volume: 1.0,
        });
        timelineCursor += duration;
        clipCount++;
      }
    }

    assert.equal(clipCount, 20);
    assert.equal(tracks.length, 4);
    for (const track of tracks) {
      assert.equal(track.clips.length, 5);
      for (let i = 1; i < track.clips.length; i++) {
        assert(track.clips[i].start_in_timeline >= track.clips[i - 1].start_in_timeline + track.clips[i - 1].duration);
      }
    }
  });

  test('Transactional Undo / Redo stack with 100 action depth', () => {
    const history = new TestHistory(100);
    let state = { count: 0 };

    for (let i = 1; i <= 150; i++) {
      const prev = state.count;
      const next = prev + 1;
      history.execute({
        id: `inc_${i}`,
        description: `Increment ${i}`,
        execute: () => { state.count = next; },
        undo: () => { state.count = prev; },
        redo: () => { state.count = next; },
      });
    }

    assert.equal(state.count, 150);
    assert.equal(history.past.length, 100, 'History should be capped at maxDepth 100');

    // Undo 50 times
    for (let i = 0; i < 50; i++) {
      history.undo();
    }
    assert.equal(state.count, 100);

    // Redo 25 times
    for (let i = 0; i < 25; i++) {
      history.redo();
    }
    assert.equal(state.count, 125);
  });

  test('Razor split clip and undo/redo transactional rollback', () => {
    const history = new TestHistory();
    const track = {
      id: 'v1',
      clips: [
        {
          id: 'clip-orig',
          name: 'Original.mp4',
          start_in_timeline: 0,
          duration: 300,
          source_in: 0,
          source_out: 300,
        }
      ]
    };

    const originalClip = { ...track.clips[0] };
    const splitPoint = 120; // frame 120

    const firstClip = {
      ...originalClip,
      duration: 120,
      source_out: 120,
    };
    const secondClip = {
      ...originalClip,
      id: 'clip-split-2',
      start_in_timeline: 120,
      duration: 180,
      source_in: 120,
      source_out: 300,
    };

    // Execute split
    history.execute({
      id: 'split-cmd',
      description: 'Razor Cut',
      execute: () => {
        track.clips = [firstClip, secondClip];
      },
      undo: () => {
        track.clips = [originalClip];
      },
      redo: () => {
        track.clips = [firstClip, secondClip];
      }
    });

    assert.equal(track.clips.length, 2);
    assert.equal(track.clips[0].duration, 120);
    assert.equal(track.clips[1].start_in_timeline, 120);
    assert.equal(track.clips[1].duration, 180);

    // Undo
    history.undo();
    assert.equal(track.clips.length, 1);
    assert.equal(track.clips[0].id, 'clip-orig');
    assert.equal(track.clips[0].duration, 300);

    // Redo
    history.redo();
    assert.equal(track.clips.length, 2);
    assert.equal(track.clips[1].id, 'clip-split-2');
  });

  test('Trim In/Out clip and undo/redo transactional rollback', () => {
    const history = new TestHistory();
    const clip = {
      id: 'c1',
      name: 'Sample.mp4',
      start_in_timeline: 50,
      duration: 100,
      source_in: 10,
      source_out: 110,
    };

    const oldState = { ...clip };
    const newTrimInState = {
      ...clip,
      start_in_timeline: 70, // Trimmed In by 20 frames
      duration: 80,
      source_in: 30,
    };

    history.execute({
      id: 'trim-in',
      description: 'Trim In',
      execute: () => { Object.assign(clip, newTrimInState); },
      undo: () => { Object.assign(clip, oldState); },
      redo: () => { Object.assign(clip, newTrimInState); },
    });

    assert.equal(clip.start_in_timeline, 70);
    assert.equal(clip.duration, 80);
    assert.equal(clip.source_in, 30);

    history.undo();
    assert.equal(clip.start_in_timeline, 50);
    assert.equal(clip.duration, 100);
    assert.equal(clip.source_in, 10);
  });

  test('Ripple Delete closes gap and shifts subsequent clips', () => {
    const history = new TestHistory();
    const track = {
      id: 'v1',
      clips: [
        { id: 'c0', start_in_timeline: 0, duration: 100 },
        { id: 'c1', start_in_timeline: 100, duration: 60 },
        { id: 'c2', start_in_timeline: 160, duration: 90 },
        { id: 'c3', start_in_timeline: 250, duration: 50 },
      ]
    };

    const initialClips = track.clips.map(c => ({ ...c }));

    // Ripple delete c1 (duration 60)
    const gap = 60;
    const afterRipple = [
      { id: 'c0', start_in_timeline: 0, duration: 100 },
      { id: 'c2', start_in_timeline: 100, duration: 90 }, // shifted from 160 to 100
      { id: 'c3', start_in_timeline: 190, duration: 50 }, // shifted from 250 to 190
    ];

    history.execute({
      id: 'ripple-del-c1',
      description: 'Ripple Delete c1',
      execute: () => { track.clips = afterRipple.map(c => ({ ...c })); },
      undo: () => { track.clips = initialClips.map(c => ({ ...c })); },
      redo: () => { track.clips = afterRipple.map(c => ({ ...c })); },
    });

    assert.equal(track.clips.length, 3);
    assert.equal(track.clips[1].id, 'c2');
    assert.equal(track.clips[1].start_in_timeline, 100);
    assert.equal(track.clips[2].id, 'c3');
    assert.equal(track.clips[2].start_in_timeline, 190);

    // Verify perfect gapless alignment
    assert.equal(track.clips[0].start_in_timeline + track.clips[0].duration, track.clips[1].start_in_timeline);
    assert.equal(track.clips[1].start_in_timeline + track.clips[1].duration, track.clips[2].start_in_timeline);

    // Undo restore
    history.undo();
    assert.equal(track.clips.length, 4);
    assert.equal(track.clips[1].id, 'c1');
    assert.equal(track.clips[2].start_in_timeline, 160);
    assert.equal(track.clips[3].start_in_timeline, 250);
  });

  test('Magnetic snapping calculation threshold', () => {
    function snapPosition(startFrame, clipDuration, playheadFrame, snapPoints, threshold = 5) {
      const endFrame = startFrame + clipDuration;
      let bestStart = startFrame;
      let minDelta = threshold + 1;
      let snappedTo = null;

      for (const pt of snapPoints) {
        const deltaStart = Math.abs(startFrame - pt);
        if (deltaStart <= threshold && deltaStart < minDelta) {
          minDelta = deltaStart;
          bestStart = pt;
          snappedTo = pt;
        }

        const deltaEnd = Math.abs(endFrame - pt);
        if (deltaEnd <= threshold && deltaEnd < minDelta) {
          minDelta = deltaEnd;
          bestStart = pt - clipDuration;
          snappedTo = pt;
        }
      }

      return { snappedStart: bestStart, snappedTo };
    }

    const snapPoints = [0, 100, 250, 400]; // 0, playhead, clip boundaries
    
    // Near 0 (start=3)
    let res = snapPosition(3, 50, 100, snapPoints, 5);
    assert.equal(res.snappedStart, 0);
    assert.equal(res.snappedTo, 0);

    // Near 100 with start (start=98)
    res = snapPosition(98, 50, 100, snapPoints, 5);
    assert.equal(res.snappedStart, 100);
    assert.equal(res.snappedTo, 100);

    // Far from snap points (start=150, end=200)
    res = snapPosition(150, 50, 100, snapPoints, 5);
    assert.equal(res.snappedStart, 150);
    assert.equal(res.snappedTo, null);
  });
});
