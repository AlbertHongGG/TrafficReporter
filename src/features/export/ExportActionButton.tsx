import React from 'react';
import { FileOutput, X } from 'lucide-react';
import type { MediaFile } from '../../bindings/tauri';
import { useExportStore } from './useExportStore';
import styles from './ExportConsole.module.css';

interface ExportActionButtonProps {
  file: MediaFile;
}

export const ExportActionButton: React.FC<ExportActionButtonProps> = ({ file }) => {
  const mode = useExportStore((s) => s.mode);
  const status = useExportStore((s) => s.status);
  const progress = useExportStore((s) => s.progress);
  const startExport = useExportStore((s) => s.startExport);
  const cancelExport = useExportStore((s) => s.cancelExport);

  if (status === 'running') {
    const pct = Math.round((progress.progress ?? 0) * 100);
    return (
      <div className={styles.morphProgress} role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
        <div className={styles.morphFill} style={{ width: `${pct}%` }} />
        <span className={styles.morphLabel}>{pct}%</span>
        <button
          type="button"
          className={styles.morphCancelBtn}
          onClick={() => void cancelExport()}
          aria-label="Cancel export"
        >
          <X size={13} />
        </button>
      </div>
    );
  }

  return (
    <button
      type="button"
      className={styles.actionBtn}
      onClick={() => void startExport(file)}
    >
      <FileOutput size={14} />
      {mode === 'video' ? 'Export Video' : 'Export Frame'}
    </button>
  );
};
