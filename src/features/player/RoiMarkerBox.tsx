import React from 'react';
import styles from './Player.module.css';

interface RoiMarkerBoxProps {
  style: React.CSSProperties;
  onMoveStart: React.PointerEventHandler<HTMLDivElement>;
  onResizeStart: React.PointerEventHandler<HTMLButtonElement>;
}

export const RoiMarkerBox: React.FC<RoiMarkerBoxProps> = ({
  style,
  onMoveStart,
  onResizeStart,
}) => {
  return (
    <div className={styles.previewMarker} style={style} onPointerDown={onMoveStart}>
      <button
        type="button"
        className={styles.previewMarkerResize}
        onPointerDown={onResizeStart}
        aria-label="Resize marker"
      />
    </div>
  );
};
