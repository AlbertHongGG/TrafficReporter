import type { TimelineClip } from '../../bindings/tauri';

export const MIN_ZOOM = 5;
export const MAX_ZOOM = 4000;
export const DEFAULT_ZOOM = 60;
export const MIN_CLIP_DURATION_MS = 100;
export const TIMELINE_LABEL_WIDTH_PX = 120;

const RULER_STEP_CANDIDATES_MS = [
  5, 10, 25, 50, 100, 250, 500, 1000, 2000, 5000, 10000, 15000, 30000, 60000, 120000, 300000,
];

export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

export function msToPx(ms: number, zoom: number): number {
  return (ms / 1000) * zoom;
}

export function pxToMs(px: number, zoom: number): number {
  if (zoom <= 0) return 0;
  return (px / zoom) * 1000;
}

export function clipDurationMs(clip: Pick<TimelineClip, 'inPointMs' | 'outPointMs'>): number {
  return Math.max(0, clip.outPointMs - clip.inPointMs);
}

export function getTimelineDurationMs(clips: readonly TimelineClip[]): number {
  let maxEnd = 0;
  for (const clip of clips) {
    const end = clip.startMs + clipDurationMs(clip);
    if (end > maxEnd) maxEnd = end;
  }
  return maxEnd;
}

export function rulerStepForZoom(zoom: number): number {
  return (
    RULER_STEP_CANDIDATES_MS.find((stepMs) => msToPx(stepMs, zoom) >= 92) ??
    RULER_STEP_CANDIDATES_MS[RULER_STEP_CANDIDATES_MS.length - 1] ??
    1000
  );
}

export function formatTransportTime(ms: number): string {
  const safeMs = Math.max(0, Math.floor(ms));
  const totalSeconds = Math.floor(safeMs / 1000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${String(seconds).padStart(2, '0')}`;
}

export function formatPreciseTime(ms: number): string {
  const safeMs = Math.max(0, Math.round(ms));
  const totalSeconds = Math.floor(safeMs / 1000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  const millis = safeMs % 1000;
  return `${minutes}:${String(seconds).padStart(2, '0')}.${String(millis).padStart(3, '0')}`;
}

export function formatRulerLabel(ms: number, stepMs = 1000): string {
  const safeMs = Math.max(0, Math.round(ms));
  if (stepMs < 1000) {
    return formatPreciseTime(safeMs);
  }
  return formatTransportTime(safeMs);
}

export function formatStepUnit(stepMs: number): string {
  const safe = Math.max(1, Math.round(stepMs));
  if (safe < 1000) {
    return `${safe}ms`;
  }
  if (safe < 60_000) {
    const secs = safe / 1000;
    return Number.isInteger(secs) ? `${secs}s` : `${secs.toFixed(1)}s`;
  }
  const mins = safe / 60_000;
  return Number.isInteger(mins) ? `${mins}m` : `${mins.toFixed(1)}m`;
}

export function resolveActiveClipAtTime(
  clips: readonly TimelineClip[],
  playheadMs: number,
): { clip: TimelineClip; sourceTimeMs: number } | null {
  for (const clip of clips) {
    const duration = clipDurationMs(clip);
    const endMs = clip.startMs + duration;
    if (playheadMs >= clip.startMs && playheadMs <= endMs) {
      return {
        clip,
        sourceTimeMs: clip.inPointMs + (playheadMs - clip.startMs),
      };
    }
  }
  return null;
}

export function sourceToTimelineMs(
  clips: readonly TimelineClip[],
  sourceMs: number,
): number | null {
  for (const clip of clips) {
    if (sourceMs >= clip.inPointMs && sourceMs <= clip.outPointMs) {
      return clip.startMs + (sourceMs - clip.inPointMs);
    }
  }
  return null;
}
