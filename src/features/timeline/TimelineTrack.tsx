import React from 'react';
import type { MediaFile, TimelineClip } from '../../bindings/tauri';
import { formatTransportTime, msToPx } from './timelineMath';
import { TimelineClipItem } from './TimelineClipItem';
import { TimelinePlayhead } from './TimelinePlayhead';
import styles from './Timeline.module.css';

export interface PositionedClip {
  clip: TimelineClip;
  leftPx: number;
  widthPx: number;
  durationMs: number;
}

interface TimelineTrackProps {
  activeFile: MediaFile | null;
  positionedClips: PositionedClip[];
  rulerStepMs: number;
  zoom: number;
  onScrubStart: React.PointerEventHandler<HTMLElement>;
  onMoveStart: (event: React.PointerEvent<HTMLDivElement>, clip: TimelineClip) => void;
  onTrimStart: (event: React.PointerEvent<HTMLButtonElement>, clip: TimelineClip) => void;
  onTrimEnd: (event: React.PointerEvent<HTMLButtonElement>, clip: TimelineClip) => void;
}

export const TimelineTrack: React.FC<TimelineTrackProps> = ({
  activeFile,
  positionedClips,
  rulerStepMs,
  zoom,
  onScrubStart,
  onMoveStart,
  onTrimStart,
  onTrimEnd,
}) => {
  return (
    <div className={styles.trackRow}>
      <div className={styles.stickyCell}>
        <span className={styles.trackLabel}>{positionedClips.length} clip(s)</span>
        <span className={styles.trackHint}>
          {activeFile ? formatTransportTime(activeFile.durationMs) : '--:--'}
        </span>
      </div>
      <div
        className={styles.trackLane}
        onPointerDown={onScrubStart}
        style={{ '--grid-step': `${msToPx(rulerStepMs, zoom)}px` } as React.CSSProperties}
      >
        <TimelinePlayhead />
        {positionedClips.map(({ clip, leftPx, widthPx, durationMs }) => (
          <TimelineClipItem
            key={clip.id}
            clip={clip}
            fileName={activeFile?.name ?? 'Clip'}
            selected={activeFile?.selectedClipIds.includes(clip.id) ?? false}
            leftPx={leftPx}
            widthPx={widthPx}
            durationMs={durationMs}
            onMoveStart={onMoveStart}
            onTrimStart={onTrimStart}
            onTrimEnd={onTrimEnd}
          />
        ))}
      </div>
    </div>
  );
};
