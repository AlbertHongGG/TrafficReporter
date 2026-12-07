import React from 'react';
import { PlusSquare, X } from 'lucide-react';
import styles from './Player.module.css';

interface StageActionBarProps {
  hasActiveFile: boolean;
  markerCount: number;
  onAddMarker: () => void;
  onClearMarkers: () => void;
}

export const StageActionBar: React.FC<StageActionBarProps> = ({
  hasActiveFile,
  markerCount,
  onAddMarker,
  onClearMarkers,
}) => {
  return (
    <div className={styles.previewTools}>
      <button
        type="button"
        className={styles.previewToolButton}
        onClick={onAddMarker}
        disabled={!hasActiveFile}
      >
        <PlusSquare size={14} />
        Marker
      </button>
      <button
        type="button"
        className={styles.previewToolButton}
        onClick={onClearMarkers}
        disabled={markerCount === 0}
      >
        <X size={14} />
        {markerCount > 0 ? `Clear (${markerCount})` : 'Clear'}
      </button>
    </div>
  );
};
