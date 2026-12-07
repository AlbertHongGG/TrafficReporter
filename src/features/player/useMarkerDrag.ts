import { useCallback, useEffect, useState } from 'react';
import type { MarkerRect, MediaFile } from '../../bindings/tauri';
import { useMediaStore } from '../../stores/useMediaStore';
import { clamp } from '../timeline/timelineMath';
import type { PreviewViewport } from './useVideoPlayback';

type NormalizedRect = { x: number; y: number; width: number; height: number };

type DragMode =
  | { type: 'move'; pointerId: number; startX: number; startY: number; origin: NormalizedRect }
  | { type: 'resize'; pointerId: number; startX: number; startY: number; origin: NormalizedRect };

const DEFAULT_MARKER: NormalizedRect = { x: 0.35, y: 0.35, width: 0.3, height: 0.3 };

function normalizeMarker(rect: MarkerRect | null | undefined): NormalizedRect | null {
  if (!rect) return null;
  return {
    x: rect.x ?? 0.35,
    y: rect.y ?? 0.35,
    width: rect.width ?? 0.3,
    height: rect.height ?? 0.3,
  };
}

export function useMarkerDrag(activeFile: MediaFile | null, viewport: PreviewViewport) {
  const setMarker = useMediaStore((s) => s.setMarker);
  const [drag, setDrag] = useState<DragMode | null>(null);
  const [draftMarker, setDraftMarker] = useState<NormalizedRect | null>(null);

  const markerRect = normalizeMarker(activeFile?.markerRect);
  const displayedMarker = draftMarker ?? markerRect;

  useEffect(() => {
    if (!drag || viewport.width <= 0 || viewport.height <= 0) return;

    const handleMove = (event: PointerEvent) => {
      if (event.pointerId !== drag.pointerId) return;
      const dx = (event.clientX - drag.startX) / viewport.width;
      const dy = (event.clientY - drag.startY) / viewport.height;

      if (drag.type === 'move') {
        setDraftMarker({
          ...drag.origin,
          x: clamp(drag.origin.x + dx, 0, 1 - drag.origin.width),
          y: clamp(drag.origin.y + dy, 0, 1 - drag.origin.height),
        });
      } else {
        setDraftMarker({
          ...drag.origin,
          width: clamp(drag.origin.width + dx, 0.04, 1 - drag.origin.x),
          height: clamp(drag.origin.height + dy, 0.04, 1 - drag.origin.y),
        });
      }
    };

    const handleUp = (event: PointerEvent) => {
      if (event.pointerId !== drag.pointerId) return;
      setDrag(null);
      setDraftMarker((current) => {
        if (current) void setMarker(current);
        return null;
      });
    };

    window.addEventListener('pointermove', handleMove);
    window.addEventListener('pointerup', handleUp);
    window.addEventListener('pointercancel', handleUp);
    return () => {
      window.removeEventListener('pointermove', handleMove);
      window.removeEventListener('pointerup', handleUp);
      window.removeEventListener('pointercancel', handleUp);
    };
  }, [drag, setMarker, viewport.height, viewport.width]);

  const handleCreateMarker = useCallback(() => {
    if (!activeFile) return;
    if (!activeFile.markerRect) {
      void setMarker(DEFAULT_MARKER);
    }
  }, [activeFile, setMarker]);

  const handleClearMarker = useCallback(() => {
    if (!activeFile?.markerRect) return;
    void setMarker(null);
  }, [activeFile?.markerRect, setMarker]);

  const handleMoveStart = useCallback(
    (event: React.PointerEvent<HTMLDivElement>) => {
      if (event.button !== 0 || !markerRect) return;
      event.preventDefault();
      event.stopPropagation();
      setDraftMarker(markerRect);
      setDrag({
        type: 'move',
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        origin: markerRect,
      });
    },
    [markerRect],
  );

  const handleResizeStart = useCallback(
    (event: React.PointerEvent<HTMLButtonElement>) => {
      if (event.button !== 0 || !markerRect) return;
      event.preventDefault();
      event.stopPropagation();
      setDraftMarker(markerRect);
      setDrag({
        type: 'resize',
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        origin: markerRect,
      });
    },
    [markerRect],
  );

  const markerStyle: React.CSSProperties | undefined =
    displayedMarker && viewport.width > 0
      ? {
          left: `${viewport.left + displayedMarker.x * viewport.width}px`,
          top: `${viewport.top + displayedMarker.y * viewport.height}px`,
          width: `${displayedMarker.width * viewport.width}px`,
          height: `${displayedMarker.height * viewport.height}px`,
        }
      : undefined;

  return {
    markerStyle,
    hasMarker: Boolean(activeFile?.markerRect),
    handleCreateMarker,
    handleClearMarker,
    handleMoveStart,
    handleResizeStart,
  };
}
