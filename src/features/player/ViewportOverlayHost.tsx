import React from 'react';
import type { RoiMarker, TimelineClip } from '../../bindings/tauri';
import { LprPreviewOverlayLayer } from '../lpr/LprPreviewOverlayLayer';
import { RoiMarkerBox } from './RoiMarkerBox';
import type { PreviewViewport } from './useVideoPlayback';
import styles from './Player.module.css';

export interface PositionedMarker {
  marker: RoiMarker;
  index: number;
  selected: boolean;
  dragging: boolean;
  style: React.CSSProperties;
}

interface ViewportOverlayHostProps {
  fileId: string;
  clips: readonly TimelineClip[];
  viewport: PreviewViewport;
  positionedMarkers: PositionedMarker[];
  onMarkerMoveStart: (event: React.PointerEvent<HTMLDivElement>, marker: RoiMarker) => void;
  onMarkerResizeStart: (event: React.PointerEvent<HTMLButtonElement>, marker: RoiMarker) => void;
  onMarkerRemove: (markerId: string) => void;
}

export const ViewportOverlayHost: React.FC<ViewportOverlayHostProps> = ({
  fileId,
  clips,
  viewport,
  positionedMarkers,
  onMarkerMoveStart,
  onMarkerResizeStart,
  onMarkerRemove,
}) => {
  return (
    <div className={styles.previewOverlayLayer}>
      <LprPreviewOverlayLayer fileId={fileId} clips={clips} viewport={viewport} />
      {positionedMarkers.map(({ marker, index, selected, dragging, style }) => (
        <RoiMarkerBox
          key={marker.id}
          index={index}
          selected={selected}
          dragging={dragging}
          style={style}
          onMoveStart={(e) => onMarkerMoveStart(e, marker)}
          onResizeStart={(e) => onMarkerResizeStart(e, marker)}
          onRemove={() => onMarkerRemove(marker.id)}
        />
      ))}
    </div>
  );
};
