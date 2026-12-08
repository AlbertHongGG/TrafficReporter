import { save } from '@tauri-apps/plugin-dialog';
import { create } from 'zustand';
import {
  commands,
  type CompressionPreset,
  type ExportProgressPayload,
  type ImageFormat,
  type MediaFile,
  type ResolutionCap,
  type VideoCodec,
  type VideoFormat,
} from '../../bindings/tauri';
import { notify } from '../notifications/useNotificationStore';

export type ExportMode = 'video' | 'frame';
export type ExportStatus = 'idle' | 'running' | 'done' | 'error';

export function activeExtension(
  mode: ExportMode,
  videoFormat: VideoFormat,
  imageFormat: ImageFormat,
): string {
  return mode === 'video' ? videoFormat : imageFormat;
}

export function replaceFileExtension(path: string, ext: string): string {
  if (!path) return '';
  const slash = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));
  const dot = path.lastIndexOf('.');
  if (dot <= slash) return `${path}.${ext}`;
  return `${path.slice(0, dot)}.${ext}`;
}

export function suggestedFilename(fileName: string, ext: string): string {
  const slash = Math.max(fileName.lastIndexOf('/'), fileName.lastIndexOf('\\'));
  const base = slash >= 0 ? fileName.slice(slash + 1) : fileName;
  const dot = base.lastIndexOf('.');
  const stem = dot > 0 ? base.slice(0, dot) : base;
  return `${stem || 'export'}.${ext}`;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

interface ExportStoreState {
  mode: ExportMode;
  videoFormat: VideoFormat;
  videoCodec: VideoCodec;
  videoQuality: CompressionPreset;
  resolution: ResolutionCap;
  imageFormat: ImageFormat;
  imageQuality: CompressionPreset;
  includeMarkers: boolean;
  outputPath: string;
  status: ExportStatus;
  progress: ExportProgressPayload;
  lastBytes: number | null;
  errorMessage: string | null;

  setMode: (mode: ExportMode) => void;
  setVideoFormat: (format: VideoFormat) => void;
  setVideoCodec: (codec: VideoCodec) => void;
  setVideoQuality: (quality: CompressionPreset) => void;
  setResolution: (resolution: ResolutionCap) => void;
  setImageFormat: (format: ImageFormat) => void;
  setImageQuality: (quality: CompressionPreset) => void;
  setIncludeMarkers: (include: boolean) => void;
  setOutputPath: (path: string) => void;
  setProgress: (payload: ExportProgressPayload) => void;
  pickOutputPath: (file: MediaFile) => Promise<string | null>;
  startExport: (file: MediaFile) => Promise<void>;
  cancelExport: () => Promise<void>;
}

const DEFAULT_PROGRESS: ExportProgressPayload = {
  phase: 'idle',
  progress: 0,
  detail: '',
};

export const useExportStore = create<ExportStoreState>((set, get) => ({
  mode: 'video',
  videoFormat: 'mp4',
  videoCodec: 'h264',
  videoQuality: 'balanced',
  resolution: 'original',
  imageFormat: 'jpg',
  imageQuality: 'balanced',
  includeMarkers: true,
  outputPath: '',
  status: 'idle',
  progress: DEFAULT_PROGRESS,
  lastBytes: null,
  errorMessage: null,

  setMode: (mode) =>
    set((s) => ({
      mode,
      outputPath: replaceFileExtension(s.outputPath, activeExtension(mode, s.videoFormat, s.imageFormat)),
      status: s.status === 'running' ? s.status : 'idle',
      errorMessage: null,
    })),

  setVideoFormat: (videoFormat) =>
    set((s) => ({
      videoFormat,
      outputPath: s.mode === 'video' ? replaceFileExtension(s.outputPath, videoFormat) : s.outputPath,
    })),

  setVideoCodec: (videoCodec) => set({ videoCodec }),
  setVideoQuality: (videoQuality) => set({ videoQuality }),
  setResolution: (resolution) => set({ resolution }),

  setImageFormat: (imageFormat) =>
    set((s) => ({
      imageFormat,
      outputPath: s.mode === 'frame' ? replaceFileExtension(s.outputPath, imageFormat) : s.outputPath,
    })),

  setImageQuality: (imageQuality) => set({ imageQuality }),
  setIncludeMarkers: (includeMarkers) => set({ includeMarkers }),
  setOutputPath: (outputPath) => set({ outputPath }),
  setProgress: (progress) => set({ progress }),

  pickOutputPath: async (file) => {
    const s = get();
    const ext = activeExtension(s.mode, s.videoFormat, s.imageFormat);
    const selected = await save({
      title: s.mode === 'video' ? 'Export Video' : 'Export Frame',
      defaultPath: s.outputPath || suggestedFilename(file.name, ext),
      filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
    });
    if (!selected) return null;
    const normalized = selected.toLowerCase().endsWith(`.${ext}`) ? selected : `${selected}.${ext}`;
    set({ outputPath: normalized });
    return normalized;
  },

  startExport: async (file) => {
    const s = get();
    if (s.status === 'running') return;

    const ext = activeExtension(s.mode, s.videoFormat, s.imageFormat);
    let targetPath = s.outputPath.trim();
    if (!targetPath) {
      const picked = await s.pickOutputPath(file);
      if (!picked) return;
      targetPath = picked;
    } else if (!targetPath.toLowerCase().endsWith(`.${ext}`)) {
      targetPath = replaceFileExtension(targetPath, ext);
      set({ outputPath: targetPath });
    }

    set({
      status: 'running',
      lastBytes: null,
      errorMessage: null,
      progress: { phase: 'prepare', progress: 0.02, detail: 'Preparing...' },
    });

    const res =
      s.mode === 'video'
        ? await commands.exportVideo({
            fileId: file.id,
            outputPath: targetPath,
            format: s.videoFormat,
            codec: s.videoCodec,
            quality: s.videoQuality,
            resolution: s.resolution,
          })
        : await commands.exportFrame({
            fileId: file.id,
            outputPath: targetPath,
            format: s.imageFormat,
            quality: s.imageQuality,
            includeMarkers: s.includeMarkers,
          });

    if (res.status === 'error') {
      const msg = res.error.message;
      const isCancelled = msg.toLowerCase().includes('cancelled');
      set({
        status: isCancelled ? 'idle' : 'error',
        errorMessage: isCancelled ? null : msg,
        progress: DEFAULT_PROGRESS,
      });
      if (isCancelled) {
        notify.info('Export cancelled');
      } else {
        notify.error(msg, 'Export Failed');
      }
      return;
    }

    set({
      status: 'done',
      lastBytes: res.data.bytesWritten,
      progress: { phase: 'done', progress: 1, detail: 'Completed' },
    });
    notify.success(`Saved (${formatBytes(res.data.bytesWritten)})`, 'Export Complete');
  },

  cancelExport: async () => {
    await commands.exportCancel();
  },
}));
