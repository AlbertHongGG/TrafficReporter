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

      const mod = event.ctrlKey || event.metaKey;
      if (mod && event.key.toLowerCase() === 'z') {
        event.preventDefault();
        if (event.shiftKey) {
          void useMediaStore.getState().redo();
        } else {
          void useMediaStore.getState().undo();
        }
        return;
      }

      if (mod && event.key.toLowerCase() === 'y') {
        event.preventDefault();
        void useMediaStore.getState().redo();
        return;
      }

      if (event.code === 'Space') {
        event.preventDefault();
        togglePlay();
        return;
      }

      if (event.code === 'ArrowLeft' || event.code === 'ArrowRight') {
        event.preventDefault();
        const dir = event.code === 'ArrowLeft' ? -1 : 1;
        const fps = activeFile?.fps && activeFile.fps > 0 ? activeFile.fps : 30;
        const stepMs = event.shiftKey
          ? 1
          : event.altKey
            ? 100
            : Math.max(1, Math.round(1000 / fps));
        seekBy(dir * stepMs);
        return;
      }

      if (!activeFile) return;

      if (event.key === 'Delete' || event.key === 'Backspace') {
        const store = useMediaStore.getState();
        if (store.selectedMarkerId) {
          void store.removeMarker(store.selectedMarkerId);
          return;
        }
        if (activeFile.clips.length > activeFile.selectedClipIds.length) {
          void store.deleteSelectedClips();
        }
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
