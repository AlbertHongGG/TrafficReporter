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
import { resolveSelectedClipRange } from './lprHelpers';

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
  rangeStartMs: number | null;
  rangeEndMs: number | null;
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
  seekMainPlayer: (timeMs: number) => Promise<void>;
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
      set({
        activeFile: active,
        playheadMs: active?.playheadMs ?? 0,
        ...(prevId !== (active?.id ?? null) ? { rangeStartMs: null, rangeEndMs: null } : {}),
      });
      if (prevId !== (active?.id ?? null)) {
        const snapRes = await commands.lprGetSnapshot(active?.id ?? null);
        if (snapRes.status === 'ok') set({ snapshot: snapRes.data });
      }
    });

    const unlistenPlayhead = await events.playheadSyncedEvent.listen(({ payload }) => {
      if (get().activeFile?.id === payload.fileId) {
        set({ playheadMs: payload.playheadMs });
      }
    });

    const unlistenState = await events.lprStateChangedEvent.listen(({ payload }) => {
      const currentFileId = get().activeFile?.id ?? null;
      if (!payload.fileId || payload.fileId === currentFileId) {
        set({ snapshot: payload });
      }
    });

    const unlistenProgress = await events.lprProgressEvent.listen(({ payload }) => {
      set({ progress: payload });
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
    const { playheadMs, rangeEndMs } = get();
    set({
      rangeStartMs: playheadMs,
      rangeEndMs: rangeEndMs !== null && rangeEndMs <= playheadMs ? null : rangeEndMs,
    });
  },

  setRangeOut: () => {
    const { playheadMs, rangeStartMs } = get();
    if (rangeStartMs !== null && playheadMs <= rangeStartMs) {
      notify.warning('Out point must be after In point');
      return;
    }
    set({ rangeEndMs: playheadMs });
  },

  clearRange: () => set({ rangeStartMs: null, rangeEndMs: null }),

  scanTargets: async () => {
    const { activeFile, playheadMs } = get();
    if (!activeFile) return;
    const res = await commands.lprScanTargets(activeFile.id, playheadMs);
    if (res.status === 'ok') {
      set({ snapshot: res.data, activeTab: 'targets' });
    } else {
      notify.error(res.error.message);
    }
  },

  selectTarget: async (targetId) => {
    const { activeFile } = get();
    if (!activeFile) return;
    const res = await commands.lprSelectTarget(activeFile.id, targetId);
    if (res.status === 'ok') set({ snapshot: res.data });
  },

  analyzeFrame: async () => {
    const { activeFile, playheadMs, profile } = get();
    if (!activeFile) return;
    const res = await commands.lprAnalyzeFrame(activeFile.id, playheadMs, profile);
    if (res.status === 'ok') {
      set({
        snapshot: res.data,
        activeTab: res.data.evidence.length > 0 ? 'evidence' : 'candidates',
      });
    } else if (res.error.message !== 'Cancelled by user') {
      notify.error(res.error.message);
    }
  },

  analyzeRange: async () => {
    const { activeFile, rangeStartMs, rangeEndMs, profile } = get();
    if (!activeFile || rangeStartMs === null || rangeEndMs === null) return;
    const res = await commands.lprAnalyzeInterval(activeFile.id, rangeStartMs, rangeEndMs, profile);
    if (res.status === 'ok') {
      set({
        snapshot: res.data,
        activeTab: res.data.evidence.length > 0 ? 'evidence' : 'candidates',
      });
    } else if (res.error.message !== 'Cancelled by user') {
      notify.error(res.error.message);
    }
  },

  selectCandidate: async (plate) => {
    const { activeFile } = get();
    if (!activeFile) return;
    const res = await commands.lprSelectCandidate(activeFile.id, plate);
    if (res.status === 'ok') set({ snapshot: res.data });
  },

  cancelTask: async () => {
    await commands.lprCancelTask();
  },

  resetSession: async () => {
    const { activeFile } = get();
    if (!activeFile) return;
    const res = await commands.lprResetSession(activeFile.id);
    if (res.status === 'ok') set({ snapshot: res.data });
  },

  seekMainPlayer: async (timeMs) => {
    const { activeFile } = get();
    if (!activeFile) return;
    await commands.lprSeekMainPlayer(activeFile.id, Math.max(0, Math.round(timeMs)));
  },
}));
