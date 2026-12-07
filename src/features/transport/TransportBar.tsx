import React from 'react';
import type { MediaFile } from '../../bindings/tauri';
import { VolumeControl } from '../../components/ui/VolumeControl';
import { useMediaStore } from '../../stores/useMediaStore';
import { getTimelineDurationMs } from '../timeline/timelineMath';
import { ClipActionGroup } from './ClipActionGroup';
import { PlaybackControls } from './PlaybackControls';
import { TimecodeDisplay } from './TimecodeDisplay';
import styles from './TransportBar.module.css';

interface TransportBarProps {
  activeFile: MediaFile | null;
  isPlaying: boolean;
  onTogglePlay: () => void;
  onSeekBy: (deltaMs: number) => void;
}

export const TransportBar: React.FC<TransportBarProps> = ({
  activeFile,
  isPlaying,
  onTogglePlay,
  onSeekBy,
}) => {
  const splitSelectedClip = useMediaStore((s) => s.splitSelectedClip);
  const deleteSelectedClips = useMediaStore((s) => s.deleteSelectedClips);
  const toggleTrackMuted = useMediaStore((s) => s.toggleTrackMuted);
  const setPreviewMuted = useMediaStore((s) => s.setPreviewMuted);
  const setPreviewVolume = useMediaStore((s) => s.setPreviewVolume);

  const clips = activeFile?.clips ?? [];
  const selectedIds = activeFile?.selectedClipIds ?? [];
  const durationMs = getTimelineDurationMs(clips);
  const hasClips = clips.length > 0;
  const hasSelectedClip = selectedIds.length > 0;
  const remainingAfterDelete = clips.filter((c) => !selectedIds.includes(c.id)).length;
  const canDeleteSelected = hasSelectedClip && remainingAfterDelete >= 1;
  const trackMuted = hasClips && clips.every((c) => c.muted);

  return (
    <div className={styles.transportRow}>
      <div className={styles.leftGroup}>
        <TimecodeDisplay durationMs={durationMs} />
        <div className={styles.divider} />
        <ClipActionGroup
          hasClips={hasClips}
          hasSelectedClip={hasSelectedClip}
          canDeleteSelected={canDeleteSelected}
          trackMuted={trackMuted}
          onToggleTrackMute={() => void toggleTrackMuted()}
          onSplitAtPlayhead={(ms) => void splitSelectedClip(ms)}
          onDeleteSelected={() => void deleteSelectedClips()}
        />
      </div>

      <PlaybackControls
        disabled={durationMs === 0}
        isPlaying={isPlaying}
        onTogglePlay={onTogglePlay}
        onSeekBy={onSeekBy}
      />

      <VolumeControl
        volume={activeFile?.previewVolume ?? 0.85}
        muted={activeFile?.previewMuted ?? false}
        disabled={!activeFile}
        onChangeVolume={setPreviewVolume}
        onToggleMute={() => setPreviewMuted(!(activeFile?.previewMuted ?? false))}
      />
    </div>
  );
};
