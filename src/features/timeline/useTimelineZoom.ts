import { useCallback, useEffect, useLayoutEffect, useRef } from 'react';
import { clamp, MAX_ZOOM, MIN_ZOOM, msToPx, pxToMs, TIMELINE_LABEL_WIDTH_PX } from './timelineMath';

interface UseTimelineZoomOptions {
  scrollRef: React.RefObject<HTMLDivElement | null>;
  activeFileId: string | null;
  currentZoom: number;
  visibleWidthPx: number;
  timelineWidthPx: number;
  onChangeZoom: (nextZoom: number) => void;
  onScrollChanged: (scrollLeft: number) => void;
}

export function useTimelineZoom({
  scrollRef,
  activeFileId,
  currentZoom,
  visibleWidthPx,
  timelineWidthPx,
  onChangeZoom,
  onScrollChanged,
}: UseTimelineZoomOptions) {
  const zoomRef = useRef(currentZoom);
  const pendingAnchorRef = useRef<{ anchorMs: number; viewportX: number } | null>(null);

  useEffect(() => {
    zoomRef.current = currentZoom;
  }, [currentZoom]);

  const handleWheelZoom = useCallback(
    (event: WheelEvent) => {
      if (!event.ctrlKey || !activeFileId) return;
      const scroller = scrollRef.current;
      if (!scroller) return;

      event.preventDefault();
      const bounds = scroller.getBoundingClientRect();
      const cursorX = clamp(event.clientX - bounds.left - TIMELINE_LABEL_WIDTH_PX, 0, visibleWidthPx);
      const current = zoomRef.current;
      const anchorMs = pxToMs(Math.max(0, scroller.scrollLeft + cursorX), current);
      const nextZoom = clamp(current * Math.exp(-event.deltaY * 0.0015), MIN_ZOOM, MAX_ZOOM);

      if (Math.abs(nextZoom - current) < 0.001) return;
      zoomRef.current = nextZoom;
      pendingAnchorRef.current = { anchorMs, viewportX: cursorX };
      onChangeZoom(nextZoom);
    },
    [activeFileId, onChangeZoom, scrollRef, visibleWidthPx],
  );

  useEffect(() => {
    const scroller = scrollRef.current;
    if (!scroller) return;
    scroller.addEventListener('wheel', handleWheelZoom, { passive: false });
    return () => scroller.removeEventListener('wheel', handleWheelZoom);
  }, [handleWheelZoom, scrollRef]);

  useLayoutEffect(() => {
    const pending = pendingAnchorRef.current;
    const scroller = scrollRef.current;
    if (!pending || !scroller) return;
    scroller.scrollLeft = Math.max(0, msToPx(pending.anchorMs, currentZoom) - pending.viewportX);
    onScrollChanged(scroller.scrollLeft);
    pendingAnchorRef.current = null;
  }, [currentZoom, onScrollChanged, scrollRef, timelineWidthPx]);

  return zoomRef;
}
