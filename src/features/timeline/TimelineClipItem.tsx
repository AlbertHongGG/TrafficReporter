import React from 'react';
import { Film } from 'lucide-react';
import type { TimelineClip } from '../../bindings/tauri';
import { formatTransportTime } from './timelineMath';
import styles from './Timeline.module.css';

interface TimelineClipItemProps {
  clip: TimelineClip;
  fileName: string;
  selected: boolean;
  leftPx: number;
  widthPx: number;
  durationMs: number;
  onMoveStart: (event: React.PointerEvent<HTMLDivElement>, clip: TimelineClip) => void;
  onTrimStart: (event: React.PointerEvent<HTMLButtonElement>, clip: TimelineClip) => void;
  onTrimEnd: (event: React.PointerEvent<HTMLButtonElement>, clip: TimelineClip) => void;
}

export const TimelineClipItem: React.FC<TimelineClipItemProps> = ({
  clip,
  fileName,
  selected,
  leftPx,
  widthPx,
  durationMs,
  onMoveStart,
  onTrimStart,
  onTrimEnd,
}) => {
  const classes = [
    styles.clip,
    selected ? styles.clipSelected : '',
    clip.muted ? styles.clipMuted : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div
      className={classes}
      style={{ left: `${leftPx}px`, width: `${widthPx}px` }}
      role="button"
      tabIndex={0}
      aria-pressed={selected}
      onPointerDown={(e) => onMoveStart(e, clip)}
    >
      <button
        type="button"
        className={`${styles.trimHandle} ${styles.trimHandleStart}`}
        onPointerDown={(e) => onTrimStart(e, clip)}
        aria-label="Trim clip start"
      />
      <div className={styles.clipBody}>
        <span className={styles.clipIcon}>
          <Film size={12} />
        </span>
        <span className={styles.clipText}>{fileName}</span>
        <span className={styles.clipDuration}>{formatTransportTime(durationMs)}</span>
      </div>
      <button
        type="button"
        className={`${styles.trimHandle} ${styles.trimHandleEnd}`}
        onPointerDown={(e) => onTrimEnd(e, clip)}
        aria-label="Trim clip end"
      />
    </div>
  );
};
