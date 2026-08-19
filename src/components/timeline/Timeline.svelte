<script lang="ts">
  import { onMount } from 'svelte';
  import { projectState } from '../../state/project.svelte';
  import { playback } from '../../state/playback.svelte';
  import { history } from '../../state/history.svelte';
  import {
    Lock,
    Unlock,
    Volume2,
    VolumeX,
    Scissors,
    MousePointer,
    ZoomIn,
    ZoomOut,
    Magnet,
    Trash2,
    Film,
    Music,
  } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';
  import type { Clip, Track, AudioPeaks, Asset } from '../../lib/types';

  const TRACK_HEIGHT = 50;
  const RULER_HEIGHT = 28;
  const TRIM_HANDLE_WIDTH = 8; // px

  let timelineWrapperRef = $state<HTMLDivElement | null>(null);
  let scrollContainerRef = $state<HTMLDivElement | null>(null);
  let tracksCanvasRef = $state<HTMLCanvasElement | null>(null);
  let minimapCanvasRef = $state<HTMLCanvasElement | null>(null);

  let scrollLeft = $state(0);
  let scrollTop = $state(0);
  let viewportWidth = $state(800);
  let viewportHeight = $state(300);

  // Interaction State
  type DragMode = 'none' | 'scrub' | 'move' | 'trim-in' | 'trim-out' | 'minimap-pan';
  let dragMode = $state<DragMode>('none');
  let activeDragClipId = $state<string | null>(null);
  let dragStartMouseX = $state(0);
  let dragStartMouseY = $state(0);
  let dragStartClipStartFrame = $state(0);
  let dragStartClipDuration = $state(0);
  let dragStartClipSourceIn = $state(0);
  let dragStartClipSourceOut = $state(0);
  let dragStartTrackId = $state<string | null>(null);
  let hoveredClipId = $state<string | null>(null);
  let hoverCutFrame = $state<number | null>(null);
  let hoverCursor = $state<'default' | 'ew-resize' | 'crosshair' | 'grab' | 'grabbing'>('default');

  // Snapping guideline feedback
  let activeSnapLine = $state<number | null>(null);

  // Calculate total timeline width in pixels
  let totalProjectFrames = $derived.by(() => {
    let maxFrame = projectState.project.duration_frames || 450;
    for (const t of projectState.project.tracks) {
      for (const c of t.clips) {
        if (c.start_in_timeline + c.duration > maxFrame) {
          maxFrame = c.start_in_timeline + c.duration;
        }
      }
    }
    return maxFrame + 60; // Extra padding
  });

  let totalTimelineWidth = $derived(Math.max(1200, totalProjectFrames * playback.zoomLevel + 400));
  let totalTracksHeight = $derived(projectState.project.tracks.length * TRACK_HEIGHT);

  // Redraw canvas when dependencies change
  $effect(() => {
    // Register reactive dependencies
    const _zoom = playback.zoomLevel;
    const _curFrame = playback.currentFrame;
    const _selected = projectState.selectedClipId;
    const _tracks = projectState.project.tracks;
    const _tool = playback.activeTool;
    const _snap = projectState.snappingEnabled;
    const _snapLine = activeSnapLine;
    const _hoverCut = hoverCutFrame;
    const _w = totalTimelineWidth;
    const _h = totalTracksHeight;
    const _sLeft = scrollLeft;
    const _sTop = scrollTop;

    drawTracksCanvas();
    drawMinimapCanvas();
  });

  function drawTracksCanvas() {
    if (!tracksCanvasRef) return;
    const canvas = tracksCanvasRef;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    const displayWidth = totalTimelineWidth;
    const displayHeight = Math.max(viewportHeight, totalTracksHeight + RULER_HEIGHT);

    if (canvas.width !== displayWidth * dpr || canvas.height !== displayHeight * dpr) {
      canvas.width = displayWidth * dpr;
      canvas.height = displayHeight * dpr;
    }

    ctx.save();
    ctx.scale(dpr, dpr);

    // Clear background
    ctx.fillStyle = '#090a0d';
    ctx.fillRect(0, 0, displayWidth, displayHeight);

    // 1. Draw Timecode Ruler background
    ctx.fillStyle = '#111217';
    ctx.fillRect(0, 0, displayWidth, RULER_HEIGHT);
    ctx.strokeStyle = '#1f242d';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, RULER_HEIGHT);
    ctx.lineTo(displayWidth, RULER_HEIGHT);
    ctx.stroke();

    // Draw ruler tick marks and timecodes
    const fps = projectState.project.fps || 30;
    const zoom = playback.zoomLevel;
    let stepFrames = 30;
    if (zoom > 8) stepFrames = 5;
    else if (zoom > 4) stepFrames = 15;
    else if (zoom < 1) stepFrames = 60;
    else if (zoom < 0.5) stepFrames = 120;

    const maxRulerFrames = Math.ceil(displayWidth / zoom);

    ctx.font = '9px "JetBrains Mono", monospace';
    ctx.textBaseline = 'top';

    for (let f = 0; f < maxRulerFrames; f += stepFrames) {
      const x = f * zoom;
      const isMajor = f % (fps * 2) === 0;

      ctx.fillStyle = isMajor ? '#9ca3af' : '#4b5563';
      ctx.strokeStyle = isMajor ? '#374151' : '#232730';
      ctx.lineWidth = 1;

      // Tick line
      const tickH = isMajor ? 10 : 5;
      ctx.beginPath();
      ctx.moveTo(x, RULER_HEIGHT - tickH);
      ctx.lineTo(x, RULER_HEIGHT);
      ctx.stroke();

      // Label
      if (isMajor || zoom > 2.5) {
        ctx.fillText(framesToTimecode(f, fps), x + 3, 6);
      }
    }

    // 2. Draw Track Lanes
    const tracks = projectState.project.tracks;
    tracks.forEach((track, tIdx) => {
      const laneY = RULER_HEIGHT + tIdx * TRACK_HEIGHT;

      // Track Lane Background
      ctx.fillStyle = tIdx % 2 === 0 ? '#0b0c10' : '#0d0e14';
      ctx.fillRect(0, laneY, displayWidth, TRACK_HEIGHT);

      // Track Divider Line
      ctx.strokeStyle = '#181b22';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(0, laneY + TRACK_HEIGHT);
      ctx.lineTo(displayWidth, laneY + TRACK_HEIGHT);
      ctx.stroke();

      // Lock Pattern overlay if track is locked
      if (track.locked) {
        ctx.fillStyle = 'rgba(234, 179, 8, 0.03)';
        ctx.fillRect(0, laneY, displayWidth, TRACK_HEIGHT);
      }

      // Draw Clips in this track
      for (const clip of track.clips) {
        drawClipOnCanvas(ctx, clip, track, laneY, zoom);
      }
    });

    // 3. Draw Snapping Guideline if active
    if (activeSnapLine !== null && projectState.snappingEnabled) {
      const snapX = activeSnapLine * zoom;
      ctx.strokeStyle = '#06b6d4';
      ctx.lineWidth = 1.5;
      ctx.setLineDash([4, 3]);
      ctx.beginPath();
      ctx.moveTo(snapX, 0);
      ctx.lineTo(snapX, displayHeight);
      ctx.stroke();
      ctx.setLineDash([]);

      // Magnet indicator diamond
      ctx.fillStyle = '#06b6d4';
      ctx.beginPath();
      ctx.arc(snapX, RULER_HEIGHT / 2, 4, 0, Math.PI * 2);
      ctx.fill();
    }

    // 4. Draw Razor Split Preview Line
    if (playback.activeTool === 'cut' && hoverCutFrame !== null) {
      const cutX = hoverCutFrame * zoom;
      ctx.strokeStyle = '#f43f5e';
      ctx.lineWidth = 1.5;
      ctx.setLineDash([3, 2]);
      ctx.beginPath();
      ctx.moveTo(cutX, RULER_HEIGHT);
      ctx.lineTo(cutX, displayHeight);
      ctx.stroke();
      ctx.setLineDash([]);

      // Scissor label
      ctx.fillStyle = '#f43f5e';
      ctx.font = '10px "JetBrains Mono", monospace';
      ctx.fillText(`CUT @ ${hoverCutFrame}f`, cutX + 4, RULER_HEIGHT + 6);
    }

    // 5. Draw Playhead Vertical Line & Head
    const playheadX = playback.currentFrame * zoom;

    // Playhead Vertical Line
    ctx.strokeStyle = '#ef4444';
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(playheadX, RULER_HEIGHT);
    ctx.lineTo(playheadX, displayHeight);
    ctx.stroke();

    // Playhead Ruler Head (polygon shape)
    ctx.fillStyle = '#ef4444';
    ctx.beginPath();
    ctx.moveTo(playheadX - 6, 0);
    ctx.lineTo(playheadX + 6, 0);
    ctx.lineTo(playheadX + 6, RULER_HEIGHT - 8);
    ctx.lineTo(playheadX, RULER_HEIGHT);
    ctx.lineTo(playheadX - 6, RULER_HEIGHT - 8);
    ctx.closePath();
    ctx.fill();

    ctx.restore();
  }

  function drawClipOnCanvas(
    ctx: CanvasRenderingContext2D,
    clip: Clip,
    track: Track,
    laneY: number,
    zoom: number
  ) {
    const clipX = clip.start_in_timeline * zoom;
    const clipW = Math.max(4, clip.duration * zoom);
    const clipH = TRACK_HEIGHT - 8;
    const clipY = laneY + 4;
    const isSelected = projectState.selectedClipId === clip.id;
    const isVideo = track.track_type === 'video';

    ctx.save();

    // Clip Background Rounded Rect
    const radius = 4;
    ctx.beginPath();
    ctx.roundRect(clipX, clipY, clipW, clipH, radius);

    // Gradient fill
    if (isVideo) {
      const grad = ctx.createLinearGradient(clipX, clipY, clipX, clipY + clipH);
      grad.addColorStop(0, '#1d4ed8');
      grad.addColorStop(1, '#1e3a8a');
      ctx.fillStyle = grad;
    } else {
      const grad = ctx.createLinearGradient(clipX, clipY, clipX, clipY + clipH);
      grad.addColorStop(0, '#047857');
      grad.addColorStop(1, '#064e3b');
      ctx.fillStyle = grad;
    }
    ctx.fill();

    // Clip Border
    if (isSelected) {
      ctx.strokeStyle = '#ffffff';
      ctx.lineWidth = 2;
      ctx.stroke();
    } else {
      ctx.strokeStyle = isVideo ? '#3b82f6' : '#10b981';
      ctx.lineWidth = 1;
      ctx.stroke();
    }

    // Draw Audio Waveform inside audio clip
    if (!isVideo) {
      const asset = projectState.project.assets.find((a) => a.id === clip.asset_id);
      if (asset?.audio_peaks && (asset.audio_peaks.total_peaks ?? 0) > 0) {
        drawWaveformOnCanvas(ctx, asset.audio_peaks, clip, clipX, clipY, clipW, clipH);
      }
    }

    // Clip Text Overlay (Name & Duration)
    ctx.save();
    ctx.beginPath();
    ctx.rect(clipX + TRIM_HANDLE_WIDTH, clipY, clipW - TRIM_HANDLE_WIDTH * 2, clipH);
    ctx.clip();

    ctx.fillStyle = '#ffffff';
    ctx.font = '600 11px Inter, sans-serif';
    ctx.textBaseline = 'top';
    ctx.fillText(clip.name, clipX + 8, clipY + 6);

    ctx.fillStyle = 'rgba(255, 255, 255, 0.7)';
    ctx.font = '9px "JetBrains Mono", monospace';
    ctx.fillText(`${clip.duration}f (${framesToTimecode(clip.duration, projectState.project.fps)})`, clipX + 8, clipY + 22);

    ctx.restore();

    // Trim Handles (Left & Right grab strips)
    if (clipW > 16) {
      ctx.fillStyle = isSelected ? 'rgba(255, 255, 255, 0.35)' : 'rgba(255, 255, 255, 0.15)';
      ctx.fillRect(clipX, clipY + 4, 3, clipH - 8);
      ctx.fillRect(clipX + clipW - 3, clipY + 4, 3, clipH - 8);
    }

    ctx.restore();
  }

  function drawWaveformOnCanvas(
    ctx: CanvasRenderingContext2D,
    peaks: AudioPeaks,
    clip: Clip,
    clipX: number,
    clipY: number,
    clipW: number,
    clipH: number
  ) {
    const total = peaks.total_peaks ?? 0;
    if (total === 0) return;

    const asset = projectState.project.assets.find((a) => a.id === clip.asset_id);
    const totalFrames = asset?.duration_frames || (clip.source_out || 300);

    const startRatio = Math.max(0, clip.source_in / totalFrames);
    const endRatio = Math.min(1, (clip.source_in + clip.duration) / totalFrames);

    const startIdx = Math.floor(startRatio * total);
    const endIdx = Math.max(startIdx + 1, Math.min(total, Math.ceil(endRatio * total)));

    const sliceMin = peaks.min_peaks.slice(startIdx, endIdx);
    const sliceMax = peaks.max_peaks.slice(startIdx, endIdx);
    const count = sliceMin.length;
    if (count === 0) return;

    ctx.save();
    ctx.beginPath();
    ctx.rect(clipX + 2, clipY + 2, clipW - 4, clipH - 4);
    ctx.clip();

    const midY = clipY + clipH / 2;
    const maxHalfH = clipH / 2 - 3;

    ctx.fillStyle = 'rgba(52, 211, 153, 0.45)';

    const step = Math.max(1, Math.floor(count / (clipW / 2)));

    for (let i = 0; i < count; i += step) {
      const x = clipX + (i / count) * clipW;
      const maxVal = Math.min(1, Math.max(0.05, sliceMax[i] || 0.05));
      const minVal = Math.max(-1, Math.min(-0.05, sliceMin[i] || -0.05));

      const topY = midY - maxVal * maxHalfH;
      const botY = midY - minVal * maxHalfH;

      ctx.fillRect(x, topY, Math.max(1, (step / count) * clipW), botY - topY);
    }

    ctx.restore();
  }

  function drawMinimapCanvas() {
    if (!minimapCanvasRef) return;
    const canvas = minimapCanvasRef;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    const w = canvas.clientWidth || 300;
    const h = 24;

    if (canvas.width !== w * dpr || canvas.height !== h * dpr) {
      canvas.width = w * dpr;
      canvas.height = h * dpr;
    }

    ctx.save();
    ctx.scale(dpr, dpr);

    // Background
    ctx.fillStyle = '#0f1117';
    ctx.fillRect(0, 0, w, h);

    const totalF = Math.max(totalProjectFrames, 1);
    const tracks = projectState.project.tracks;
    const trackH = tracks.length > 0 ? (h - 4) / tracks.length : h;

    // Draw mini clips
    tracks.forEach((track, tIdx) => {
      const y = 2 + tIdx * trackH;
      for (const clip of track.clips) {
        const x = (clip.start_in_timeline / totalF) * w;
        const clipMiniW = Math.max(2, (clip.duration / totalF) * w);
        ctx.fillStyle = track.track_type === 'video' ? '#3b82f6' : '#10b981';
        ctx.fillRect(x, y, clipMiniW, Math.max(2, trackH - 1));
      }
    });

    // Draw visible viewport rectangle
    const visibleStartFrame = scrollLeft / playback.zoomLevel;
    const visibleEndFrame = (scrollLeft + viewportWidth) / playback.zoomLevel;
    const viewX = Math.max(0, (visibleStartFrame / totalF) * w);
    const viewW = Math.max(15, ((visibleEndFrame - visibleStartFrame) / totalF) * w);

    ctx.fillStyle = 'rgba(59, 130, 246, 0.15)';
    ctx.fillRect(viewX, 0, viewW, h);
    ctx.strokeStyle = '#3b82f6';
    ctx.lineWidth = 1.5;
    ctx.strokeRect(viewX, 0, viewW, h);

    // Draw playhead tick in minimap
    const playheadMiniX = (playback.currentFrame / totalF) * w;
    ctx.fillStyle = '#ef4444';
    ctx.fillRect(playheadMiniX - 1, 0, 2, h);

    ctx.restore();
  }

  // --- Mouse / Wheel / Interaction Handlers ---

  function handleCanvasMouseDown(e: MouseEvent) {
    if (!tracksCanvasRef || !scrollContainerRef) return;
    const rect = tracksCanvasRef.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;

    // Check if clicked in Ruler
    if (mouseY <= RULER_HEIGHT) {
      dragMode = 'scrub';
      const frame = Math.max(0, mouseX / playback.zoomLevel);
      playback.startScrub(frame);
      window.addEventListener('mousemove', handleWindowMouseMove);
      window.addEventListener('mouseup', handleWindowMouseUp);
      return;
    }

    // Check if clicked on a clip
    const trackIndex = Math.floor((mouseY - RULER_HEIGHT) / TRACK_HEIGHT);
    const track = projectState.project.tracks[trackIndex];

    if (!track) {
      projectState.selectClip(null);
      return;
    }

    const clickedFrame = mouseX / playback.zoomLevel;
    const clip = track.clips.find(
      (c) => clickedFrame >= c.start_in_timeline && clickedFrame <= c.start_in_timeline + c.duration
    );

    if (playback.activeTool === 'cut') {
      if (clip && !track.locked) {
        projectState.splitClip(clip.id, clickedFrame);
      }
      return;
    }

    if (!clip) {
      projectState.selectClip(null);
      return;
    }

    projectState.selectClip(clip.id);
    activeDragClipId = clip.id;
    dragStartMouseX = e.clientX;
    dragStartMouseY = e.clientY;
    dragStartClipStartFrame = clip.start_in_timeline;
    dragStartClipDuration = clip.duration;
    dragStartClipSourceIn = clip.source_in;
    dragStartClipSourceOut = clip.source_out;
    dragStartTrackId = track.id;

    // Detect if clicking left trim handle, right trim handle, or body
    const clipPixelX = clip.start_in_timeline * playback.zoomLevel;
    const clipPixelW = clip.duration * playback.zoomLevel;

    if (mouseX <= clipPixelX + TRIM_HANDLE_WIDTH) {
      dragMode = 'trim-in';
    } else if (mouseX >= clipPixelX + clipPixelW - TRIM_HANDLE_WIDTH) {
      dragMode = 'trim-out';
    } else {
      dragMode = 'move';
    }

    window.addEventListener('mousemove', handleWindowMouseMove);
    window.addEventListener('mouseup', handleWindowMouseUp);
  }

  function handleCanvasMouseMove(e: MouseEvent) {
    if (!tracksCanvasRef) return;
    const rect = tracksCanvasRef.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;

    if (dragMode === 'none') {
      // Hover detection for cursor styling & razor cut preview
      if (mouseY <= RULER_HEIGHT) {
        hoverCursor = 'ew-resize';
        hoverCutFrame = null;
        hoveredClipId = null;
        return;
      }

      const trackIndex = Math.floor((mouseY - RULER_HEIGHT) / TRACK_HEIGHT);
      const track = projectState.project.tracks[trackIndex];
      const hoverFrame = mouseX / playback.zoomLevel;

      if (!track) {
        hoverCursor = 'default';
        hoverCutFrame = null;
        hoveredClipId = null;
        return;
      }

      const clip = track.clips.find(
        (c) => hoverFrame >= c.start_in_timeline && hoverFrame <= c.start_in_timeline + c.duration
      );

      if (playback.activeTool === 'cut') {
        hoverCursor = 'crosshair';
        hoverCutFrame = clip ? Math.round(hoverFrame) : null;
        hoveredClipId = clip ? clip.id : null;
        return;
      }

      if (clip) {
        hoveredClipId = clip.id;
        const clipPixelX = clip.start_in_timeline * playback.zoomLevel;
        const clipPixelW = clip.duration * playback.zoomLevel;

        if (mouseX <= clipPixelX + TRIM_HANDLE_WIDTH || mouseX >= clipPixelX + clipPixelW - TRIM_HANDLE_WIDTH) {
          hoverCursor = 'ew-resize';
        } else {
          hoverCursor = 'grab';
        }
      } else {
        hoverCursor = 'default';
        hoveredClipId = null;
      }
      hoverCutFrame = null;
    }
  }

  function handleWindowMouseMove(e: MouseEvent) {
    if (dragMode === 'scrub') {
      if (!tracksCanvasRef) return;
      const rect = tracksCanvasRef.getBoundingClientRect();
      const mouseX = e.clientX - rect.left;
      const frame = Math.max(0, mouseX / playback.zoomLevel);
      playback.updateScrub(frame);
    } else if (dragMode === 'move' && activeDragClipId) {
      const deltaX = e.clientX - dragStartMouseX;
      const deltaFrames = deltaX / playback.zoomLevel;
      const rawNewStart = Math.max(0, dragStartClipStartFrame + deltaFrames);

      // Magnetic Snapping
      const { snappedStart, snappedTo } = projectState.snapPosition(
        rawNewStart,
        dragStartClipDuration,
        playback.currentFrame,
        6 / playback.zoomLevel,
        activeDragClipId
      );
      activeSnapLine = snappedTo;

      // Track shifting (vertical drag)
      if (tracksCanvasRef) {
        const rect = tracksCanvasRef.getBoundingClientRect();
        const mouseY = e.clientY - rect.top;
        const targetTrackIdx = Math.max(0, Math.min(projectState.project.tracks.length - 1, Math.floor((mouseY - RULER_HEIGHT) / TRACK_HEIGHT)));
        const targetTrack = projectState.project.tracks[targetTrackIdx];
        const srcTrack = projectState.project.tracks.find((t) => t.id === dragStartTrackId);

        if (targetTrack && srcTrack && targetTrack.track_type === srcTrack.track_type && !targetTrack.locked) {
          projectState.moveClip(activeDragClipId, targetTrack.id, snappedStart, false);
        } else {
          projectState.updateClipPosition(activeDragClipId, snappedStart);
        }
      }
    } else if (dragMode === 'trim-in' && activeDragClipId) {
      const deltaX = e.clientX - dragStartMouseX;
      const deltaFrames = deltaX / playback.zoomLevel;
      const proposedFrame = dragStartClipStartFrame + deltaFrames;

      const { snappedStart, snappedTo } = projectState.snapPosition(
        proposedFrame,
        0,
        playback.currentFrame,
        6 / playback.zoomLevel,
        activeDragClipId
      );
      activeSnapLine = snappedTo;

      projectState.trimClip(activeDragClipId, 'in', snappedStart, false);
      playback.seek(snappedStart); // Live preview monitor update during trim
    } else if (dragMode === 'trim-out' && activeDragClipId) {
      const deltaX = e.clientX - dragStartMouseX;
      const deltaFrames = deltaX / playback.zoomLevel;
      const proposedEndFrame = dragStartClipStartFrame + dragStartClipDuration + deltaFrames;

      const { snappedStart, snappedTo } = projectState.snapPosition(
        proposedEndFrame,
        0,
        playback.currentFrame,
        6 / playback.zoomLevel,
        activeDragClipId
      );
      activeSnapLine = snappedTo;

      projectState.trimClip(activeDragClipId, 'out', snappedStart, false);
      playback.seek(snappedStart); // Live preview monitor update during trim
    } else if (dragMode === 'minimap-pan' && minimapCanvasRef && scrollContainerRef) {
      const rect = minimapCanvasRef.getBoundingClientRect();
      const mouseX = e.clientX - rect.left;
      const ratio = Math.max(0, Math.min(1, mouseX / rect.width));
      const targetFrame = ratio * totalProjectFrames;
      const targetScroll = targetFrame * playback.zoomLevel - viewportWidth / 2;
      scrollContainerRef.scrollLeft = Math.max(0, targetScroll);
    }
  }

  function handleWindowMouseUp() {
    if (dragMode === 'scrub') {
      playback.endScrub();
    } else if ((dragMode === 'move' || dragMode === 'trim-in' || dragMode === 'trim-out') && activeDragClipId) {
      // Record transaction to history after drag release
      const found = projectState.findClipAndTrack(activeDragClipId);
      if (found) {
        const { track, clip } = found;
        if (dragMode === 'move') {
          const oldTId = dragStartTrackId!;
          const oldS = dragStartClipStartFrame;
          const newTId = track.id;
          const newS = clip.start_in_timeline;

          if (oldTId !== newTId || oldS !== newS) {
            history.execute({
              id: `move-${clip.id}-${Date.now()}`,
              description: `Move ${clip.name}`,
              execute: () => {
                projectState.moveClip(clip.id, newTId, newS, false);
              },
              undo: () => {
                projectState.moveClip(clip.id, oldTId, oldS, false);
              },
              redo: () => {
                projectState.moveClip(clip.id, newTId, newS, false);
              },
            });
          }
        } else if (dragMode === 'trim-in' || dragMode === 'trim-out') {
          const oldS = dragStartClipStartFrame;
          const oldD = dragStartClipDuration;
          const oldIn = dragStartClipSourceIn;
          const oldOut = dragStartClipSourceOut;

          const newS = clip.start_in_timeline;
          const newD = clip.duration;
          const newIn = clip.source_in;
          const newOut = clip.source_out;

          if (oldS !== newS || oldD !== newD || oldIn !== newIn || oldOut !== newOut) {
            history.execute({
              id: `trim-${clip.id}-${Date.now()}`,
              description: `Trim ${clip.name}`,
              execute: () => {
                clip.start_in_timeline = newS;
                clip.duration = newD;
                clip.source_in = newIn;
                clip.source_out = newOut;
                projectState.syncBackend();
              },
              undo: () => {
                clip.start_in_timeline = oldS;
                clip.duration = oldD;
                clip.source_in = oldIn;
                clip.source_out = oldOut;
                projectState.syncBackend();
              },
              redo: () => {
                clip.start_in_timeline = newS;
                clip.duration = newD;
                clip.source_in = newIn;
                clip.source_out = newOut;
                projectState.syncBackend();
              },
            });
          }
        }
      }
    }

    dragMode = 'none';
    activeDragClipId = null;
    activeSnapLine = null;
    window.removeEventListener('mousemove', handleWindowMouseMove);
    window.removeEventListener('mouseup', handleWindowMouseUp);
  }

  function handleScroll(e: Event) {
    const target = e.currentTarget as HTMLDivElement;
    scrollLeft = target.scrollLeft;
    scrollTop = target.scrollTop;
  }

  function handleWheel(e: WheelEvent) {
    if (e.ctrlKey || e.metaKey) {
      // Zoom on Ctrl+Wheel / Pinch
      e.preventDefault();
      const zoomFactor = e.deltaY < 0 ? 1.15 : 0.87;
      playback.setZoom(playback.zoomLevel * zoomFactor);
    }
  }

  function handleMinimapMouseDown(e: MouseEvent) {
    dragMode = 'minimap-pan';
    handleWindowMouseMove(e);
    window.addEventListener('mousemove', handleWindowMouseMove);
    window.addEventListener('mouseup', handleWindowMouseUp);
  }

  function handleDragOver(e: DragEvent) {
    e.preventDefault();
    if (e.dataTransfer) {
      e.dataTransfer.dropEffect = 'copy';
    }
  }

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    if (!e.dataTransfer || !tracksCanvasRef) return;
    const rawData = e.dataTransfer.getData('text/plain');
    if (!rawData) return;
    try {
      const asset: Asset = JSON.parse(rawData);
      if (!asset || !asset.id) return;

      const rect = tracksCanvasRef.getBoundingClientRect();
      const mouseX = e.clientX - rect.left;
      const mouseY = e.clientY - rect.top;

      const trackIndex = Math.max(
        0,
        Math.min(
          projectState.project.tracks.length - 1,
          Math.floor((mouseY - RULER_HEIGHT) / TRACK_HEIGHT)
        )
      );
      let targetTrack = projectState.project.tracks[trackIndex];

      const neededType = asset.has_video ? 'video' : 'audio';
      if (!targetTrack || targetTrack.track_type !== neededType) {
        targetTrack =
          projectState.project.tracks.find((t) => t.track_type === neededType && !t.locked) ||
          targetTrack;
      }

      if (!targetTrack || targetTrack.locked) return;

      const rawDropFrame = Math.max(0, mouseX / playback.zoomLevel);
      const clipDuration = asset.duration_frames || 150;

      // Snap dropped clip
      const { snappedStart } = projectState.snapPosition(
        rawDropFrame,
        clipDuration,
        playback.currentFrame,
        6 / playback.zoomLevel
      );

      const newClip: Clip = {
        id: `clip-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        asset_id: asset.id,
        name: asset.file_name,
        start_in_timeline: snappedStart,
        duration: clipDuration,
        source_in: 0,
        source_out: clipDuration,
        speed: 1.0,
        volume: 1.0,
        transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
      };

      const trackToUse = targetTrack;
      history.execute({
        id: `add-clip-${newClip.id}`,
        description: `Add ${newClip.name}`,
        execute: () => {
          trackToUse.clips.push(newClip);
          projectState.selectClip(newClip.id);
          projectState.syncBackend();
        },
        undo: () => {
          trackToUse.clips = trackToUse.clips.filter((c) => c.id !== newClip.id);
          if (projectState.selectedClipId === newClip.id) {
            projectState.selectClip(null);
          }
          projectState.syncBackend();
        },
        redo: () => {
          trackToUse.clips.push(newClip);
          projectState.selectClip(newClip.id);
          projectState.syncBackend();
        },
      });
    } catch {
      // Ignore non-JSON payload
    }
  }

  onMount(() => {
    const updateDimensions = () => {
      if (scrollContainerRef) {
        viewportWidth = scrollContainerRef.clientWidth;
        viewportHeight = scrollContainerRef.clientHeight;
      }
    };
    updateDimensions();
    window.addEventListener('resize', updateDimensions);
    return () => window.removeEventListener('resize', updateDimensions);
  });
</script>

<div class="timeline-container" bind:this={timelineWrapperRef}>
  <!-- Timeline Toolbar -->
  <div class="timeline-toolbar">
    <div class="left-controls">
      <span class="toolbar-title">TIMELINE</span>

      <div class="tool-segmented">
        <button
          class="seg-btn"
          class:active={playback.activeTool === 'select'}
          onclick={() => playback.setTool('select')}
          title="Selection Tool (V)"
        >
          <MousePointer size={13} />
        </button>
        <button
          class="seg-btn"
          class:active={playback.activeTool === 'cut'}
          onclick={() => playback.setTool('cut')}
          title="Razor Blade Tool (C)"
        >
          <Scissors size={13} />
        </button>
      </div>

      <button
        class="icon-toggle"
        class:active={projectState.snappingEnabled}
        onclick={() => projectState.snappingEnabled = !projectState.snappingEnabled}
        title="Magnet Snapping (N)"
      >
        <Magnet size={13} />
      </button>

      <div class="divider"></div>

      <!-- Add Track Quick Actions -->
      <button class="track-add-btn" onclick={() => projectState.addTrack('video')} title="Add Video Track">
        <Film size={12} />
        <span>+ Video</span>
      </button>
      <button class="track-add-btn" onclick={() => projectState.addTrack('audio')} title="Add Audio Track">
        <Music size={12} />
        <span>+ Audio</span>
      </button>
    </div>

    <!-- Mini-Map Overview Navigation -->
    <div class="minimap-container" title="Timeline Mini-Map (Click/drag to pan)">
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <canvas
        bind:this={minimapCanvasRef}
        class="minimap-canvas"
        onmousedown={handleMinimapMouseDown}
      ></canvas>
    </div>

    <!-- Zoom Slider Controls -->
    <div class="zoom-controls">
      <button class="zoom-btn" onclick={() => playback.setZoom(playback.zoomLevel - 0.5)} title="Zoom Out">
        <ZoomOut size={13} />
      </button>
      <input
        type="range"
        min="0.5"
        max="12"
        step="0.1"
        bind:value={playback.zoomLevel}
        class="zoom-slider"
      />
      <button class="zoom-btn" onclick={() => playback.setZoom(playback.zoomLevel + 0.5)} title="Zoom In">
        <ZoomIn size={13} />
      </button>
    </div>
  </div>

  <!-- Timeline Body: Track Headers + Canvas Tracks Scroll Area -->
  <div class="timeline-body">
    <!-- Left Track Headers Column -->
    <div class="track-headers" style="transform: translateY({-scrollTop}px);">
      <div class="ruler-spacer">
        <span class="track-headers-label">TRACKS</span>
      </div>

      {#each projectState.project.tracks as track (track.id)}
        <div
          class="track-header"
          class:video-header={track.track_type === 'video'}
          class:audio-header={track.track_type === 'audio'}
          class:selected-track={projectState.selectedTrackId === track.id}
          onclick={() => projectState.selectTrack(track.id)}
          role="presentation"
        >
          <div class="track-info">
            <span class="track-badge" class:video={track.track_type === 'video'} class:audio={track.track_type === 'audio'}>
              {track.track_type === 'video' ? `V${track.index + 1}` : `A${track.index + 1}`}
            </span>
            <span class="track-name" title={track.name}>{track.name}</span>
          </div>

          <div class="track-actions">
            <!-- Mute Toggle -->
            <button
              class="track-btn"
              class:active={track.muted}
              onclick={(e) => { e.stopPropagation(); projectState.toggleTrackMute(track.id); }}
              title={track.muted ? "Unmute Track (M)" : "Mute Track (M)"}
            >
              {#if track.muted}
                <VolumeX size={12} color="#f43f5e" />
              {:else}
                <Volume2 size={12} />
              {/if}
            </button>

            <!-- Solo Toggle -->
            <button
              class="track-btn solo-btn"
              class:active={track.solo}
              onclick={(e) => { e.stopPropagation(); projectState.toggleTrackSolo(track.id); }}
              title={track.solo ? "Unsolo Track (S)" : "Solo Track (S)"}
            >
              <span>S</span>
            </button>

            <!-- Lock Toggle -->
            <button
              class="track-btn"
              class:active={track.locked}
              onclick={(e) => { e.stopPropagation(); projectState.toggleTrackLock(track.id); }}
              title={track.locked ? "Unlock Track (L)" : "Lock Track (L)"}
            >
              {#if track.locked}
                <Lock size={12} color="#f59e0b" />
              {:else}
                <Unlock size={12} />
              {/if}
            </button>

            <!-- Delete Track -->
            {#if projectState.project.tracks.length > 1}
              <button
                class="track-btn delete-btn"
                onclick={(e) => { e.stopPropagation(); projectState.deleteTrack(track.id); }}
                title="Delete Track"
              >
                <Trash2 size={11} />
              </button>
            {/if}
          </div>
        </div>
      {/each}
    </div>

    <!-- Right Scrollable 2D Canvas Tracks Area -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="canvas-scroll-container"
      bind:this={scrollContainerRef}
      onscroll={handleScroll}
      onwheel={handleWheel}
      ondragover={handleDragOver}
      ondrop={handleDrop}
      role="region"
      aria-label="Timeline Canvas Tracks Area"
    >
      <canvas
        bind:this={tracksCanvasRef}
        class="tracks-canvas"
        style="cursor: {hoverCursor}; width: {totalTimelineWidth}px; height: {Math.max(viewportHeight, totalTracksHeight + RULER_HEIGHT)}px;"
        onmousedown={handleCanvasMouseDown}
        onmousemove={handleCanvasMouseMove}
      ></canvas>
    </div>
  </div>
</div>

<style>
  .timeline-container {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-app);
    border-top: 1px solid var(--border-subtle);
    user-select: none;
    overflow: hidden;
  }

  .timeline-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 34px;
    padding: 0 12px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border-subtle);
    z-index: 20;
    gap: 12px;
  }

  .left-controls {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  .toolbar-title {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    color: var(--text-secondary);
    margin-right: 4px;
  }

  .tool-segmented {
    display: flex;
    background: var(--bg-surface);
    border-radius: var(--radius-sm);
    padding: 2px;
    gap: 2px;
    border: 1px solid var(--border-subtle);
  }

  .seg-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 20px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    border-radius: 2px;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .seg-btn:hover {
    color: var(--text-primary);
  }

  .seg-btn.active {
    color: #ffffff;
    background: var(--accent-primary);
  }

  .icon-toggle {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: var(--radius-sm);
    background: transparent;
    border: 1px solid transparent;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .icon-toggle.active {
    color: var(--accent-cyan);
    background: rgba(6, 182, 212, 0.12);
    border-color: rgba(6, 182, 212, 0.3);
  }

  .divider {
    width: 1px;
    height: 16px;
    background: var(--border-subtle);
  }

  .track-add-btn {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    padding: 0 6px;
    font-size: 10px;
    font-weight: 500;
    color: var(--text-muted);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .track-add-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .minimap-container {
    flex: 1;
    max-width: 380px;
    height: 24px;
    border-radius: var(--radius-sm);
    overflow: hidden;
    border: 1px solid var(--border-subtle);
    background: #090a0d;
    cursor: pointer;
  }

  .minimap-canvas {
    width: 100%;
    height: 100%;
    display: block;
  }

  .zoom-controls {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .zoom-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    border-radius: var(--radius-sm);
  }

  .zoom-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  .zoom-slider {
    width: 76px;
    accent-color: var(--accent-primary);
    cursor: pointer;
  }

  .timeline-body {
    flex: 1;
    display: flex;
    overflow: hidden;
    position: relative;
  }

  .track-headers {
    width: 150px;
    background: var(--bg-panel);
    border-right: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    z-index: 10;
    flex-shrink: 0;
  }

  .ruler-spacer {
    height: 28px;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    display: flex;
    align-items: center;
    padding: 0 8px;
  }

  .track-headers-label {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.08em;
    color: var(--text-muted);
  }

  .track-header {
    height: 50px;
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 8px;
    background: var(--bg-panel);
    transition: background 0.15s ease;
  }

  .track-header:hover {
    background: var(--bg-surface);
  }

  .track-header.selected-track {
    border-left: 2px solid var(--accent-primary);
  }

  .track-info {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow: hidden;
  }

  .track-badge {
    font-size: 9px;
    font-family: var(--font-mono);
    font-weight: 700;
    padding: 1px 4px;
    border-radius: 2px;
  }

  .track-badge.video {
    background: rgba(59, 130, 246, 0.2);
    color: #60a5fa;
  }

  .track-badge.audio {
    background: rgba(16, 185, 129, 0.2);
    color: #34d399;
  }

  .track-name {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 55px;
  }

  .track-actions {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .track-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    border-radius: 2px;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .track-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .solo-btn {
    font-size: 9px;
    font-weight: 700;
    font-family: var(--font-mono);
  }

  .solo-btn.active {
    color: #fbbf24;
    background: rgba(245, 158, 11, 0.15);
  }

  .delete-btn:hover {
    color: var(--accent-rose);
  }

  .canvas-scroll-container {
    flex: 1;
    overflow-x: auto;
    overflow-y: auto;
    position: relative;
    background: #090a0d;
  }

  .tracks-canvas {
    display: block;
  }
</style>
