export interface PreviewViewport {
  left: number;
  top: number;
  width: number;
  height: number;
}

export const EMPTY_VIEWPORT: PreviewViewport = { left: 0, top: 0, width: 0, height: 0 };

export function computeContainedViewport(
  containerWidth: number,
  containerHeight: number,
  mediaWidth: number,
  mediaHeight: number,
): PreviewViewport {
  if (containerWidth <= 0 || containerHeight <= 0 || mediaWidth <= 0 || mediaHeight <= 0) {
    return EMPTY_VIEWPORT;
  }
  const containerRatio = containerWidth / containerHeight;
  const mediaRatio = mediaWidth / mediaHeight;
  if (mediaRatio > containerRatio) {
    const width = containerWidth;
    const height = width / mediaRatio;
    return { left: 0, top: (containerHeight - height) / 2, width, height };
  }
  const height = containerHeight;
  const width = height * mediaRatio;
  return { left: (containerWidth - width) / 2, top: 0, width, height };
}
