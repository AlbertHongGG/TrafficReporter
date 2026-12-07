import React from 'react';
import { formatPreciseTime, formatRulerLabel, msToPx } from './timelineMath';
import { TimelinePlayhead } from './TimelinePlayhead';
import styles from './Timeline.module.css';

interface TimelineRulerProps {
  rulerStepMs: number;
  ticks: number[];
  zoom: number;
  onScrubStart: React.PointerEventHandler<HTMLElement>;
}

export const TimelineRuler: React.FC<TimelineRulerProps> = ({
  rulerStepMs,
  ticks,
  zoom,
  onScrubStart,
}) => {
  return (
    <div className={styles.rulerRow}>
      <div className={styles.stickyCell}>
        <span className={styles.rulerLabel}>Timeline</span>
        <span className={styles.rulerMeta}>
          {rulerStepMs < 1000 ? `${rulerStepMs}ms` : formatPreciseTime(rulerStepMs)}
        </span>
      </div>
      <button type="button" className={styles.rulerSurface} onPointerDown={onScrubStart}>
        {ticks.map((tickMs) => (
          <div key={tickMs} className={styles.rulerTick} style={{ left: `${msToPx(tickMs, zoom)}px` }}>
            <span>{formatRulerLabel(tickMs, rulerStepMs)}</span>
          </div>
        ))}
        <TimelinePlayhead showCap />
      </button>
    </div>
  );
};
