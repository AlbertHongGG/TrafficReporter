import React from 'react';
import { Clapperboard, FileOutput } from 'lucide-react';
import { WindowControls } from './WindowControls';
import styles from './TitleBar.module.css';

interface TitleBarProps {
  title?: string;
  variant?: 'main' | 'console';
  centerSlot?: React.ReactNode;
}

export const TitleBar: React.FC<TitleBarProps> = ({
  title = 'TrafficReporter',
  variant = 'main',
  centerSlot,
}) => {
  return (
    <header data-tauri-drag-region className={styles.header}>
      <div className={styles.left} data-tauri-drag-region>
        <div className={styles.logo} data-tauri-drag-region>
          <span className={styles.logoIcon} data-tauri-drag-region>
            {variant === 'console' ? (
              <FileOutput size={15} strokeWidth={1.75} />
            ) : (
              <Clapperboard size={15} strokeWidth={1.75} />
            )}
          </span>
          <span className={styles.logoText} data-tauri-drag-region>
            {title}
          </span>
        </div>
      </div>

      <div className={styles.center} data-tauri-drag-region>
        {centerSlot}
      </div>

      <WindowControls showMaximize={variant === 'main'} />
    </header>
  );
};
