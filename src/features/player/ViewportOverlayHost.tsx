import React from 'react';
import type { RoiMarker } from '../../bindings/tauri';
import { RoiMarkerBox } from './RoiMarkerBox';
import styles from './Player.module.css';

export interface PositionedMarker {
  marker: RoiMarker;
  index: number;
  selected: boolean;
  dragging: boolean;
  style: React.CSSProperties;
}

interface ViewportOverlayHostProps {
  positionedMarkers: PositionedMarker[];
  onMarkerMoveStart: (event: React.PointerEvent<HTMLDivElement>, marker: RoiMarker) => void;
  onMarkerResizeStart: (event: React.PointerEvent<HTMLButtonElement>, marker: RoiMarker) => void;
  onMarkerRemove: (markerId: string) => void;
}

export const ViewportOverlayHost: React.FC<ViewportOverlayHostProps> = ({
  positionedMarkers,
  onMarkerMoveStart,
  onMarkerResizeStart,
  onMarkerRemove,
}) => {
  return (
    <div className={styles.previewOverlayLayer}>
      {/* Future LPR tracking overlay boxes will mount inside this layer */}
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
