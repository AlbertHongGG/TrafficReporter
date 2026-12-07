import React, { useEffect, useRef } from 'react';
import { playbackClock } from '../../stores/playbackClock';
import { formatPreciseTime } from '../timeline/timelineMath';
import styles from './TransportBar.module.css';

interface TimecodeDisplayProps {
  durationMs: number;
}

export const TimecodeDisplay: React.FC<TimecodeDisplayProps> = ({ durationMs }) => {
  const currentRef = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    const update = (ms: number) => {
      if (currentRef.current) {
        currentRef.current.textContent = formatPreciseTime(ms);
      }
    };
    update(playbackClock.getSnapshot().playheadMs);
    return playbackClock.subscribe((snap) => update(snap.playheadMs));
  }, []);

  return (
    <div className={styles.timeDisplay}>
      <span ref={currentRef} className={styles.timecode}>
        {formatPreciseTime(0)}
      </span>
      <span className={styles.timecodeDivider}>/</span>
      <span className={styles.timecodeDuration}>{formatPreciseTime(durationMs)}</span>
    </div>
  );
};
