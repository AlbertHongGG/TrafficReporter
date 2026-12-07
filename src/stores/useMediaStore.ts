import { create } from 'zustand';
import {
  commands,
  events,
  type AppError,
  type MarkerRect,
  type MediaFile,
  type MediaWorkspaceSnapshot,
} from '../bindings/tauri';

type SpectaResult<T, E> = { status: 'ok'; data: T } | { status: 'error'; error: E };

function formatAppError(error: AppError): string {
  return error.message;
}

function unwrap<T>(result: SpectaResult<T, AppError>): T {
  if (result.status === 'error') {
    throw new Error(formatAppError(result.error));
  }
  return result.data;
}

export function selectActiveFile(snapshot: MediaWorkspaceSnapshot): MediaFile | null {
  if (!snapshot.activeFileId) return null;
  return snapshot.files.find((f) => f.id === snapshot.activeFileId) ?? null;
}

interface MediaStoreState {
  snapshot: MediaWorkspaceSnapshot;
  noticeMessage: string | null;
  isImporting: boolean;

  setNotice: (message: string | null) => void;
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
  setMarker: (marker: MarkerRect | null) => Promise<void>;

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
      set({ noticeMessage: err instanceof Error ? err.message : String(err) });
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
    noticeMessage: null,
    isImporting: false,

    setNotice: (message) => set({ noticeMessage: message }),

    applySnapshot: (next) => {
      set((state) => {
        if (next.revision < state.snapshot.revision) return state;
        return { snapshot: next };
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
        set({ noticeMessage: err instanceof Error ? err.message : String(err) });
      }
      return unlisten;
    },

    importFiles: async (paths) => {
      if (paths.length === 0) return;
      set({ isImporting: true, noticeMessage: null });
      try {
        const next = unwrap(await commands.mediaImportFiles(paths));
        get().applySnapshot(next);
      } catch (err) {
        set({ noticeMessage: err instanceof Error ? err.message : String(err) });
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

    setMarker: async (marker) => {
      const active = selectActiveFile(get().snapshot);
      if (!active) return;
      await runCommand(() => commands.mediaSetMarker(active.id, marker));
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
