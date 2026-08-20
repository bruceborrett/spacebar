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
    Eye,
    EyeOff,
    Scissors,
    MousePointer,
    Magnet,
    Trash2,
    Plus,
    Film,
    Music,
    ZoomIn,
    ZoomOut
  } from '@lucide/svelte';
  import { framesToTimecode } from '../../lib/timecode';
  import type { Clip, Track, AudioPeaks, Asset } from '../../lib/types';

  const TRACK_HEIGHT = 54;
  const RULER_HEIGHT = 32;
  const TRIM_HANDLE_WIDTH = 10;

  let timelineWrapperRef = $state<HTMLDivElement | null>(null);
  let scrollContainerRef = $state<HTMLDivElement | null>(null);
  let tracksCanvasRef = $state<HTMLCanvasElement | null>(null);

  let scrollLeft = $state(0);
  let scrollTop = $state(0);
  let viewportWidth = $state(800);
  let viewportHeight = $state(300);

  // Interaction State
  let dragMode = $state<
    'none' | 'scrub' | 'move' | 'trim-in' | 'trim-out' | 'fade-in' | 'fade-out'
  >('none');
  let activeDragClipId = $state<string | null>(null);
  let dragStartMouseX = 0;
  let dragStartMouseY = 0;
  let dragStartClipStartFrame = 0;
  let dragStartClipDuration = 0;
  let dragStartClipSourceIn = 0;
  let dragStartClipSourceOut = 0;
  let dragStartTrackId = $state<string | null>(null);
  let dragStartFadeIn = 0;
  let dragStartFadeOut = 0;
  let hoverCutFrame = $state<number | null>(null);
  let hoverCursor = $state<'default' | 'ew-resize' | 'crosshair' | 'grab' | 'grabbing'>('default');

  let activeSnapLine = $state<number | null>(null);
  let timelineSpeed = $state(1.5);

  let totalProjectFrames = $derived.by(() => {
    let maxFrame = projectState.project.duration_frames || 600;
    for (const t of projectState.project.tracks) {
      for (const c of t.clips) {
        if (c.start_in_timeline + c.duration > maxFrame) {
          maxFrame = c.start_in_timeline + c.duration;
        }
      }
    }
    return maxFrame + 90;
  });

  let totalTimelineWidth = $derived(Math.max(1400, totalProjectFrames * playback.zoomLevel + 400));
  let totalTracksHeight = $derived(projectState.project.tracks.length * TRACK_HEIGHT);

  $effect(() => {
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
    ctx.fillStyle = '#0a0b0e';
    ctx.fillRect(0, 0, displayWidth, displayHeight);

    // 1. Draw Timecode Ruler
    ctx.fillStyle = '#0e0f14';
    ctx.fillRect(0, 0, displayWidth, RULER_HEIGHT);

    const fps = projectState.project.fps || 30;
    const zoom = playback.zoomLevel;
    const stepSeconds = zoom > 5 ? 2 : zoom > 2 ? 5 : 10;
    const stepFrames = stepSeconds * fps;
    const maxRulerFrames = Math.ceil(displayWidth / zoom);

    ctx.font = '500 10px "JetBrains Mono", monospace';
    ctx.textBaseline = 'middle';

    for (let f = 0; f < maxRulerFrames; f += stepFrames) {
      const x = f * zoom;
      const tc = framesToTimecode(f, fps);
      const parts = tc.split(':');
      const minSec = `${parts[1]}:${parts[2]}`;

      // Timecode label
      ctx.fillStyle = '#71717a';
      ctx.fillText(minSec, x + 6, RULER_HEIGHT / 2);

      // Subtle dot ticks
      const dotCount = 8;
      const dotSpacing = (stepFrames * zoom) / (dotCount + 1);
      ctx.fillStyle = 'rgba(255, 255, 255, 0.08)';

      for (let d = 1; d <= dotCount; d++) {
        const dotX = x + d * dotSpacing;
        if (dotX < displayWidth) {
          ctx.beginPath();
          ctx.arc(dotX, RULER_HEIGHT / 2, 1, 0, Math.PI * 2);
          ctx.fill();
        }
      }
    }

    // 2. Draw Track Lanes
    const tracks = projectState.project.tracks;
    tracks.forEach((track, tIdx) => {
      const laneY = RULER_HEIGHT + tIdx * TRACK_HEIGHT;

      // Subtle alternating tone
      ctx.fillStyle = tIdx % 2 === 0 ? '#0b0c10' : '#090a0d';
      ctx.fillRect(0, laneY, displayWidth, TRACK_HEIGHT);

      // Locked Track Overlay
      if (track.locked) {
        ctx.fillStyle = 'rgba(245, 158, 11, 0.02)';
        ctx.fillRect(0, laneY, displayWidth, TRACK_HEIGHT);
      }

      // Draw Clips
      for (const clip of track.clips) {
        drawClipOnCanvas(ctx, clip, track, laneY, zoom);
      }
    });

    // 3. Snapping Guideline
    if (activeSnapLine !== null && projectState.snappingEnabled) {
      const snapX = activeSnapLine * zoom;
      ctx.strokeStyle = '#38bdf8';
      ctx.lineWidth = 1.5;
      ctx.setLineDash([4, 3]);
      ctx.beginPath();
      ctx.moveTo(snapX, 0);
      ctx.lineTo(snapX, displayHeight);
      ctx.stroke();
      ctx.setLineDash([]);
    }

    // 4. Razor Split Preview Line
    if (playback.activeTool === 'cut' && hoverCutFrame !== null) {
      const cutX = hoverCutFrame * zoom;
      ctx.strokeStyle = '#f87171';
      ctx.lineWidth = 1.5;
      ctx.setLineDash([3, 2]);
      ctx.beginPath();
      ctx.moveTo(cutX, RULER_HEIGHT);
      ctx.lineTo(cutX, displayHeight);
      ctx.stroke();
      ctx.setLineDash([]);
    }

    // 5. Clean White Playhead
    const playheadX = playback.currentFrame * zoom;

    // Laser Line Dropping Down
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(playheadX, RULER_HEIGHT);
    ctx.lineTo(playheadX, displayHeight);
    ctx.stroke();

    // Top White Capsule Handle
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.roundRect(playheadX - 6, 6, 12, 20, 6);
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
    const clipW = Math.max(10, clip.duration * zoom);
    const clipH = TRACK_HEIGHT - 10;
    const clipY = laneY + 5;
    const isSelected = projectState.selectedClipId === clip.id;
    const trackType = track.track_type;
    const radius = 12; // Sleek modern pill radius

    ctx.save();

    // Clip Background Rounded Rect
    ctx.beginPath();
    ctx.roundRect(clipX, clipY, clipW, clipH, radius);

    if (trackType === 'video') {
      // Sleek Monotone Slate Gradient
      const grad = ctx.createLinearGradient(clipX, clipY, clipX, clipY + clipH);
      grad.addColorStop(0, '#272b38');
      grad.addColorStop(1, '#1b1e27');
      ctx.fillStyle = grad;
      ctx.fill();
    } else if (trackType === 'audio') {
      // Sleek Charcoal
      const grad = ctx.createLinearGradient(clipX, clipY, clipX, clipY + clipH);
      grad.addColorStop(0, '#1c242c');
      grad.addColorStop(1, '#131920');
      ctx.fillStyle = grad;
      ctx.fill();
    } else {
      // Text Clip
      const grad = ctx.createLinearGradient(clipX, clipY, clipX, clipY + clipH);
      grad.addColorStop(0, '#222d3d');
      grad.addColorStop(1, '#161e2b');
      ctx.fillStyle = grad;
      ctx.fill();
    }

    ctx.restore();

    // Border
    ctx.save();
    ctx.beginPath();
    ctx.roundRect(clipX, clipY, clipW, clipH, radius);
    if (isSelected) {
      ctx.strokeStyle = '#ffffff';
      ctx.lineWidth = 1.5;
    } else {
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
      ctx.lineWidth = 1;
    }
    ctx.stroke();
    ctx.restore();

    // Draw Inset Thumbnail Box for Video Clips
    if (trackType === 'video' && clipW > 40) {
      const thumbSize = clipH - 8;
      const thumbX = clipX + 4;
      const thumbY = clipY + 4;
      const thumbRadius = 8;

      ctx.save();
      ctx.beginPath();
      ctx.roundRect(thumbX, thumbY, thumbSize * 1.25, thumbSize, thumbRadius);
      ctx.clip();

      ctx.fillStyle = '#101217';
      ctx.fillRect(thumbX, thumbY, thumbSize * 1.25, thumbSize);

      ctx.restore();
    }

    // Video Transitions Indicators
    if (trackType === 'video') {
      if (clip.transition_in) {
        const inW = Math.min(clipW * 0.45, (clip.transition_in.duration_frames || 15) * zoom);
        ctx.save();
        ctx.beginPath();
        ctx.moveTo(clipX, clipY);
        ctx.lineTo(clipX + inW, clipY);
        ctx.lineTo(clipX, clipY + clipH);
        ctx.closePath();
        ctx.fillStyle = 'rgba(56, 189, 248, 0.22)';
        ctx.fill();
        ctx.strokeStyle = 'rgba(56, 189, 248, 0.6)';
        ctx.lineWidth = 1;
        ctx.stroke();

        ctx.font = '700 8px Inter, sans-serif';
        ctx.fillStyle = '#38bdf8';
        ctx.fillText('IN', clipX + 4, clipY + 12);
        ctx.restore();
      }

      if (clip.transition_out) {
        const outW = Math.min(clipW * 0.45, (clip.transition_out.duration_frames || 15) * zoom);
        ctx.save();
        ctx.beginPath();
        ctx.moveTo(clipX + clipW, clipY);
        ctx.lineTo(clipX + clipW - outW, clipY + clipH);
        ctx.lineTo(clipX + clipW, clipY + clipH);
        ctx.closePath();
        ctx.fillStyle = 'rgba(56, 189, 248, 0.22)';
        ctx.fill();
        ctx.strokeStyle = 'rgba(56, 189, 248, 0.6)';
        ctx.lineWidth = 1;
        ctx.stroke();

        ctx.font = '700 8px Inter, sans-serif';
        ctx.fillStyle = '#38bdf8';
        ctx.fillText('OUT', clipX + clipW - 20, clipY + 12);
        ctx.restore();
      }
    }

    // Draw Waveform for Audio Clips
    if (trackType === 'audio') {
      const waveX = clipX + 12;
      const waveW = Math.max(10, clipW - 24);
      const waveY = clipY + clipH / 2;

      ctx.save();
      ctx.fillStyle = 'rgba(255, 255, 255, 0.25)';

      const barCount = Math.floor(waveW / 4);
      for (let b = 0; b < barCount; b++) {
        const bx = waveX + b * 4;
        const h = 4 + Math.abs(Math.sin((b + clip.start_in_timeline * 0.1) * 0.4) * (clipH * 0.32));
        ctx.beginPath();
        ctx.roundRect(bx, waveY - h, 2, h * 2, 1);
        ctx.fill();
      }
      ctx.restore();

      // Audio Volume Envelope Curve & Fade Handles
      const vol = Math.max(0, Math.min(2, clip.volume ?? 1.0));
      const volY = clipY + clipH - (vol / 2.0) * (clipH - 14) - 7;
      const fadeInW = Math.min(clipW / 2, (clip.fade_in_frames || 0) * zoom);
      const fadeOutW = Math.min(clipW / 2, (clip.fade_out_frames || 0) * zoom);

      ctx.save();
      // Draw smooth envelope curve
      ctx.beginPath();
      ctx.moveTo(clipX, clipY + clipH - 7);
      if (fadeInW > 0) {
        ctx.quadraticCurveTo(clipX + fadeInW * 0.5, volY, clipX + fadeInW, volY);
      } else {
        ctx.lineTo(clipX, volY);
      }
      ctx.lineTo(clipX + clipW - fadeOutW, volY);
      if (fadeOutW > 0) {
        ctx.quadraticCurveTo(clipX + clipW - fadeOutW * 0.5, volY, clipX + clipW, clipY + clipH - 7);
      } else {
        ctx.lineTo(clipX + clipW, volY);
      }

      ctx.strokeStyle = isSelected ? '#38bdf8' : 'rgba(56, 189, 248, 0.7)';
      ctx.lineWidth = 1.5;
      ctx.stroke();

      // Envelope Shaded Area
      ctx.lineTo(clipX + clipW, clipY + clipH);
      ctx.lineTo(clipX, clipY + clipH);
      ctx.closePath();
      ctx.fillStyle = 'rgba(56, 189, 248, 0.08)';
      ctx.fill();

      // Fade Handles if Selected
      if (isSelected) {
        ctx.fillStyle = '#ffffff';
        ctx.strokeStyle = '#000000';
        ctx.lineWidth = 1;

        // Fade in handle dot
        ctx.beginPath();
        ctx.arc(clipX + fadeInW, volY, 4, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();

        // Fade out handle dot
        ctx.beginPath();
        ctx.arc(clipX + clipW - fadeOutW, volY, 4, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      }
      ctx.restore();
    }

    // Text Label Overlay
    ctx.save();
    const textStartX = trackType === 'video' ? clipX + clipH * 1.25 + 8 : clipX + 12;
    const maxTextW = Math.max(10, clipW - (textStartX - clipX) - 12);

    ctx.beginPath();
    ctx.rect(textStartX, clipY, maxTextW, clipH);
    ctx.clip();

    ctx.fillStyle = isSelected ? '#ffffff' : '#d1d5db';
    ctx.font = '600 11px Inter, sans-serif';
    ctx.textBaseline = 'middle';
    ctx.fillText(clip.name, textStartX, clipY + clipH / 2);
    ctx.restore();

    // Trim Handles (Left & Right grab strips)
    if (clipW > 20) {
      ctx.save();
      ctx.fillStyle = isSelected ? 'rgba(255, 255, 255, 0.4)' : 'rgba(255, 255, 255, 0.15)';
      ctx.fillRect(clipX + 2, clipY + 8, 2, clipH - 16);
      ctx.fillRect(clipX + clipW - 4, clipY + 8, 2, clipH - 16);
      ctx.restore();
    }
  }

  // --- Interaction Handlers ---

  function handleCanvasMouseDown(e: MouseEvent) {
    if (!tracksCanvasRef || !scrollContainerRef) return;
    const rect = tracksCanvasRef.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;

    if (mouseY <= RULER_HEIGHT) {
      dragMode = 'scrub';
      const frame = Math.max(0, mouseX / playback.zoomLevel);
      playback.startScrub(frame);
      window.addEventListener('mousemove', handleWindowMouseMove);
      window.addEventListener('mouseup', handleWindowMouseUp);
      return;
    }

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
    dragStartFadeIn = clip.fade_in_frames || 0;
    dragStartFadeOut = clip.fade_out_frames || 0;

    const clipPixelX = clip.start_in_timeline * playback.zoomLevel;
    const clipPixelW = clip.duration * playback.zoomLevel;

    // Check fade handle hits on audio tracks
    if (track.track_type === 'audio') {
      const laneY = RULER_HEIGHT + trackIndex * TRACK_HEIGHT;
      const clipH = TRACK_HEIGHT - 10;
      const clipY = laneY + 5;
      const vol = Math.max(0, Math.min(2, clip.volume ?? 1.0));
      const volY = clipY + clipH - (vol / 2.0) * (clipH - 14) - 7;
      const fadeInW = Math.min(clipPixelW / 2, (clip.fade_in_frames || 0) * playback.zoomLevel);
      const fadeOutW = Math.min(clipPixelW / 2, (clip.fade_out_frames || 0) * playback.zoomLevel);

      const hitInHandle = Math.hypot(mouseX - (clipPixelX + fadeInW), mouseY - volY) <= 12;
      const hitOutHandle = Math.hypot(mouseX - (clipPixelX + clipPixelW - fadeOutW), mouseY - volY) <= 12;

      if (hitInHandle) {
        dragMode = 'fade-in';
        window.addEventListener('mousemove', handleWindowMouseMove);
        window.addEventListener('mouseup', handleWindowMouseUp);
        return;
      } else if (hitOutHandle) {
        dragMode = 'fade-out';
        window.addEventListener('mousemove', handleWindowMouseMove);
        window.addEventListener('mouseup', handleWindowMouseUp);
        return;
      }
    }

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
      if (mouseY <= RULER_HEIGHT) {
        hoverCursor = 'ew-resize';
        hoverCutFrame = null;
        return;
      }

      const trackIndex = Math.floor((mouseY - RULER_HEIGHT) / TRACK_HEIGHT);
      const track = projectState.project.tracks[trackIndex];
      const hoverFrame = mouseX / playback.zoomLevel;

      if (!track) {
        hoverCursor = 'default';
        hoverCutFrame = null;
        return;
      }

      const clip = track.clips.find(
        (c) => hoverFrame >= c.start_in_timeline && hoverFrame <= c.start_in_timeline + c.duration
      );

      if (playback.activeTool === 'cut') {
        hoverCursor = 'crosshair';
        hoverCutFrame = clip ? Math.round(hoverFrame) : null;
        return;
      }

      if (clip) {
        const clipPixelX = clip.start_in_timeline * playback.zoomLevel;
        const clipPixelW = clip.duration * playback.zoomLevel;

        if (track.track_type === 'audio') {
          const laneY = RULER_HEIGHT + trackIndex * TRACK_HEIGHT;
          const clipH = TRACK_HEIGHT - 10;
          const clipY = laneY + 5;
          const vol = Math.max(0, Math.min(2, clip.volume ?? 1.0));
          const volY = clipY + clipH - (vol / 2.0) * (clipH - 14) - 7;
          const fadeInW = Math.min(clipPixelW / 2, (clip.fade_in_frames || 0) * playback.zoomLevel);
          const fadeOutW = Math.min(clipPixelW / 2, (clip.fade_out_frames || 0) * playback.zoomLevel);

          if (
            Math.hypot(mouseX - (clipPixelX + fadeInW), mouseY - volY) <= 8 ||
            Math.hypot(mouseX - (clipPixelX + clipPixelW - fadeOutW), mouseY - volY) <= 8
          ) {
            hoverCursor = 'ew-resize';
            hoverCutFrame = null;
            return;
          }
        }

        if (mouseX <= clipPixelX + TRIM_HANDLE_WIDTH || mouseX >= clipPixelX + clipPixelW - TRIM_HANDLE_WIDTH) {
          hoverCursor = 'ew-resize';
        } else {
          hoverCursor = 'grab';
        }
      } else {
        hoverCursor = 'default';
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

      const { snappedStart, snappedTo } = projectState.snapPosition(
        rawNewStart,
        dragStartClipDuration,
        playback.currentFrame,
        6 / playback.zoomLevel,
        activeDragClipId
      );
      activeSnapLine = snappedTo;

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
      playback.seek(snappedStart);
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
      playback.seek(snappedStart);
    } else if (dragMode === 'fade-in' && activeDragClipId) {
      const deltaX = e.clientX - dragStartMouseX;
      const deltaFrames = deltaX / playback.zoomLevel;
      const proposed = Math.max(0, Math.min(dragStartClipDuration / 2, Math.round(dragStartFadeIn + deltaFrames)));
      const found = projectState.findClipAndTrack(activeDragClipId);
      if (found) {
        found.clip.fade_in_frames = proposed;
        projectState.syncBackend();
      }
    } else if (dragMode === 'fade-out' && activeDragClipId) {
      const deltaX = dragStartMouseX - e.clientX;
      const deltaFrames = deltaX / playback.zoomLevel;
      const proposed = Math.max(0, Math.min(dragStartClipDuration / 2, Math.round(dragStartFadeOut + deltaFrames)));
      const found = projectState.findClipAndTrack(activeDragClipId);
      if (found) {
        found.clip.fade_out_frames = proposed;
        projectState.syncBackend();
      }
    }
  }

  function handleWindowMouseUp() {
    if (dragMode === 'scrub') {
      playback.endScrub();
    } else if ((dragMode === 'move' || dragMode === 'trim-in' || dragMode === 'trim-out') && activeDragClipId) {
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
        }
      }
    } else if ((dragMode === 'fade-in' || dragMode === 'fade-out') && activeDragClipId) {
      const found = projectState.findClipAndTrack(activeDragClipId);
      if (found) {
        const { clip } = found;
        const oldIn = dragStartFadeIn;
        const oldOut = dragStartFadeOut;
        const newIn = clip.fade_in_frames || 0;
        const newOut = clip.fade_out_frames || 0;
        if (oldIn !== newIn || oldOut !== newOut) {
          history.execute({
            id: `fade-${clip.id}-${Date.now()}`,
            description: `Adjust Fades for ${clip.name}`,
            execute: () => {
              clip.fade_in_frames = newIn;
              clip.fade_out_frames = newOut;
              projectState.syncBackend();
            },
            undo: () => {
              clip.fade_in_frames = oldIn;
              clip.fade_out_frames = oldOut;
              projectState.syncBackend();
            },
            redo: () => {
              clip.fade_in_frames = newIn;
              clip.fade_out_frames = newOut;
              projectState.syncBackend();
            },
          });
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
      e.preventDefault();
      const zoomFactor = e.deltaY < 0 ? 1.15 : 0.87;
      playback.setZoom(playback.zoomLevel * zoomFactor);
    }
  }

  function handleDragOver(e: DragEvent) {
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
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

      const ext = asset.file_name.toLowerCase().split('.').pop() || '';
      const isImage = ['png', 'jpg', 'jpeg', 'webp', 'gif', 'svg', 'bmp', 'avif', 'tiff'].includes(ext);
      const neededType = (asset.has_video || isImage) ? 'video' : 'audio';

      if (!targetTrack || targetTrack.track_type !== neededType) {
        targetTrack =
          projectState.project.tracks.find((t) => t.track_type === neededType && !t.locked) ||
          targetTrack;
      }

      if (!targetTrack || targetTrack.locked) return;

      const rawDropFrame = Math.max(0, mouseX / playback.zoomLevel);
      const clipDuration = asset.duration_frames || 150;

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
        fade_in_frames: 0,
        fade_out_frames: 0,
        volume_keyframes: [],
        transform: { x: 0, y: 0, scale_x: 1, scale_y: 1, rotation: 0, opacity: 1 },
        transition_in: null,
        transition_out: null,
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
      // Ignore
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

<div class="timeline-wrapper" bind:this={timelineWrapperRef}>
  <!-- Timeline Controls Header -->
  <div class="timeline-header-bar">
    <div class="left-controls">
      <!-- Tool Segmented Switch -->
      <div class="tool-segmented">
        <button 
          class="tool-btn" 
          class:active={playback.activeTool === 'select'}
          onclick={() => playback.setTool('select')} 
          title="Selection Tool (V)"
        >
          <MousePointer size={13} />
        </button>
        <button 
          class="tool-btn" 
          class:active={playback.activeTool === 'cut'}
          onclick={() => playback.setTool('cut')} 
          title="Razor Blade Tool (C)"
        >
          <Scissors size={13} />
        </button>
      </div>

      <!-- Snapping Toggle -->
      <button 
        class="icon-toggle-btn" 
        class:active={projectState.snappingEnabled}
        onclick={() => projectState.snappingEnabled = !projectState.snappingEnabled} 
        title="Magnet Snapping (N)"
      >
        <Magnet size={13} />
      </button>

      <!-- Delete Selected Clip -->
      <button 
        class="icon-toggle-btn" 
        onclick={() => projectState.deleteSelectedClip()} 
        title="Delete Selected Clip (Del)"
      >
        <Trash2 size={13} />
      </button>

      <div class="sep"></div>

      <!-- Add Track Buttons -->
      <button 
        class="add-track-pill" 
        onclick={() => projectState.addTrack('video')}
        title="Add Video Track"
      >
        <Film size={11} />
        <span>+ Video</span>
      </button>
      <button 
        class="add-track-pill" 
        onclick={() => projectState.addTrack('audio')}
        title="Add Audio Track"
      >
        <Music size={11} />
        <span>+ Audio</span>
      </button>
    </div>

    <div class="right-controls">
      <!-- Zoom Controls -->
      <div class="zoom-pill">
        <button class="zoom-btn" onclick={() => playback.setZoom(playback.zoomLevel - 0.5)} title="Zoom Out">
          <ZoomOut size={12} />
        </button>
        <input 
          type="range" 
          min="0.5" 
          max="10" 
          step="0.1" 
          bind:value={playback.zoomLevel} 
          class="zoom-slider"
        />
        <button class="zoom-btn" onclick={() => playback.setZoom(playback.zoomLevel + 0.5)} title="Zoom In">
          <ZoomIn size={12} />
        </button>
      </div>
    </div>
  </div>

  <!-- Timeline Body: Track Headers + Tracks Canvas Scroll Area -->
  <div class="timeline-body">
    <!-- Left Track Headers Column -->
    <div class="track-headers" style="transform: translateY({-scrollTop}px);">
      <div class="ruler-spacer">
        <span class="spacer-label">TRACKS</span>
      </div>

      {#each projectState.project.tracks as track (track.id)}
        <div
          class="track-header-item"
          class:selected={projectState.selectedTrackId === track.id}
          onclick={() => projectState.selectTrack(track.id)}
          role="presentation"
        >
          <!-- Track Label -->
          <div class="track-label-box">
            <span class="track-badge" class:video={track.track_type === 'video'} class:audio={track.track_type === 'audio'}>
              {track.track_type === 'video' ? `V${track.index + 1}` : `A${track.index + 1}`}
            </span>
            <span class="track-name-text" title={track.name}>
              {track.name}
            </span>
          </div>

          <!-- Track Actions -->
          <div class="track-action-buttons">
            <button
              class="track-action-btn"
              class:active={track.muted}
              onclick={(e) => { e.stopPropagation(); projectState.toggleTrackMute(track.id); }}
              title={track.muted ? "Unmute Track (M)" : "Mute Track (M)"}
            >
              {#if track.muted}
                <VolumeX size={12} color="#f87171" />
              {:else}
                <Volume2 size={12} />
              {/if}
            </button>

            <button
              class="track-action-btn"
              class:active={track.locked}
              onclick={(e) => { e.stopPropagation(); projectState.toggleTrackLock(track.id); }}
              title={track.locked ? "Unlock Track (L)" : "Lock Track (L)"}
            >
              {#if track.locked}
                <Lock size={12} color="#fbbf24" />
              {:else}
                <Unlock size={12} />
              {/if}
            </button>

            {#if projectState.project.tracks.length > 1}
              <button
                class="track-action-btn delete-btn"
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
  .timeline-wrapper {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
    background: var(--bg-panel);
    border-radius: var(--radius-xl);
    overflow: hidden;
    user-select: none;
  }

  .timeline-header-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 40px;
    padding: 0 14px;
    background: var(--bg-panel);
    z-index: 20;
    flex-shrink: 0;
  }

  .left-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .tool-segmented {
    display: flex;
    background: var(--bg-surface);
    border-radius: var(--radius-full);
    padding: 2px;
  }

  .tool-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 22px;
    border-radius: var(--radius-full);
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .tool-btn:hover {
    color: var(--text-primary);
  }

  .tool-btn.active {
    color: var(--text-primary);
    background: var(--bg-surface-active);
  }

  .icon-toggle-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: var(--radius-full);
    background: var(--bg-surface);
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .icon-toggle-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .icon-toggle-btn.active {
    color: var(--text-primary);
    background: var(--bg-surface-active);
  }

  .sep {
    width: 1px;
    height: 14px;
    background: var(--border-medium);
    margin: 0 2px;
  }

  .add-track-pill {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px;
    background: var(--bg-surface);
    border: none;
    border-radius: var(--radius-full);
    color: var(--text-muted);
    font-size: 10px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .add-track-pill:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .right-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .zoom-pill {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    background: var(--bg-surface);
    border-radius: var(--radius-full);
  }

  .zoom-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
  }

  .zoom-btn:hover {
    color: var(--text-primary);
  }

  .zoom-slider {
    width: 60px;
    height: 3px;
    accent-color: #ffffff;
    cursor: pointer;
  }

  /* Timeline Body */
  .timeline-body {
    flex: 1;
    display: flex;
    overflow: hidden;
    position: relative;
  }

  .track-headers {
    width: 150px;
    background: var(--bg-canvas);
    display: flex;
    flex-direction: column;
    z-index: 10;
    flex-shrink: 0;
  }

  .ruler-spacer {
    height: 32px;
    background: var(--bg-canvas);
    display: flex;
    align-items: center;
    padding: 0 12px;
  }

  .spacer-label {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }

  .track-header-item {
    height: 54px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 10px;
    background: var(--bg-canvas);
    cursor: pointer;
    transition: background 0.15s ease;
  }

  .track-header-item:hover {
    background: var(--bg-surface);
  }

  .track-label-box {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .track-badge {
    font-size: 9px;
    font-family: var(--font-mono);
    font-weight: 700;
    padding: 1px 4px;
    border-radius: var(--radius-xs);
    background: var(--bg-surface);
    color: var(--text-muted);
  }

  .track-name-text {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 55px;
  }

  .track-action-buttons {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .track-action-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border-radius: var(--radius-xs);
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .track-action-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .track-action-btn.active {
    color: var(--text-primary);
  }

  .delete-btn:hover {
    color: #ef4444;
  }

  .canvas-scroll-container {
    flex: 1;
    overflow-x: auto;
    overflow-y: auto;
    position: relative;
    background: #0a0b0e;
  }

  .tracks-canvas {
    display: block;
  }
</style>
