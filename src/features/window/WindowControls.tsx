import React, { useEffect, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Copy, Minus, Square, X } from 'lucide-react';
import styles from './TitleBar.module.css';

export const WindowControls: React.FC = () => {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    const win = getCurrentWindow();
    let mounted = true;
    let unlisten: (() => void) | undefined;

    void win.isMaximized().then((max) => {
      if (mounted) setIsMaximized(max);
    });

    void win
      .onResized(async () => {
        const max = await win.isMaximized();
        if (mounted) setIsMaximized(max);
      })
      .then((fn) => {
        if (mounted) {
          unlisten = fn;
        } else {
          fn();
        }
      });

    return () => {
      mounted = false;
      unlisten?.();
    };
  }, []);

  const handleMinimize = () => {
    void getCurrentWindow().minimize();
  };

  const handleToggleMaximize = () => {
    void getCurrentWindow().toggleMaximize();
  };

  const handleClose = () => {
    void getCurrentWindow().close();
  };

  return (
    <div className={styles.right}>
      <button
        type="button"
        className={styles.controlBtn}
        onClick={handleMinimize}
        aria-label="Minimize window"
      >
        <Minus size={14} />
      </button>
      <button
        type="button"
        className={styles.controlBtn}
        onClick={handleToggleMaximize}
        aria-label={isMaximized ? 'Restore window' : 'Maximize window'}
      >
        {isMaximized ? <Copy size={11} /> : <Square size={12} />}
      </button>
      <button
        type="button"
        className={`${styles.controlBtn} ${styles.closeBtn}`}
        onClick={handleClose}
        aria-label="Close application"
      >
        <X size={14} />
      </button>
    </div>
  );
};
