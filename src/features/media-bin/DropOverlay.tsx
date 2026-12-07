import React from 'react';
import { Import } from 'lucide-react';
import styles from './MediaBin.module.css';

interface DropOverlayProps {
  visible: boolean;
}

export const DropOverlay: React.FC<DropOverlayProps> = ({ visible }) => {
  if (!visible) return null;

  return (
    <div className={styles.dropOverlay}>
      <div className={styles.dropOverlayContent}>
        <Import size={32} />
        <strong>Drop Videos Here</strong>
      </div>
    </div>
  );
};
