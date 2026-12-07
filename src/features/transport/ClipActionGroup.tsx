import React from 'react';
import { Scissors, Trash2, Volume2, VolumeX } from 'lucide-react';
import { IconButton } from '../../components/ui/IconButton';
import { playbackClock } from '../../stores/playbackClock';
import styles from './TransportBar.module.css';

interface ClipActionGroupProps {
  hasClips: boolean;
  canDeleteSelected: boolean;
  hasSelectedClip: boolean;
  trackMuted: boolean;
  onToggleTrackMute: () => void;
  onSplitAtPlayhead: (playheadMs: number) => void;
  onDeleteSelected: () => void;
}

export const ClipActionGroup: React.FC<ClipActionGroupProps> = ({
  hasClips,
  canDeleteSelected,
  hasSelectedClip,
  trackMuted,
  onToggleTrackMute,
  onSplitAtPlayhead,
  onDeleteSelected,
}) => {
  return (
    <div className={styles.clipActions}>
      <IconButton
        active={trackMuted}
        onClick={onToggleTrackMute}
        disabled={!hasClips}
        aria-pressed={trackMuted}
        aria-label={trackMuted ? 'Unmute track' : 'Mute track'}
      >
        {trackMuted ? <VolumeX size={14} /> : <Volume2 size={14} />}
      </IconButton>
      <IconButton
        onClick={() => onSplitAtPlayhead(playbackClock.getSnapshot().playheadMs)}
        disabled={!hasSelectedClip}
        aria-label="Split selected clip"
      >
        <Scissors size={14} />
      </IconButton>
      <IconButton
        onClick={onDeleteSelected}
        disabled={!canDeleteSelected}
        aria-label="Delete selected clip"
      >
        <Trash2 size={14} />
      </IconButton>
    </div>
  );
};
