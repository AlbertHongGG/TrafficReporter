import { describe, expect, it } from 'vitest';
import { buildResolutionOptions, normalizeResolutionCap } from './resolutionOptions';

describe('resolutionOptions', () => {
  it('only offers resolution tiers strictly lower than source height', () => {
    const opts1080 = buildResolutionOptions(1920, 1080);
    expect(opts1080.map((o) => o.value)).toEqual(['original', 'p720', 'p480']);
    expect(opts1080[0]?.label).toBe('Original (1920×1080)');
    expect(opts1080[1]?.label).toBe('720p (1280×720)');

    const opts360 = buildResolutionOptions(640, 360);
    expect(opts360.map((o) => o.value)).toEqual(['original']);

    const opts4k = buildResolutionOptions(3840, 2160);
    expect(opts4k.map((o) => o.value)).toEqual(['original', 'p1440', 'p1080', 'p720', 'p480']);
  });

  it('normalizes invalid higher resolution caps back to original', () => {
    expect(normalizeResolutionCap('p1080', 1280, 720)).toBe('original');
    expect(normalizeResolutionCap('p720', 1920, 1080)).toBe('p720');
  });
});
