import { save } from '@tauri-apps/plugin-dialog';
import { create } from 'zustand';
import {
  commands,
  events,
  type AiProviderStatus,
  type AiSessionSnapshot,
  type LprSessionSnapshot,
  type MediaFile,
} from '../../bindings/tauri';
import { resolveCurrentSourceMs } from '../lpr/lprHelpers';
import { notify } from '../notifications/useNotificationStore';

interface AiProgressState {
  active: boolean;
  progress: number;
  message: string;
}

interface AiStoreState {
  initialized: boolean;
  activeFile: MediaFile | null;
  playheadMs: number;
  lprSnapshot: LprSessionSnapshot | null;
  providerStatus: AiProviderStatus | null;
  checkingStatus: boolean;
  snapshot: AiSessionSnapshot | null;
  prompt: string;
  scanningTargets: boolean;
  progress: AiProgressState;

  initialize: () => Promise<() => void>;
  checkStatus: () => Promise<void>;
  setPrompt: (prompt: string) => void;
  scanTargetsAtPlayhead: () => Promise<void>;
  runEvidence: () => Promise<void>;
  selectViolation: (violationId: string) => Promise<void>;
  cancelTask: () => Promise<void>;
  resetSession: () => Promise<void>;
  seekMainPlayer: (sourceTimeMs: number) => Promise<void>;
  saveKeyframe: (sourcePath: string, defaultName: string) => Promise<void>;
}

const IDLE_PROGRESS: AiProgressState = { active: false, progress: 0, message: '' };

export const useAiStore = create<AiStoreState>((set, get) => ({
  initialized: false,
  activeFile: null,
  playheadMs: 0,
  lprSnapshot: null,
  providerStatus: null,
  checkingStatus: false,
  snapshot: null,
  prompt: '',
  scanningTargets: false,
  progress: IDLE_PROGRESS,

  initialize: async () => {
    try {
      const mediaRes = await commands.mediaGetSnapshot();
      if (mediaRes.status === 'ok') {
        const files = mediaRes.data.files;
        const active = files.find((f) => f.id === mediaRes.data.activeFileId) ?? files[0] ?? null;
        const fid = active?.id ?? null;
        set({ activeFile: active, playheadMs: active?.playheadMs ?? 0 });
        const [lprRes, aiRes] = await Promise.all([
          commands.lprGetSnapshot(fid),
          commands.aiGetSnapshot(fid),
        ]);
        if (lprRes.status === 'ok') set({ lprSnapshot: lprRes.data });
        if (aiRes.status === 'ok') {
          set({ snapshot: aiRes.data, prompt: aiRes.data.prompt });
        }
      }
    } finally {
      set({ initialized: true });
    }

    void get().checkStatus();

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
          ? { lprSnapshot: null, snapshot: null, prompt: '', progress: IDLE_PROGRESS }
          : {}),
      });
      if (fileChanged) {
        const [lprRes, aiRes] = await Promise.all([
          commands.lprGetSnapshot(nextId),
          commands.aiGetSnapshot(nextId),
        ]);
        if (get().activeFile?.id === nextId) {
          if (lprRes.status === 'ok') set({ lprSnapshot: lprRes.data });
          if (aiRes.status === 'ok') set({ snapshot: aiRes.data, prompt: aiRes.data.prompt });
        }
      }
    });

    const unlistenPlayhead = await events.playheadSyncedEvent.listen(({ payload }) => {
      if (get().activeFile?.id === payload.fileId) set({ playheadMs: payload.playheadMs });
    });

    const unlistenLpr = await events.lprStateChangedEvent.listen(({ payload }) => {
      if (payload.fileId && payload.fileId === get().activeFile?.id) {
        set({ lprSnapshot: payload });
      }
    });

    const unlistenAiState = await events.aiStateChangedEvent.listen(({ payload }) => {
      if (payload.fileId && payload.fileId === get().activeFile?.id) {
        set({ snapshot: payload });
      }
    });

    const unlistenAiProgress = await events.aiProgressEvent.listen(({ payload }) => {
      if (!payload.fileId || payload.fileId === get().activeFile?.id) {
        set({ progress: payload });
      }
    });

    return () => {
      unlistenMedia();
      unlistenPlayhead();
      unlistenLpr();
      unlistenAiState();
      unlistenAiProgress();
    };
  },

  checkStatus: async () => {
    set({ checkingStatus: true });
    const res = await commands.aiCheckStatus();
    set({ checkingStatus: false });
    if (res.status === 'ok') set({ providerStatus: res.data });
  },

  setPrompt: (prompt) => set({ prompt }),

  scanTargetsAtPlayhead: async () => {
    const { activeFile, playheadMs } = get();
    if (!activeFile) return;
    const sourceMs = resolveCurrentSourceMs(activeFile, playheadMs);
    if (sourceMs === null) {
      notify.warning('Move playhead onto a video clip');
      return;
    }
    const fileId = activeFile.id;
    set({ scanningTargets: true });
    const res = await commands.lprScanTargets(fileId, sourceMs);
    set({ scanningTargets: false });
    if (res.status === 'ok') {
      if (get().activeFile?.id === fileId) set({ lprSnapshot: res.data });
      if (res.data.targets.length === 0) {
        notify.info('No vehicle targets detected on current frame');
      }
    } else if (res.error.message !== 'Cancelled by user') {
      notify.error(res.error.message);
    }
  },

  runEvidence: async () => {
    const { activeFile, prompt } = get();
    if (!activeFile) return;
    const fileId = activeFile.id;
    const res = await commands.aiRunEvidence(fileId, prompt.trim());
    if (res.status === 'ok') {
      if (get().activeFile?.id === fileId) set({ snapshot: res.data });
    } else if (res.error.message !== 'Cancelled by user') {
      notify.error(res.error.message);
    }
  },

  selectViolation: async (violationId) => {
    const fileId = get().activeFile?.id;
    if (!fileId) return;
    const res = await commands.aiSelectViolation(fileId, violationId);
    if (res.status === 'ok' && get().activeFile?.id === fileId) set({ snapshot: res.data });
  },

  cancelTask: async () => {
    await commands.aiCancelTask();
  },

  resetSession: async () => {
    const fileId = get().activeFile?.id;
    if (!fileId) return;
    const res = await commands.aiResetSession(fileId);
    if (res.status === 'ok' && get().activeFile?.id === fileId) {
      set({ snapshot: res.data, prompt: '' });
    }
  },

  seekMainPlayer: async (sourceTimeMs) => {
    const fileId = get().activeFile?.id;
    if (!fileId) return;
    const res = await commands.lprSeekMainPlayer(fileId, Math.max(0, Math.round(sourceTimeMs)));
    if (res.status === 'error') notify.warning(res.error.message);
  },

  saveKeyframe: async (sourcePath, defaultName) => {
    const selected = await save({
      title: 'Save Evidence Frame',
      defaultPath: defaultName,
      filters: [{ name: 'JPEG Image', extensions: ['jpg', 'jpeg'] }],
    });
    if (!selected) return;
    const dest = selected.toLowerCase().endsWith('.jpg') ? selected : `${selected}.jpg`;
    const res = await commands.aiSaveKeyframe(sourcePath, dest);
    if (res.status === 'ok') {
      notify.success('Evidence image saved');
    } else {
      notify.error(res.error.message);
    }
  },
}));
