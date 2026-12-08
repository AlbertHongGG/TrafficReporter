import React, { useEffect, useState } from 'react';
import { Clock, Film, Monitor } from 'lucide-react';
import { events } from '../../bindings/tauri';
import { selectActiveFile, useMediaStore } from '../../stores/useMediaStore';
import { formatPreciseTime, getTimelineDurationMs } from '../timeline/timelineMath';
import { ExportActionButton } from './ExportActionButton';
import { FrameSettingsForm } from './FrameSettingsForm';
import { OutputPathField } from './OutputPathField';
import { VideoSettingsForm } from './VideoSettingsForm';
import { normalizeResolutionCap } from './resolutionOptions';
import { useExportStore } from './useExportStore';
import styles from './ExportConsole.module.css';

export const ExportConsoleWindow: React.FC = () => {
  const snapshot = useMediaStore((s) => s.snapshot);
  const initSync = useMediaStore((s) => s.initSync);

  const mode = useExportStore((s) => s.mode);
  const status = useExportStore((s) => s.status);
  const resolution = useExportStore((s) => s.resolution);
  const setResolution = useExportStore((s) => s.setResolution);
  const setProgress = useExportStore((s) => s.setProgress);

  const activeFile = selectActiveFile(snapshot);
  const [livePlayhead, setLivePlayhead] = useState<{ fileId: string; ms: number } | null>(null);

  useEffect(() => {
    let mounted = true;
    let unlistenMedia: (() => void) | undefined;
    let unlistenPlayhead: (() => void) | undefined;
    let unlistenProgress: (() => void) | undefined;

    void initSync().then((fn) => {
      if (mounted) unlistenMedia = fn;
      else fn();
    });

    void events.playheadSyncedEvent
      .listen((e) => {
        if (mounted) setLivePlayhead({ fileId: e.payload.fileId, ms: e.payload.playheadMs });
      })
      .then((fn) => {
        if (mounted) unlistenPlayhead = fn;
        else fn();
      });

    void events.exportProgressEvent
      .listen((e) => {
        if (mounted) setProgress(e.payload);
      })
      .then((fn) => {
        if (mounted) unlistenProgress = fn;
        else fn();
      });

    return () => {
      mounted = false;
      unlistenMedia?.();
      unlistenPlayhead?.();
      unlistenProgress?.();
    };
  }, [initSync, setProgress]);

  useEffect(() => {
    if (!activeFile) return;
    const normalized = normalizeResolutionCap(resolution, activeFile.width, activeFile.height);
    if (normalized !== resolution) {
      setResolution(normalized);
    }
  }, [activeFile, resolution, setResolution]);

  const displayedPlayheadMs =
    activeFile && livePlayhead?.fileId === activeFile.id
      ? livePlayhead.ms
      : (activeFile?.playheadMs ?? 0);

  const isRunning = status === 'running';
  const durationMs = activeFile ? getTimelineDurationMs(activeFile.clips) : 0;

  return (
    <div className={styles.consoleShell}>
      <div className={styles.consoleBody}>
        {!activeFile ? (
          <div className={styles.emptyState}>
            <Film size={32} />
            <span>Import a video in the main window to begin exporting.</span>
          </div>
        ) : (
          <>
            <div className={styles.mediaHero}>
              <h1 className={styles.mediaName}>{activeFile.name}</h1>
              <div className={styles.metaPills}>
                <span className={styles.metaPill}>
                  <Monitor size={13} />
                  {activeFile.width}×{activeFile.height}
                </span>
                <span className={styles.metaPill}>
                  <Clock size={13} />
                  {mode === 'video'
                    ? formatPreciseTime(durationMs)
                    : `@ ${formatPreciseTime(displayedPlayheadMs)}`}
                </span>
              </div>
            </div>

            <div className={styles.formStack}>
              {mode === 'video' ? (
                <VideoSettingsForm file={activeFile} disabled={isRunning} />
              ) : (
                <FrameSettingsForm disabled={isRunning} />
              )}
              <OutputPathField file={activeFile} disabled={isRunning} />
            </div>

            <ExportActionButton file={activeFile} />
          </>
        )}
      </div>
    </div>
  );
};
