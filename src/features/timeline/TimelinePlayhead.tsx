import React from 'react';
import styles from './Timeline.module.css';

interface TimelinePlayheadProps {
  showCap?: boolean;
}

export const TimelinePlayhead: React.FC<TimelinePlayheadProps> = ({ showCap = false }) => {
  return <div className={`${styles.playhead} ${showCap ? styles.playheadCap : ''}`} />;
};
