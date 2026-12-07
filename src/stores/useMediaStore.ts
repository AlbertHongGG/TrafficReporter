import { create } from 'zustand';
import {
  commands,
  events,
  type AppError,
  type MarkerRect,
  type MediaFile,
  type MediaWorkspaceSnapshot,
} from '../bindings/tauri';
import { notify } from '../features/notifications/useNotificationStore';

type SpectaResult<T, E> = { status: 'ok'; data: T } | { status: 'error'; error: E };

function unwrap<T>(result: SpectaResult<T, AppError>): T {
  if (result.status === 'error') {
    throw new Error(result.error.message);
  }
  return result.data;
}

export function selectActiveFile(snapshot: MediaWorkspaceSnapshot): MediaFile | null {
  if (!snapshot.activeFileId) return null;
  return snapshot.files.find((f) => f.id === snapshot.activeFileId) ?? null;
}

interface MediaStoreState {
  snapshot: MediaWorkspaceSnapshot;
  isImporting: boolean;
  selectedMarkerId: string | null;

  setSelectedMarkerId: (markerId: string | null) => void;
  applySnapshot: (next: MediaWorkspaceSnapshot) => void;
  initSync: () => Promise<() => void>;

  importFiles: (paths: string[]) => Promise<void>;
  relinkFile: (fileId: string, path: string) => Promise<void>;
  removeFile: (fileId: string) => Promise<void>;
  setActiveFile: (fileId: string) => Promise<void>;
  selectClips: (clipIds: string[]) => Promise<void>;
  moveClip: (clipId: string, startMs: number) => Promise<void>;
  trimClipStart: (clipId: string, inPointMs: number) => Promise<void>;
  trimClipEnd: (clipId: string, outPointMs: number) => Promise<void>;
  splitSelectedClip: (playheadMs: number) => Promise<void>;
  deleteSelectedClips: () => Promise<void>;
  toggleTrackMuted: () => Promise<void>;

  addMarker: (rect?: MarkerRect | null) => Promise<void>;
  updateMarker: (markerId: string, rect: MarkerRect) => Promise<void>;
  removeMarker: (markerId: string) => Promise<void>;
  clearMarkers: () => Promise<void>;
  undo: () => Promise<void>;
  redo: () => Promise<void>;

  setZoom: (zoom: number) => void;
  setPreviewMuted: (muted: boolean) => void;
  setPreviewVolume: (volume: number) => void;
  syncPlayheadToHub: (fileId: string, playheadMs: number) => void;
}

const EMPTY_SNAPSHOT: MediaWorkspaceSnapshot = {
  files: [],
  activeFileId: null,
  revision: 0,
};

