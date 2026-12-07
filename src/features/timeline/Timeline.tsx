import React, { useEffect, useMemo, useRef, useState } from 'react';
import type { MediaFile } from '../../bindings/tauri';
import { playbackClock } from '../../stores/playbackClock';
import { useMediaStore } from '../../stores/useMediaStore';
import {
  DEFAULT_ZOOM,
  getTimelineDurationMs,
  msToPx,
  pxToMs,
  rulerStepForZoom,
  TIMELINE_LABEL_WIDTH_PX,
} from './timelineMath';
import { TimelineRuler } from './TimelineRuler';
import { TimelineTrack, type PositionedClip } from './TimelineTrack';
import { useClipDrag } from './useClipDrag';
import { useTimelineScrub } from './useTimelineScrub';
import { useTimelineZoom } from './useTimelineZoom';
import styles from './Timeline.module.css';

const MIN_TIMELINE_PADDING_MS = 60_000;

interface TimelineProps {
  activeFile: MediaFile | null;
  seekTo: (timeMs: number, preservePlayback: boolean, commit?: boolean) => void;
  stopPlayback: () => void;
  onScrubStateChange: (isScrubbing: boolean) => void;
}

export const Timeline: React.FC<TimelineProps> = ({
  activeFile,
  seekTo,
  stopPlayback,
  onScrubStateChange,
}) => {
  const scrollRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLDivElement>(null);
  const [viewportWidth, setViewportWidth] = useState(0);
  const [scrollLeft, setScrollLeft] = useState(0);

  const setZoom = useMediaStore((s) => s.setZoom);
  const selectClips = useMediaStore((s) => s.selectClips);

  const clips = useMemo(() => activeFile?.clips ?? [], [activeFile]);
  const timelineDurationMs = useMemo(() => getTimelineDurationMs(clips), [clips]);
  const currentZoom = activeFile?.zoom ?? DEFAULT_ZOOM;

  const visibleWidthPx = Math.max(240, viewportWidth - TIMELINE_LABEL_WIDTH_PX);
  const visibleDurationMs = pxToMs(visibleWidthPx, currentZoom);
  const paddingMs = Math.max(MIN_TIMELINE_PADDING_MS, visibleDurationMs * 2);
  const visibleEndMs = pxToMs(scrollLeft + visibleWidthPx, currentZoom);
  const rangeEndMs = Math.max(
    visibleDurationMs,
    timelineDurationMs + paddingMs,
    (activeFile?.playheadMs ?? 0) + paddingMs,
    visibleEndMs + paddingMs,
  );
  const timelineWidthPx = Math.max(visibleWidthPx, Math.round(msToPx(rangeEndMs, currentZoom) + 120));
  const rulerStepMs = useMemo(() => rulerStepForZoom(currentZoom), [currentZoom]);

  const rulerTicks = useMemo(() => {
    const padPx = Math.max(visibleWidthPx, 240);
    const start = Math.max(0, Math.floor(pxToMs(Math.max(0, scrollLeft - padPx), currentZoom) / rulerStepMs) * rulerStepMs);
    const end = Math.ceil(Math.min(rangeEndMs + rulerStepMs, pxToMs(scrollLeft + visibleWidthPx + padPx, currentZoom)) / rulerStepMs) * rulerStepMs;
    const ticks: number[] = [];
    for (let t = start; t <= end; t += rulerStepMs) {
      ticks.push(Math.round(t));
    }
    return ticks;
  }, [currentZoom, rangeEndMs, rulerStepMs, scrollLeft, visibleWidthPx]);

  const zoomRef = useTimelineZoom({
    scrollRef,
    activeFileId: activeFile?.id ?? null,
    currentZoom,
    visibleWidthPx,
    timelineWidthPx,
    onChangeZoom: setZoom,
    onScrollChanged: setScrollLeft,
  });

  const handleScrubStart = useTimelineScrub({
    scrollRef,
    zoomRef,
    hasActiveFile: Boolean(activeFile),
    hasSelectedClips: (activeFile?.selectedClipIds.length ?? 0) > 0,
    onClearSelection: () => void selectClips([]),
    onSeekTo: seekTo,
    onScrubStateChange,
  });

  const { interaction, startMove, startTrimBegin, startTrimEnd } = useClipDrag({
    activeFile,
    stopPlayback,
  });

  const positionedClips: PositionedClip[] = useMemo(() => {
    return clips.map((clip) => {
      const active = interaction?.clipId === clip.id ? interaction : null;
      const startMs =
        active?.type === 'move'
          ? active.previewStartMs
          : active?.type === 'trim-start'
            ? clip.startMs + (active.previewInPointMs - clip.inPointMs)
            : clip.startMs;
      const inMs = active?.type === 'trim-start' ? active.previewInPointMs : clip.inPointMs;
      const outMs = active?.type === 'trim-end' ? active.previewOutPointMs : clip.outPointMs;
      const durationMs = Math.max(0, outMs - inMs);
      return {
        clip,
        leftPx: msToPx(startMs, currentZoom),
        widthPx: Math.max(28, msToPx(durationMs, currentZoom)),
        durationMs,
      };
    });
  }, [clips, currentZoom, interaction]);

  useEffect(() => {
    const scroller = scrollRef.current;
    if (!scroller) return;
    let rafId = 0;
    const syncMetrics = () => {
      cancelAnimationFrame(rafId);
      rafId = requestAnimationFrame(() => {
        setViewportWidth(scroller.clientWidth);
        setScrollLeft(scroller.scrollLeft);
      });
    };
    syncMetrics();
    const observer = new ResizeObserver(syncMetrics);
    observer.observe(scroller);
    scroller.addEventListener('scroll', syncMetrics, { passive: true });
    return () => {
      cancelAnimationFrame(rafId);
      observer.disconnect();
      scroller.removeEventListener('scroll', syncMetrics);
    };
  }, []);

  useEffect(() => {
    const syncPlayheadCss = (ms: number) => {
      canvasRef.current?.style.setProperty('--playhead-left', `${msToPx(ms, zoomRef.current)}px`);
    };
    syncPlayheadCss(playbackClock.getSnapshot().playheadMs);
    return playbackClock.subscribe((snap) => syncPlayheadCss(snap.playheadMs));
  }, [currentZoom, timelineWidthPx, zoomRef]);

  const canvasStyle = {
    width: `${timelineWidthPx + TIMELINE_LABEL_WIDTH_PX}px`,
    '--timeline-label-width': `${TIMELINE_LABEL_WIDTH_PX}px`,
    '--timeline-width': `${timelineWidthPx}px`,
  } as React.CSSProperties;

  return (
    <section className={styles.timelinePanel}>
      <div className={styles.timelineScroller} ref={scrollRef}>
        <div ref={canvasRef} className={styles.timelineCanvas} style={canvasStyle}>
          <TimelineRuler
            rulerStepMs={rulerStepMs}
            ticks={rulerTicks}
            zoom={currentZoom}
            onScrubStart={handleScrubStart}
          />
          <TimelineTrack
            activeFile={activeFile}
            positionedClips={positionedClips}
            rulerStepMs={rulerStepMs}
            zoom={currentZoom}
            onScrubStart={handleScrubStart}
            onMoveStart={startMove}
            onTrimStart={startTrimBegin}
            onTrimEnd={startTrimEnd}
          />
        </div>
      </div>
    </section>
  );
};
