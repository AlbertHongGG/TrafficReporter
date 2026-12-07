import React, { useEffect, useState } from 'react';
import { NoticeBanner } from '../../components/ui/NoticeBanner';
import { selectActiveFile, useMediaStore } from '../../stores/useMediaStore';
import { MediaBin } from '../media-bin/MediaBin';
import { VideoStage } from '../player/VideoStage';
import { useVideoPlayback } from '../player/useVideoPlayback';
import { Timeline } from '../timeline/Timeline';
import { TransportBar } from '../transport/TransportBar';
import { useWorkspaceHotkeys } from './useWorkspaceHotkeys';
import { WorkspaceToolbar } from './WorkspaceToolbar';
import styles from './Workspace.module.css';

export const WorkspaceLayout: React.FC = () => {
  const snapshot = useMediaStore((s) => s.snapshot);
  const noticeMessage = useMediaStore((s) => s.noticeMessage);
  const setNotice = useMediaStore((s) => s.setNotice);
  const initSync = useMediaStore((s) => s.initSync);
  const [isScrubbing, setIsScrubbing] = useState(false);

  const activeFile = selectActiveFile(snapshot);

  useEffect(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;
    void initSync().then((fn) => {
      if (mounted) {
        unlisten = fn;
      } else {
        fn();
      }
    });
    return () => {
      mounted = false;
      unlisten?.();
    };
  }, [initSync]);

  const {
    containerRef,
    videoRef,
    viewport,
    isPlaying,
    hasFrameAtPlayhead,
    onLoadedMetadata,
    togglePlay,
    seekTo,
    seekBy,
    stopPlayback,
  } = useVideoPlayback(activeFile, isScrubbing);

  useWorkspaceHotkeys({ activeFile, togglePlay, seekBy });

  return (
    <div className={styles.workspace}>
      <WorkspaceToolbar activeFile={activeFile} />
      <NoticeBanner message={noticeMessage} onDismiss={() => setNotice(null)} />

      <div className={styles.content}>
        <MediaBin onBeforeFileSwitch={stopPlayback} />

        <main className={styles.mainStage}>
          <VideoStage
            activeFile={activeFile}
            hasFrameAtPlayhead={hasFrameAtPlayhead}
            containerRef={containerRef}
            videoRef={videoRef}
            viewport={viewport}
            onLoadedMetadata={onLoadedMetadata}
          />

          <TransportBar
            activeFile={activeFile}
            isPlaying={isPlaying}
            onTogglePlay={togglePlay}
            onSeekBy={seekBy}
          />

          <Timeline
            activeFile={activeFile}
            seekTo={seekTo}
            stopPlayback={stopPlayback}
            onScrubStateChange={setIsScrubbing}
          />
        </main>
      </div>
    </div>
  );
};