export const useMediaStore = create<MediaStoreState>((set, get) => {
  const runCommand = async (action: () => Promise<SpectaResult<MediaWorkspaceSnapshot, AppError>>) => {
    try {
      const next = unwrap(await action());
      get().applySnapshot(next);
    } catch (err) {
      notify.error(err instanceof Error ? err.message : String(err));
    }
  };

  const patchActiveFileLocal = (updater: (file: MediaFile) => MediaFile): MediaFile | null => {
    const { snapshot } = get();
    const active = selectActiveFile(snapshot);
    if (!active) return null;
    const updated = updater(active);
    set({
      snapshot: {
        ...snapshot,
        files: snapshot.files.map((f) => (f.id === active.id ? updated : f)),
      },
    });
    return updated;
  };

  return {
    snapshot: EMPTY_SNAPSHOT,
    isImporting: false,
    selectedMarkerId: null,

    setSelectedMarkerId: (markerId) => set({ selectedMarkerId: markerId }),

    applySnapshot: (next) => {
      set((state) => {
        if (next.revision < state.snapshot.revision) return state;
        const active = selectActiveFile(next);
        const markerStillExists =
          state.selectedMarkerId &&
          active?.markers.some((m) => m.id === state.selectedMarkerId);
        return {
          snapshot: next,
          selectedMarkerId: markerStillExists ? state.selectedMarkerId : null,
        };
      });
    },

    initSync: async () => {
      const unlisten = await events.mediaStateChangedEvent.listen((event) => {
        get().applySnapshot(event.payload);
      });
      try {
        const initial = unwrap(await commands.mediaGetSnapshot());
        get().applySnapshot(initial);
      } catch (err) {
        notify.error(err instanceof Error ? err.message : String(err));
      }
      return unlisten;
    },

    importFiles: async (paths) => {
      if (paths.length === 0) return;
      set({ isImporting: true });
      try {
        const next = unwrap(await commands.mediaImportFiles(paths));
        get().applySnapshot(next);
      } catch (err) {
        notify.error(err instanceof Error ? err.message : String(err), 'Import Failed');
      } finally {
        set({ isImporting: false });
      }
    },

    relinkFile: async (fileId, path) => {
      await runCommand(() => commands.mediaRelinkFile(fileId, path));
    },

    removeFile: async (fileId) => {
      await runCommand(() => commands.mediaRemoveFile(fileId));
    },

    setActiveFile: async (fileId) => {
      await runCommand(() => commands.mediaSetActiveFile(fileId));
    },

    selectClips: async (clipIds) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaSelectClips(active.id, clipIds));
    },

    moveClip: async (clipId, startMs) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaMoveClip(active.id, clipId, Math.max(0, Math.round(startMs))));
    },

    trimClipStart: async (clipId, inPointMs) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaTrimClipStart(active.id, clipId, Math.max(0, Math.round(inPointMs))));
    },

    trimClipEnd: async (clipId, outPointMs) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaTrimClipEnd(active.id, clipId, Math.max(0, Math.round(outPointMs))));
    },

    splitSelectedClip: async (playheadMs) => {
      const active = selectActiveFile(get().snapshot);
      const clipId = active?.selectedClipIds[0];
      if (!active || !clipId) return;
      await runCommand(() => commands.mediaSplitClip(active.id, clipId, Math.max(0, Math.round(playheadMs))));
    },

    deleteSelectedClips: async () => {
      const active = selectActiveFile(get().snapshot);
      if (!active || active.selectedClipIds.length === 0) return;
      await runCommand(() => commands.mediaDeleteClips(active.id, active.selectedClipIds));
    },

    toggleTrackMuted: async () => {
      const active = selectActiveFile(get().snapshot);
      if (!active || active.clips.length === 0) return;
      const allMuted = active.clips.every((c) => c.muted);
      await runCommand(() => commands.mediaSetClipsMuted(active.id, [], !allMuted));
    },

    addMarker: async (rect = null) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaAddMarker(active.id, rect));
    },

    updateMarker: async (markerId, rect) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      // Optimistic local update prevents snap-back flicker during async IPC round-trip.
      patchActiveFileLocal((file) => ({
        ...file,
        markers: file.markers.map((m) =>
          m.id === markerId
            ? { ...m, x: rect.x, y: rect.y, width: rect.width, height: rect.height }
            : m,
        ),
      }));
      await runCommand(() => commands.mediaUpdateMarker(active.id, markerId, rect));
    },

    removeMarker: async (markerId) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaRemoveMarker(active.id, markerId));
    },

    clearMarkers: async () => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaClearMarkers(active.id));
    },

    undo: async () => {
      const active = selectActiveFile(get().snapshot);
      if (!active || !active.canUndo) return;
      await runCommand(() => commands.mediaUndo(active.id));
    },

    redo: async () => {
      const active = selectActiveFile(get().snapshot);
      if (!active || !active.canRedo) return;
      await runCommand(() => commands.mediaRedo(active.id));
    },

    setZoom: (zoom) => {
      const updated = patchActiveFileLocal((file) => ({ ...file, zoom }));
      if (updated) {
        void commands.mediaUpdateViewportPrefs(updated.id, null, updated.zoom, null, null);
      }
    },

    setPreviewMuted: (muted) => {
      const updated = patchActiveFileLocal((file) => ({ ...file, previewMuted: muted }));
      if (updated) {
        void commands.mediaUpdateViewportPrefs(updated.id, null, null, updated.previewMuted, null);
      }
    },

    setPreviewVolume: (volume) => {
      const updated = patchActiveFileLocal((file) => ({ ...file, previewVolume: volume }));
      if (updated) {
        void commands.mediaUpdateViewportPrefs(updated.id, null, null, null, updated.previewVolume);
      }
    },

    syncPlayheadToHub: (fileId, playheadMs) => {
      void commands.mediaUpdateViewportPrefs(fileId, Math.max(0, Math.round(playheadMs)), null, null, null);
    },
  };
});
