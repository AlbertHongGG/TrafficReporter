import React, { useEffect, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Copy, Minus, Square, X } from 'lucide-react';
import styles from './TitleBar.module.css';

interface WindowControlsProps {
  showMaximize?: boolean;
  prefixSlot?: React.ReactNode;
}

export const WindowControls: React.FC<WindowControlsProps> = ({
  showMaximize = true,
  prefixSlot,
}) => {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    if (!showMaximize) return;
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
  }, [showMaximize]);

  return (
    <div data-tauri-drag-region className={styles.right}>
      {prefixSlot}
      <button
        type="button"
        className={styles.controlBtn}
        onClick={() => void getCurrentWindow().minimize()}
        aria-label="Minimize window"
      >
        <Minus size={14} />
      </button>
      {showMaximize && (
        <button
          type="button"
          className={styles.controlBtn}
          onClick={() => void getCurrentWindow().toggleMaximize()}
          aria-label={isMaximized ? 'Restore window' : 'Maximize window'}
        >
          {isMaximized ? <Copy size={11} /> : <Square size={12} />}
        </button>
      )}
      <button
        type="button"
        className={`${styles.controlBtn} ${styles.closeBtn}`}
        onClick={() => void getCurrentWindow().close()}
        aria-label="Close window"
      >
        <X size={14} />
      </button>
    </div>
  );
};
