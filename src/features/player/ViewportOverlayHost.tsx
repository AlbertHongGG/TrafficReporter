import React from 'react';
import { RoiMarkerBox } from './RoiMarkerBox';
import styles from './Player.module.css';

interface ViewportOverlayHostProps {
  markerStyle: React.CSSProperties | undefined;
  onMarkerMoveStart: React.PointerEventHandler<HTMLDivElement>;
  onMarkerResizeStart: React.PointerEventHandler<HTMLButtonElement>;
}

export const ViewportOverlayHost: React.FC<ViewportOverlayHostProps> = ({
  markerStyle,
  onMarkerMoveStart,
  onMarkerResizeStart,
}) => {
  return (
    <div className={styles.previewOverlayLayer}>
      {/* Future LPR tracking overlay boxes will mount inside this layer */}
      {markerStyle && (
        <RoiMarkerBox
          style={markerStyle}
          onMoveStart={onMarkerMoveStart}
          onResizeStart={onMarkerResizeStart}
        />
      )}
    </div>
  );
};
