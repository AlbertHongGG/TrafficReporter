import { useEffect } from 'react';
import type { MediaFile } from '../../bindings/tauri';
import { playbackClock } from '../../stores/playbackClock';
import { useMediaStore } from '../../stores/useMediaStore';

interface UseWorkspaceHotkeysOptions {
  activeFile: MediaFile | null;
  togglePlay: () => void;
  seekBy: (deltaMs: number) => void;
}

export function useWorkspaceHotkeys({
  activeFile,
  togglePlay,
  seekBy,
}: UseWorkspaceHotkeysOptions): void {
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (target && ['input', 'textarea', 'select'].includes(target.tagName.toLowerCase())) {
        return;
      }

      if (event.code === 'Space') {
        event.preventDefault();
        togglePlay();
        return;
      }

      if (event.code === 'ArrowLeft') {
        event.preventDefault();
        seekBy(-33);
        return;
      }

      if (event.code === 'ArrowRight') {
        event.preventDefault();
        seekBy(33);
        return;
      }

      if (!activeFile) return;

      if (event.key === 'Delete' || event.key === 'Backspace') {
        void useMediaStore.getState().deleteSelectedClips();
        return;
      }

      if (event.key.toLowerCase() === 's') {
        void useMediaStore.getState().splitSelectedClip(playbackClock.getSnapshot().playheadMs);
        return;
      }

      if (event.key.toLowerCase() === 'm') {
        void useMediaStore.getState().toggleTrackMuted();
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [activeFile, seekBy, togglePlay]);
}
