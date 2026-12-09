import { create } from 'zustand';
import {
  commands,
  events,
  type LprEngineStatus,
  type LprProfile,
  type LprSessionSnapshot,
  type MediaFile,
} from '../../bindings/tauri';
import { notify } from '../notifications/useNotificationStore';
import { resolveCurrentSourceMs, resolveSelectedClipRange } from './lprHelpers';

export type PlateTab = 'targets' | 'candidates' | 'evidence';

interface LprProgressState {
  active: boolean;
  stage: string;
  progress: number;
  message: string;
}

interface LprStoreState {
  activeFile: MediaFile | null;
  playheadMs: number;
  engineStatus: LprEngineStatus | null;
  checkingEngine: boolean;
  snapshot: LprSessionSnapshot | null;
  profile: LprProfile;
  activeTab: PlateTab;
  rangeStartMs: number | null; // Always stored in SourceTimeMs
  rangeEndMs: number | null;   // Always stored in SourceTimeMs
  progress: LprProgressState;

  initialize: () => Promise<() => void>;
  checkEngine: () => Promise<void>;
  setProfile: (profile: LprProfile) => void;
  setActiveTab: (tab: PlateTab) => void;
  setRangeFromClip: () => void;
  setRangeIn: () => void;
  setRangeOut: () => void;
  clearRange: () => void;
  scanTargets: () => Promise<void>;
  selectTarget: (targetId: string | null) => Promise<void>;
  analyzeFrame: () => Promise<void>;
  analyzeRange: () => Promise<void>;
  selectCandidate: (plate: string) => Promise<void>;
  cancelTask: () => Promise<void>;
  resetSession: () => Promise<void>;
  seekMainPlayer: (sourceTimeMs: number) => Promise<void>;
}

const IDLE_PROGRESS: LprProgressState = {
  active: false,
  stage: 'idle',
  progress: 0,
  message: '',
};

