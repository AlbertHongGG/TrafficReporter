import React, { useEffect, useState } from 'react';
import { Film } from 'lucide-react';
import { events } from '../../bindings/tauri';
import { SegmentedControl } from '../../components/ui/SegmentedControl';
import { selectActiveFile, useMediaStore } from '../../stores/useMediaStore';
import { ExportActionFooter } from './ExportActionFooter';
import { ExportContextStrip } from './ExportContextStrip';
import { FrameSettingsForm } from './FrameSettingsForm';
import { OutputPathField } from './OutputPathField';
import { VideoSettingsForm } from './VideoSettingsForm';
import { type ExportMode, useExportStore } from './useExportStore';
import styles from './ExportConsole.module.css';

const MODE_OPTIONS = [
  { value: 'video', label: 'Video' },
  { value: 'frame', label: 'Frame' },
] as const;

export const ExportConsoleWindow: React.FC = () => {
  const snapshot = useMediaStore((s) => s.snapshot);
  const initSync = useMediaStore((s) => s.initSync);

  const mode = useExportStore((s) => s.mode);
  const status = useExportStore((s) => s.status);
  const setMode = useExportStore((s) => s.setMode);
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

  const displayedPlayheadMs =
    activeFile && livePlayhead?.fileId === activeFile.id
      ? livePlayhead.ms
      : (activeFile?.playheadMs ?? 0);

  const isRunning = status === 'running';

  return (
    <div className={styles.consoleShell}>
      <div className={styles.consoleBody}>
        <SegmentedControl<ExportMode>
          fullWidth
          disabled={isRunning}
          options={MODE_OPTIONS}
          value={mode}
          onChange={setMode}
          ariaLabel="Export mode"
        />

        {!activeFile ? (
          <div className={styles.emptyState}>
            <Film size={28} />
            <span>Import a video in the main window to begin exporting.</span>
          </div>
        ) : (
          <>
            <ExportContextStrip
              file={activeFile}
              mode={mode}
              livePlayheadMs={displayedPlayheadMs}
            />

            <div className={styles.settingsCard}>
              {mode === 'video' ? (
                <VideoSettingsForm disabled={isRunning} />
              ) : (
                <FrameSettingsForm disabled={isRunning} />
              )}
              <OutputPathField file={activeFile} disabled={isRunning} />
            </div>

            <ExportActionFooter file={activeFile} />
          </>
        )}
      </div>
    </div>
  );
};
