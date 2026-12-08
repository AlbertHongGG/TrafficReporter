import React from 'react';
import { AlertCircle, CheckCircle2, FileOutput, X } from 'lucide-react';
import type { MediaFile } from '../../bindings/tauri';
import { formatBytes, useExportStore } from './useExportStore';
import styles from './ExportConsole.module.css';

interface ExportActionFooterProps {
  file: MediaFile;
}

export const ExportActionFooter: React.FC<ExportActionFooterProps> = ({ file }) => {
  const mode = useExportStore((s) => s.mode);
  const status = useExportStore((s) => s.status);
  const progress = useExportStore((s) => s.progress);
  const lastBytes = useExportStore((s) => s.lastBytes);
  const errorMessage = useExportStore((s) => s.errorMessage);
  const startExport = useExportStore((s) => s.startExport);
  const cancelExport = useExportStore((s) => s.cancelExport);

  const pct = Math.round((progress.progress ?? 0) * 100);

  return (
    <div className={styles.footer}>
      {status === 'running' && (
        <div className={styles.progressWrap}>
          <div className={styles.progressMeta}>
            <span>{progress.detail || 'Exporting...'}</span>
            <span>{pct}%</span>
          </div>
          <div className={styles.progressTrack}>
            <div className={styles.progressFill} style={{ width: `${pct}%` }} />
          </div>
        </div>
      )}

      {status === 'done' && lastBytes !== null && (
        <div className={`${styles.statusRow} ${styles.statusSuccess}`}>
          <CheckCircle2 size={14} />
          <span>Exported · {formatBytes(lastBytes)}</span>
        </div>
      )}

      {status === 'error' && errorMessage && (
        <div className={`${styles.statusRow} ${styles.statusError}`}>
          <AlertCircle size={14} />
          <span>{errorMessage}</span>
        </div>
      )}

      <div className={styles.actionRow}>
        {status === 'running' ? (
          <button
            type="button"
            className={styles.cancelBtn}
            onClick={() => void cancelExport()}
          >
            <X size={14} />
            Cancel
          </button>
        ) : (
          <button
            type="button"
            className={styles.primaryBtn}
            onClick={() => void startExport(file)}
          >
            <FileOutput size={14} />
            {mode === 'video' ? 'Export Video' : 'Export Frame'}
          </button>
        )}
      </div>
    </div>
  );
};
