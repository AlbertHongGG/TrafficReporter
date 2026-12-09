import React, { useEffect } from 'react';
import { RefreshCw } from 'lucide-react';
import { NotificationHost } from '../notifications/NotificationHost';
import titleStyles from '../window/TitleBar.module.css';
import { WindowControls } from '../window/WindowControls';
import { AiComposer } from './AiComposer';
import { AiResultView } from './AiResultView';
import { AiTargetGate } from './AiTargetGate';
import { useAiStore } from './useAiStore';
import styles from './AiConsole.module.css';

export const AiConsoleWindow: React.FC = () => {
  const initialized = useAiStore((s) => s.initialized);
  const activeFile = useAiStore((s) => s.activeFile);
  const lprSnapshot = useAiStore((s) => s.lprSnapshot);
  const providerStatus = useAiStore((s) => s.providerStatus);
  const checkingStatus = useAiStore((s) => s.checkingStatus);
  const initialize = useAiStore((s) => s.initialize);
  const checkStatus = useAiStore((s) => s.checkStatus);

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

  const ready = providerStatus?.ready ?? false;
  const badgeClass = providerStatus
    ? ready
      ? styles.headerBadgeReady
      : styles.headerBadgeOffline
    : '';
  const badgeText = checkingStatus
    ? 'CHECKING'
    : providerStatus
      ? ready
        ? 'GEMINI · READY'
        : 'NO API KEY'
      : 'INIT';

  const hasSelectedTarget = Boolean(
    lprSnapshot?.selectedTargetId &&
      lprSnapshot.targets.some((t) => t.id === lprSnapshot.selectedTargetId)
  );

  return (
    <div className="app-shell">
      <header data-tauri-drag-region className={titleStyles.header}>
        <div className={titleStyles.left} data-tauri-drag-region>
          <div className={titleStyles.logo} data-tauri-drag-region>
            <span className={titleStyles.logoText} data-tauri-drag-region>
              {activeFile?.name ?? 'AI Evidence'}
            </span>
            <span className={`${styles.headerBadge} ${badgeClass}`} data-tauri-drag-region>
              {badgeText}
            </span>
          </div>
        </div>

        <div className={titleStyles.center} data-tauri-drag-region />

        <WindowControls
          showMaximize={false}
          prefixSlot={
            <button
              type="button"
              className={titleStyles.controlBtn}
              onClick={() => void checkStatus()}
              disabled={checkingStatus}
              title="Refresh AI provider status"
              aria-label="Refresh AI provider status"
            >
              <RefreshCw size={13} className={checkingStatus ? styles.spin : undefined} />
            </button>
          }
        />
      </header>

      <main className={`app-main ${styles.shell}`}>
        <NotificationHost />
        {!initialized ? (
          <div className={styles.initializingStage} />
        ) : !hasSelectedTarget ? (
          <AiTargetGate />
        ) : (
          <>
            <AiComposer />
            <AiResultView />
          </>
        )}
      </main>
    </div>
  );
};
