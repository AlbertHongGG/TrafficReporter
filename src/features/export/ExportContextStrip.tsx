import React from 'react';
import type { MediaFile } from '../../bindings/tauri';
import { formatPreciseTime, getTimelineDurationMs } from '../timeline/timelineMath';
import type { ExportMode } from './useExportStore';
import styles from './ExportConsole.module.css';

interface ExportContextStripProps {
  file: MediaFile;
  mode: ExportMode;
  livePlayheadMs: number;
}

export const ExportContextStrip: React.FC<ExportContextStripProps> = ({
  file,
  mode,
  livePlayheadMs,
}) => {
  const durationMs = getTimelineDurationMs(file.clips);
  const metaText =
    mode === 'video'
      ? `${file.width}×${file.height} · ${formatPreciseTime(durationMs)}`
      : `${file.width}×${file.height} · @ ${formatPreciseTime(livePlayheadMs)}`;

  return (
    <div className={styles.contextStrip}>
      <span className={styles.contextName}>{file.name}</span>
      <span className={styles.contextMeta}>{metaText}</span>
    </div>
  );
};
