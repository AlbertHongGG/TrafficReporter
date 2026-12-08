import { describe, expect, it } from 'vitest';
import { formatRangeSummary, formatShortTime, toSafeBox } from './lprHelpers';

describe('lprHelpers', () => {
  it('formats short timestamps in minutes:seconds.tenths', () => {
    expect(formatShortTime(0)).toBe('0:00.0');
    expect(formatShortTime(8450)).toBe('0:08.4');
    expect(formatShortTime(65100)).toBe('1:05.1');
  });

  it('formats range summaries cleanly', () => {
    expect(formatRangeSummary(null, null)).toBe('--');
    expect(formatRangeSummary(8000, null)).toBe('0:08.0 – --');
    expect(formatRangeSummary(8000, 14500)).toBe('0:08.0 – 0:14.5');
  });

  it('normalizes nullable Specta boxes safely', () => {
    expect(toSafeBox({ x: null, y: 0.2, width: null, height: 0.4 })).toEqual({
      x: 0,
      y: 0.2,
      width: 0,
      height: 0.4,
    });
  });
});
