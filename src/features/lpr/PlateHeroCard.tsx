import React from 'react';
import { notify } from '../notifications/useNotificationStore';
import { useLprStore } from './useLprStore';
import styles from './PlateConsole.module.css';

export const PlateHeroCard: React.FC = () => {
  const plate = useLprStore((s) => s.snapshot?.selectedPlate ?? null);
  const confidence = useLprStore((s) => s.snapshot?.confidence ?? 0);
  const progress = useLprStore((s) => s.progress);
  const engineStatus = useLprStore((s) => s.engineStatus);
  const cancelTask = useLprStore((s) => s.cancelTask);

  const handleCopy = async () => {
    if (!plate) return;
    try {
      await navigator.clipboard.writeText(plate);
      notify.success(`Copied ${plate}`);
    } catch {
      notify.error('Failed to copy plate');
    }
  };

  return (
    <section className={styles.heroStage}>
      <div className={styles.plateRow}>
        <button
          type="button"
          className={`${styles.plateButton} ${plate ? styles.plateButtonActive : styles.plateEmpty}`}
          disabled={!plate}
          onClick={() => void handleCopy()}
          title={plate ? 'Click to copy plate' : undefined}
        >
          {plate ?? '--'}
        </button>
        <span className={styles.confidencePill}>{confidence}%</span>
      </div>

      {progress.active && (
        <div className={styles.progressWrap}>
          <div className={styles.progressMeta}>
            <span>{progress.message || 'Processing...'}</span>
            <button
              type="button"
              className={styles.cancelLink}
              onClick={() => void cancelTask()}
            >
              Cancel
            </button>
          </div>
          <div className={styles.progressTrack}>
            <div className={styles.progressFill} style={{ width: `${progress.progress}%` }} />
          </div>
        </div>
      )}

      {!progress.active && engineStatus && !engineStatus.ready && (
        <p className={styles.offlineNotice}>{engineStatus.message}</p>
      )}
    </section>
  );
};