export const useLprStore = create<LprStoreState>((set, get) => ({
  activeFile: null,
  playheadMs: 0,
  engineStatus: null,
  checkingEngine: false,
  snapshot: null,
  profile: 'balanced',
  activeTab: 'targets',
  rangeStartMs: null,
  rangeEndMs: null,
  progress: IDLE_PROGRESS,

  initialize: async () => {
    const mediaRes = await commands.mediaGetSnapshot();
    if (mediaRes.status === 'ok') {
      const files = mediaRes.data.files;
      const active = files.find((f) => f.id === mediaRes.data.activeFileId) ?? files[0] ?? null;
      set({ activeFile: active, playheadMs: active?.playheadMs ?? 0 });
      const snapRes = await commands.lprGetSnapshot(active?.id ?? null);
      if (snapRes.status === 'ok') {
        set({ snapshot: snapRes.data });
      }
    }

    void get().checkEngine();

    const unlistenMedia = await events.mediaStateChangedEvent.listen(async ({ payload }) => {
      const prevId = get().activeFile?.id ?? null;
      const active =
        payload.files.find((f) => f.id === payload.activeFileId) ?? payload.files[0] ?? null;
      const nextId = active?.id ?? null;
      const fileChanged = prevId !== nextId;
      set({
        activeFile: active,
        playheadMs: active?.playheadMs ?? 0,
        ...(fileChanged
          ? { rangeStartMs: null, rangeEndMs: null, snapshot: null, progress: IDLE_PROGRESS }
          : {}),
      });
      if (fileChanged) {
        const snapRes = await commands.lprGetSnapshot(nextId);
        if (snapRes.status === 'ok' && get().activeFile?.id === nextId) {
          set({ snapshot: snapRes.data });
        }
      }
    });

    const unlistenPlayhead = await events.playheadSyncedEvent.listen(({ payload }) => {
      if (get().activeFile?.id === payload.fileId) {
        set({ playheadMs: payload.playheadMs });
      }
    });

    const unlistenState = await events.lprStateChangedEvent.listen(({ payload }) => {
      const currentFileId = get().activeFile?.id ?? null;
      if (payload.fileId && payload.fileId === currentFileId) {
        set({ snapshot: payload });
      }
    });

    const unlistenProgress = await events.lprProgressEvent.listen(({ payload }) => {
      const currentFileId = get().activeFile?.id ?? null;
      if (!payload.fileId || payload.fileId === currentFileId) {
        set({ progress: payload });
      }
    });

    return () => {
      unlistenMedia();
      unlistenPlayhead();
      unlistenState();
      unlistenProgress();
    };
  },

  checkEngine: async () => {
    set({ checkingEngine: true });
    const res = await commands.lprCheckEngine();
    set({ checkingEngine: false });
    if (res.status === 'ok') {
      set({ engineStatus: res.data });
    } else {
      set({
        engineStatus: {
          ready: false,
          device: 'offline',
          gpuAvailable: false,
          pythonVersion: '-',
          message: res.error.message,
        },
      });
    }
  },

  setProfile: (profile) => set({ profile }),
  setActiveTab: (activeTab) => set({ activeTab }),

  setRangeFromClip: () => {
    const range = resolveSelectedClipRange(get().activeFile);
    if (range) set({ rangeStartMs: range.startMs, rangeEndMs: range.endMs });
  },

  setRangeIn: () => {
    const { activeFile, playheadMs, rangeEndMs } = get();
    const sourceMs = resolveCurrentSourceMs(activeFile, playheadMs);
    if (sourceMs === null) {
      notify.warning('Move playhead onto a video clip');
      return;
    }
    set({
      rangeStartMs: sourceMs,
      rangeEndMs: rangeEndMs !== null && rangeEndMs <= sourceMs ? null : rangeEndMs,
    });
  },

  setRangeOut: () => {
    const { activeFile, playheadMs, rangeStartMs } = get();
    const sourceMs = resolveCurrentSourceMs(activeFile, playheadMs);
    if (sourceMs === null) {
      notify.warning('Move playhead onto a video clip');
      return;
    }
    if (rangeStartMs !== null && sourceMs <= rangeStartMs) {
      notify.warning('Out point must be after In point');
      return;
    }
    set({ rangeEndMs: sourceMs });
  },

  clearRange: () => set({ rangeStartMs: null, rangeEndMs: null }),

  scanTargets: async () => {
    const activeFile = get().activeFile;
    if (!activeFile) return;
    const sourceMs = resolveCurrentSourceMs(activeFile, get().playheadMs);
    if (sourceMs === null) {
      notify.warning('Move playhead onto a video clip');
      return;
    }
    const fileId = activeFile.id;
    const res = await commands.lprScanTargets(fileId, sourceMs);
    if (res.status === 'ok') {
      if (get().activeFile?.id === fileId) set({ snapshot: res.data, activeTab: 'targets' });
    } else if (res.error.message !== 'Cancelled by user') {
      notify.error(res.error.message);
    }
  },

  selectTarget: async (targetId) => {
    const fileId = get().activeFile?.id;
    if (!fileId) return;
    const res = await commands.lprSelectTarget(fileId, targetId);
    if (res.status === 'ok' && get().activeFile?.id === fileId) set({ snapshot: res.data });
  },

  analyzeFrame: async () => {
    const { activeFile, playheadMs, profile } = get();
    if (!activeFile) return;
    const sourceMs = resolveCurrentSourceMs(activeFile, playheadMs);
    if (sourceMs === null) {
      notify.warning('Move playhead onto a video clip');
      return;
    }
    const fileId = activeFile.id;
    const res = await commands.lprAnalyzeFrame(fileId, sourceMs, profile);
    if (res.status === 'ok') {
      if (get().activeFile?.id === fileId) {
        set({
          snapshot: res.data,
          activeTab: res.data.evidence.length > 0 ? 'evidence' : 'candidates',
        });
      }
    } else if (res.error.message !== 'Cancelled by user') {
      notify.error(res.error.message);
    }
  },

  analyzeRange: async () => {
    const { activeFile, rangeStartMs, rangeEndMs, profile } = get();
    if (!activeFile || rangeStartMs === null || rangeEndMs === null) return;
    const fileId = activeFile.id;
    const res = await commands.lprAnalyzeInterval(fileId, rangeStartMs, rangeEndMs, profile);
    if (res.status === 'ok') {
      if (get().activeFile?.id === fileId) {
        set({
          snapshot: res.data,
          activeTab: res.data.evidence.length > 0 ? 'evidence' : 'candidates',
        });
      }
    } else if (res.error.message !== 'Cancelled by user') {
      notify.error(res.error.message);
    }
  },

  selectCandidate: async (plate) => {
    const fileId = get().activeFile?.id;
    if (!fileId) return;
    const res = await commands.lprSelectCandidate(fileId, plate);
    if (res.status === 'ok' && get().activeFile?.id === fileId) set({ snapshot: res.data });
  },

  cancelTask: async () => {
    await commands.lprCancelTask();
  },

  resetSession: async () => {
    const fileId = get().activeFile?.id;
    if (!fileId) return;
    const res = await commands.lprResetSession(fileId);
    if (res.status === 'ok' && get().activeFile?.id === fileId) set({ snapshot: res.data });
  },

  seekMainPlayer: async (sourceTimeMs) => {
    const fileId = get().activeFile?.id;
    if (!fileId) return;
    const res = await commands.lprSeekMainPlayer(fileId, Math.max(0, Math.round(sourceTimeMs)));
    if (res.status === 'error') notify.warning(res.error.message);
  },
}));
