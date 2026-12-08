import React, { useEffect } from 'react';
import { RefreshCw } from 'lucide-react';
import { NotificationHost } from '../notifications/NotificationHost';
import { WindowControls } from '../window/WindowControls';
import titleStyles from '../window/TitleBar.module.css';
import { PlateControlBar } from './PlateControlBar';
import { PlateHeroCard } from './PlateHeroCard';
import { PlateResultsTabs } from './PlateResultsTabs';
import { useLprStore } from './useLprStore';
import styles from './PlateConsole.module.css';

export const PlateConsoleWindow: React.FC = () => {
  const activeFile = useLprStore((s) => s.activeFile);
  const engineStatus = useLprStore((s) => s.engineStatus);
  const checkingEngine = useLprStore((s) => s.checkingEngine);
  const initialize = useLprStore((s) => s.initialize);
  const checkEngine = useLprStore((s) => s.checkEngine);

  useEffect(() => {
    let cleanup: (() => void) | undefined;
    let active = true;

    void initialize().then((fn) => {
      if (active) {
        cleanup = fn;
      } else {
        fn();
      }
    });

    return () => {
      active = false;
      cleanup?.();
    };
  }, [initialize]);

  const ready = engineStatus?.ready ?? false;
  const badgeClass = engineStatus
    ? ready
      ? styles.headerBadgeReady
      : styles.headerBadgeOffline
    : '';
  const badgeText = checkingEngine
    ? 'CHECKING'
    : engineStatus
      ? ready
        ? 'READY'
        : 'OFFLINE'
      : 'INIT';

  return (
    <div className="app-shell">
      <header data-tauri-drag-region className={titleStyles.header}>
        <div className={titleStyles.left} data-tauri-drag-region>
          <div className={titleStyles.logo} data-tauri-drag-region>
            <span className={titleStyles.logoText} data-tauri-drag-region>
              {activeFile?.name ?? 'Plate'}
            </span>
            <span className={`${styles.headerBadge} ${badgeClass}`} data-tauri-drag-region>
              {badgeText}
            </span>
          </div>
        </div>

        <div className={titleStyles.center} data-tauri-drag-region />

        <div className={titleStyles.right} data-tauri-drag-region>
          <button
            type="button"
            className={titleStyles.controlBtn}
            onClick={() => void checkEngine()}
            disabled={checkingEngine}
            title="Refresh LPR engine status"
            aria-label="Refresh LPR engine status"
          >
            <RefreshCw size={13} className={checkingEngine ? styles.spin : undefined} />
          </button>
          <WindowControls showMaximize={false} />
        </div>
      </header>

      <main className={`app-main ${styles.shell}`}>
        <NotificationHost />
        <PlateHeroCard />
        <PlateControlBar />
        <PlateResultsTabs />
      </main>
    </div>
  );
};
