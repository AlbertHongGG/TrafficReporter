import { describe, expect, it } from 'vitest';
import {
  clipDurationMs,
  formatPreciseTime,
  formatRulerLabel,
  formatStepUnit,
  formatTransportTime,
  getTimelineDurationMs,
  msToPx,
  pxToMs,
  resolveActiveClipAtTime,
  sourceToTimelineMs,
} from './timelineMath';

describe('timelineMath', () => {
  it('converts between ms and px accurately', () => {
    expect(msToPx(2000, 60)).toBe(120);
    expect(pxToMs(120, 60)).toBe(2000);
    expect(pxToMs(120, 0)).toBe(0);
  });

  it('formats transport time, precise ms time, and ruler labels', () => {
    expect(formatTransportTime(0)).toBe('0:00');
    expect(formatTransportTime(65_000)).toBe('1:05');
    expect(formatPreciseTime(0)).toBe('0:00.000');
    expect(formatPreciseTime(9_420)).toBe('0:09.420');
    expect(formatRulerLabel(9_250, 250)).toBe('0:09.250');
    expect(formatRulerLabel(1000, 1000)).toBe('0:01');
    expect(formatStepUnit(250)).toBe('250ms');
    expect(formatStepUnit(15_000)).toBe('15s');
    expect(formatStepUnit(60_000)).toBe('1m');
  });

  it('resolves active clip and timeline duration', () => {
    const clips = [
      { id: 'c1', startMs: 0, inPointMs: 0, outPointMs: 3000, muted: false },
      { id: 'c2', startMs: 4000, inPointMs: 1000, outPointMs: 5000, muted: true },
    ];
    expect(clipDurationMs(clips[1]!)).toBe(4000);
    expect(getTimelineDurationMs(clips)).toBe(8000);
    expect(resolveActiveClipAtTime(clips, 5500)).toEqual({
      clip: clips[1],
      sourceTimeMs: 2500,
    });
    expect(resolveActiveClipAtTime(clips, 3500)).toBeNull();
    expect(sourceToTimelineMs(clips, 4200)).toBe(7200);
    expect(sourceToTimelineMs(clips, 9000)).toBeNull();
  });
});
