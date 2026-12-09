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
  hasFrameAtPlayhead: boolean;
  containerRef: React.RefObject<HTMLDivElement | null>;
  videoRef: React.RefObject<HTMLVideoElement | null>;
  viewport: PreviewViewport;
  onLoadedMetadata: () => void;
}

export const VideoStage: React.FC<VideoStageProps> = ({
  activeFile,
  hasFrameAtPlayhead,
  containerRef,
  videoRef,
  viewport,
  onLoadedMetadata,
}) => {
  const hasActiveFile = Boolean(activeFile && activeFile.status === 'ready');
  const showVideoFrame = hasActiveFile && hasFrameAtPlayhead && (activeFile?.clips.length ?? 0) > 0;

  const {
    positionedMarkers,
    markerCount,
    handleAddMarker,
    handleRemoveMarker,
    handleClearMarkers,
    startMove,
    startResize,
  } = useMarkerDrag(activeFile, viewport);

  return (
    <section className={styles.previewPanel}>
      <div ref={containerRef} className={styles.previewContainer}>
        <video
          ref={videoRef}
          className={`${styles.previewVideo} ${!showVideoFrame ? styles.previewVideoHidden : ''}`}
          playsInline
          preload="auto"
          onLoadedMetadata={onLoadedMetadata}
        />

        {!hasActiveFile && (
          <div className={styles.previewPlaceholder}>
            <Film size={32} />
          </div>
        )}

        {hasActiveFile && activeFile && viewport.width > 0 && (
          <ViewportOverlayHost
            fileId={activeFile.id}
            clips={activeFile.clips}
            viewport={viewport}
            positionedMarkers={positionedMarkers}
            onMarkerMoveStart={startMove}
            onMarkerResizeStart={startResize}
            onMarkerRemove={handleRemoveMarker}
          />
        )}

        <StageActionBar
          hasActiveFile={hasActiveFile}
          markerCount={markerCount}
          onAddMarker={handleAddMarker}
          onClearMarkers={handleClearMarkers}
        />
      </div>
    </section>
  );
};
