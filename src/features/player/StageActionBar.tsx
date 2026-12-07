import React from 'react';
import { Square, X } from 'lucide-react';
import styles from './Player.module.css';

interface StageActionBarProps {
  hasActiveFile: boolean;
  hasMarker: boolean;
  onCreateMarker: () => void;
  onClearMarker: () => void;
}

export const StageActionBar: React.FC<StageActionBarProps> = ({
  hasActiveFile,
  hasMarker,
  onCreateMarker,
  onClearMarker,
}) => {
  return (
    <div className={styles.previewTools}>
      <button
        type="button"
        className={styles.previewToolButton}
        onClick={onCreateMarker}
        disabled={!hasActiveFile}
      >
        <Square size={14} />
        {hasMarker ? 'Marker' : 'Add Marker'}
      </button>
      <button
        type="button"
        className={styles.previewToolButton}
        onClick={onClearMarker}
        disabled={!hasMarker}
      >
        <X size={14} />
        Clear
      </button>
    </div>
  );
};
