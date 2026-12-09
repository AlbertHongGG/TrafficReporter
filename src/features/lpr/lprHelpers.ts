import type { LprNormalizedBox, MediaFile } from '../../bindings/tauri';
import { resolveActiveClipAtTime } from '../timeline/timelineMath';

export function resolveCurrentSourceMs(file: MediaFile | null, timelineMs: number): number | null {
  if (!file) return null;
  const resolved = resolveActiveClipAtTime(file.clips, timelineMs);
  return resolved ? Math.max(0, Math.round(resolved.sourceTimeMs)) : null;
}

export function formatShortTime(ms: number): string {
  const safeMs = Math.max(0, Math.round(ms));
  const totalTenths = Math.floor(safeMs / 100);
  const tenths = totalTenths % 10;
  const totalSeconds = Math.floor(totalTenths / 10);
  const seconds = totalSeconds % 60;
  const minutes = Math.floor(totalSeconds / 60);
  return `${minutes}:${String(seconds).padStart(2, '0')}.${tenths}`;
}

export function formatRangeSummary(startMs: number | null, endMs: number | null): string {
  if (startMs === null && endMs === null) return '--';
  if (startMs !== null && endMs === null) return `${formatShortTime(startMs)} – --`;
  if (startMs === null && endMs !== null) return `-- – ${formatShortTime(endMs)}`;
  return `${formatShortTime(startMs ?? 0)} – ${formatShortTime(endMs ?? 0)}`;
}

export function resolveSelectedClipRange(file: MediaFile | null): { startMs: number; endMs: number } | null {
  if (!file || file.clips.length === 0) return null;
  const selectedId = file.selectedClipIds[0];
  const clip =
    (selectedId ? file.clips.find((c) => c.id === selectedId) : undefined) ?? file.clips[0];
  if (!clip) return null;
  const startMs = Math.max(0, clip.inPointMs);
  const endMs = Math.max(startMs + 100, clip.outPointMs);
  return { startMs, endMs };
}

export interface SafeBox {
  x: number;
  y: number;
  width: number;
  height: number;
}

export function toSafeBox(box: LprNormalizedBox): SafeBox {
  return {
    x: box.x ?? 0,
    y: box.y ?? 0,
    width: box.width ?? 0,
    height: box.height ?? 0,
  };
}
