/**
 * Convert frame number to SMPTE Timecode string (HH:MM:SS:FF)
 */
export function framesToTimecode(frames: number, fps: number = 30): string {
  const totalSeconds = Math.floor(frames / fps);
  const remainingFrames = Math.floor(frames % fps);
  
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  
  const pad = (n: number) => n.toString().padStart(2, '0');
  return `${pad(hours)}:${pad(minutes)}:${pad(seconds)}:${pad(remainingFrames)}`;
}

/**
 * Convert seconds to SMPTE Timecode string (HH:MM:SS)
 */
export function secondsToDuration(seconds: number): string {
  const mins = Math.floor(seconds / 60);
  const secs = Math.floor(seconds % 60);
  const pad = (n: number) => n.toString().padStart(2, '0');
  return `${pad(mins)}:${pad(secs)}`;
}

/**
 * Convert SMPTE Timecode string to frame count
 */
export function timecodeToFrames(timecode: string, fps: number = 30): number {
  const parts = timecode.split(':').map(Number);
  if (parts.length === 4) {
    const [h, m, s, f] = parts;
    return (h * 3600 + m * 60 + s) * fps + f;
  }
  return 0;
}
