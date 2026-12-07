import React from 'react';
import { Film } from 'lucide-react';
import type { MediaFile } from '../../bindings/tauri';
import { StageActionBar } from './StageActionBar';
import { ViewportOverlayHost } from './ViewportOverlayHost';
import { useMarkerDrag } from './useMarkerDrag';
import type { PreviewViewport } from './useVideoPlayback';
import styles from './Player.module.css';

interface VideoStageProps {
  activeFile: MediaFile | null;
  containerRef: React.RefObject<HTMLDivElement | null>;
  videoRef: React.RefObject<HTMLVideoElement | null>;
  viewport: PreviewViewport;
  onLoadedMetadata: () => void;
}

export const VideoStage: React.FC<VideoStageProps> = ({
  activeFile,
  containerRef,
  videoRef,
  viewport,
  onLoadedMetadata,
}) => {
  const hasActiveVideo = Boolean(activeFile && activeFile.status === 'ready');
  const {
    markerStyle,
    hasMarker,
    handleCreateMarker,
    handleClearMarker,
    handleMoveStart,
    handleResizeStart,
  } = useMarkerDrag(activeFile, viewport);

  return (
    <section className={styles.previewPanel}>
      <div ref={containerRef} className={styles.previewContainer}>
        <video
          ref={videoRef}
          className={`${styles.previewVideo} ${!hasActiveVideo ? styles.previewVideoHidden : ''}`}
          playsInline
          preload="auto"
          onLoadedMetadata={onLoadedMetadata}
        />

        {!hasActiveVideo && (
          <div className={styles.previewPlaceholder}>
            <Film size={32} />
          </div>
        )}

        {hasActiveVideo && viewport.width > 0 && (
          <ViewportOverlayHost
            markerStyle={markerStyle}
            onMarkerMoveStart={handleMoveStart}
            onMarkerResizeStart={handleResizeStart}
          />
        )}

        <StageActionBar
          hasActiveFile={hasActiveVideo}
          hasMarker={hasMarker}
          onCreateMarker={handleCreateMarker}
          onClearMarker={handleClearMarker}
        />
      </div>
    </section>
  );
};
