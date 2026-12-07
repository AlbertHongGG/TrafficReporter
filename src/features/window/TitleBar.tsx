import React from 'react';
import { Clapperboard } from 'lucide-react';
import { WindowControls } from './WindowControls';
import styles from './TitleBar.module.css';

interface TitleBarProps {
  title?: string;
}

export const TitleBar: React.FC<TitleBarProps> = ({ title = 'TrafficReporter' }) => {
  return (
    <header data-tauri-drag-region className={styles.header}>
      <div className={styles.left} data-tauri-drag-region>
        <div className={styles.logo} data-tauri-drag-region>
          <div className={styles.logoIcon}>
            <Clapperboard size={12} />
          </div>
          <span className={styles.logoText}>{title}</span>
        </div>
      </div>

      <div className={styles.center} data-tauri-drag-region />

      <WindowControls />
    </header>
  );
};
