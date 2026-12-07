import React from 'react';
import { Pause, Play, SkipBack, SkipForward } from 'lucide-react';
import { IconButton } from '../../components/ui/IconButton';
import styles from './TransportBar.module.css';

interface PlaybackControlsProps {
  disabled: boolean;
  isPlaying: boolean;
  onTogglePlay: () => void;
  onSeekBy: (deltaMs: number) => void;
}

export const PlaybackControls: React.FC<PlaybackControlsProps> = ({
  disabled,
  isPlaying,
  onTogglePlay,
  onSeekBy,
}) => {
  return (
    <div className={styles.playbackButtons}>
      <IconButton
        onClick={() => onSeekBy(-1000)}
        disabled={disabled}
        aria-label="Seek backward one second"
      >
        <SkipBack size={16} />
      </IconButton>
      <button
        type="button"
        className={styles.playPrimary}
        onClick={onTogglePlay}
        disabled={disabled}
        aria-label={isPlaying ? 'Pause playback' : 'Start playback'}
      >
        {isPlaying ? <Pause size={18} /> : <Play size={18} className={styles.playIconOffset} />}
      </button>
      <IconButton
        onClick={() => onSeekBy(1000)}
        disabled={disabled}
        aria-label="Seek forward one second"
      >
        <SkipForward size={16} />
      </IconButton>
    </div>
  );
};
