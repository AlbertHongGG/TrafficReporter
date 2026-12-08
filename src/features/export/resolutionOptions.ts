import type { ResolutionCap } from '../../bindings/tauri';
import type { SelectOption } from '../../components/ui/Select';

const RESOLUTION_TIERS: ReadonlyArray<{ value: Exclude<ResolutionCap, 'original'>; label: string; height: number }> = [
  { value: 'p2160', label: '2160p', height: 2160 },
  { value: 'p1440', label: '1440p', height: 1440 },
  { value: 'p1080', label: '1080p', height: 1080 },
  { value: 'p720', label: '720p', height: 720 },
  { value: 'p480', label: '480p', height: 480 },
];

function evenDim(value: number): number {
  const rounded = Math.max(2, Math.round(value));
  return rounded % 2 === 0 ? rounded : rounded - 1;
}

export function buildResolutionOptions(
  sourceWidth: number,
  sourceHeight: number,
): SelectOption<ResolutionCap>[] {
  if (sourceWidth <= 0 || sourceHeight <= 0) {
    return [{ value: 'original', label: 'Original' }];
  }

  const w = evenDim(sourceWidth);
  const h = evenDim(sourceHeight);
  const options: SelectOption<ResolutionCap>[] = [
    { value: 'original', label: `Original (${w}×${h})` },
  ];

  for (const tier of RESOLUTION_TIERS) {
    if (h <= tier.height) continue;
    const scaledW = evenDim((w * tier.height) / h);
    options.push({
      value: tier.value,
      label: `${tier.label} (${scaledW}×${tier.height})`,
    });
  }

  return options;
}

export function normalizeResolutionCap(
  current: ResolutionCap,
  sourceWidth: number,
  sourceHeight: number,
): ResolutionCap {
  const valid = buildResolutionOptions(sourceWidth, sourceHeight);
  return valid.some((opt) => opt.value === current) ? current : 'original';
}
