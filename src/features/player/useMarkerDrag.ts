import { useCallback, useEffect, useState } from 'react';
import type { MediaFile, RoiMarker } from '../../bindings/tauri';
import { useMediaStore } from '../../stores/useMediaStore';
import { clamp } from '../timeline/timelineMath';
import type { PreviewViewport } from './useVideoPlayback';

export interface NormalizedRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

type DragState =
  | {
      type: 'move';
      markerId: string;
      pointerId: number;
      startX: number;
      startY: number;
      origin: NormalizedRect;
    }
  | {
      type: 'resize';
      markerId: string;
      pointerId: number;
      startX: number;
      startY: number;
      origin: NormalizedRect;
    };

function toNormalizedRect(marker: RoiMarker): NormalizedRect {
  return {
    x: marker.x ?? 0.32,
    y: marker.y ?? 0.32,
    width: marker.width ?? 0.28,
    height: marker.height ?? 0.28,
  };
}

export function useMarkerDrag(activeFile: MediaFile | null, viewport: PreviewViewport) {
  const addMarker = useMediaStore((s) => s.addMarker);
  const updateMarker = useMediaStore((s) => s.updateMarker);
  const removeMarker = useMediaStore((s) => s.removeMarker);
  const clearMarkers = useMediaStore((s) => s.clearMarkers);
  const selectedMarkerId = useMediaStore((s) => s.selectedMarkerId);
  const setSelectedMarkerId = useMediaStore((s) => s.setSelectedMarkerId);

  const [drag, setDrag] = useState<DragState | null>(null);
  const [draftRect, setDraftRect] = useState<NormalizedRect | null>(null);

  useEffect(() => {
    if (!drag || viewport.width <= 0 || viewport.height <= 0) return;

    const handleMove = (event: PointerEvent) => {
      if (event.pointerId !== drag.pointerId) return;
      const dx = (event.clientX - drag.startX) / viewport.width;
      const dy = (event.clientY - drag.startY) / viewport.height;

      if (drag.type === 'move') {
        setDraftRect({
          ...drag.origin,
          x: clamp(drag.origin.x + dx, 0, 1 - drag.origin.width),
          y: clamp(drag.origin.y + dy, 0, 1 - drag.origin.height),
        });
      } else {
        setDraftRect({
          ...drag.origin,
          width: clamp(drag.origin.width + dx, 0.04, 1 - drag.origin.x),
          height: clamp(drag.origin.height + dy, 0.04, 1 - drag.origin.y),
        });
      }
    };

    const handleUp = (event: PointerEvent) => {
      if (event.pointerId !== drag.pointerId) return;
      const markerId = drag.markerId;
      setDrag(null);
      setDraftRect((current) => {
        if (current) void updateMarker(markerId, current);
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
  }, [drag, updateMarker, viewport.height, viewport.width]);

  const handleAddMarker = useCallback(() => {
    if (!activeFile) return;
    void addMarker(null);
  }, [activeFile, addMarker]);

  const handleRemoveMarker = useCallback(
    (markerId: string) => {
      void removeMarker(markerId);
    },
    [removeMarker],
  );

  const handleClearMarkers = useCallback(() => {
    if (!activeFile || activeFile.markers.length === 0) return;
    void clearMarkers();
  }, [activeFile, clearMarkers]);

  const startMove = useCallback(
    (event: React.PointerEvent<HTMLDivElement>, marker: RoiMarker) => {
      if (event.button !== 0) return;
      event.preventDefault();
      event.stopPropagation();
      const origin = toNormalizedRect(marker);
      setSelectedMarkerId(marker.id);
      setDraftRect(origin);
      setDrag({
        type: 'move',
        markerId: marker.id,
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        origin,
      });
    },
    [setSelectedMarkerId],
  );

  const startResize = useCallback(
    (event: React.PointerEvent<HTMLButtonElement>, marker: RoiMarker) => {
      if (event.button !== 0) return;
      event.preventDefault();
      event.stopPropagation();
      const origin = toNormalizedRect(marker);
      setSelectedMarkerId(marker.id);
      setDraftRect(origin);
      setDrag({
        type: 'resize',
        markerId: marker.id,
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        origin,
      });
    },
    [setSelectedMarkerId],
  );

  const markers = activeFile?.markers ?? [];
  const positionedMarkers =
    viewport.width > 0
      ? markers.map((marker, index) => {
          const isDragging = drag?.markerId === marker.id;
          const rect = isDragging && draftRect ? draftRect : toNormalizedRect(marker);
          return {
            marker,
            index: index + 1,
            selected: selectedMarkerId === marker.id,
            dragging: isDragging,
            style: {
              left: `${viewport.left + rect.x * viewport.width}px`,
              top: `${viewport.top + rect.y * viewport.height}px`,
              width: `${rect.width * viewport.width}px`,
              height: `${rect.height * viewport.height}px`,
            } satisfies React.CSSProperties,
          };
        })
      : [];

  return {
    positionedMarkers,
    markerCount: markers.length,
    handleAddMarker,
    handleRemoveMarker,
    handleClearMarkers,
    startMove,
    startResize,
  };
}
