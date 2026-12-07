import React from 'react';
import { X } from 'lucide-react';
import styles from './Player.module.css';

interface RoiMarkerBoxProps {
  index: number;
  selected: boolean;
  dragging: boolean;
  style: React.CSSProperties;
  onMoveStart: React.PointerEventHandler<HTMLDivElement>;
  onResizeStart: React.PointerEventHandler<HTMLButtonElement>;
  onRemove: () => void;
}

export const RoiMarkerBox: React.FC<RoiMarkerBoxProps> = ({
  index,
  selected,
  dragging,
  style,
  onMoveStart,
  onResizeStart,
  onRemove,
}) => {
  const classes = [
    styles.previewMarker,
    selected ? styles.previewMarkerSelected : '',
    dragging ? styles.previewMarkerDragging : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div className={classes} style={style} onPointerDown={onMoveStart}>
      <div
        className={styles.markerToolbar}
        onPointerDown={(e) => e.stopPropagation()}
      >
        <span className={styles.markerToolbarIndex}>#{index}</span>
        <span className={styles.markerToolbarDivider} />
        <button
          type="button"
          className={styles.markerToolbarClose}
          onClick={(e) => {
            e.stopPropagation();
            onRemove();
          }}
          aria-label={`Remove marker ${index}`}
        >
          <X size={11} />
        </button>
      </div>

      <button
        type="button"
        className={styles.previewMarkerResize}
        onPointerDown={onResizeStart}
        aria-label={`Resize marker ${index}`}
      />
    </div>
  );
};
