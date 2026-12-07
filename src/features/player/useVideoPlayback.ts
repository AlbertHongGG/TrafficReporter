import { useCallback, useEffect, useRef, useState } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { events, type MediaFile } from '../../bindings/tauri';
import { playbackClock } from '../../stores/playbackClock';
import { useMediaStore } from '../../stores/useMediaStore';
import {
  clamp,
  getTimelineDurationMs,
  resolveActiveClipAtTime,
} from '../timeline/timelineMath';
import { VideoSeekScheduler } from './videoSeekScheduler';
import { computeContainedViewport, EMPTY_VIEWPORT, type PreviewViewport } from './viewportMath';

export type { PreviewViewport };

export function useVideoPlayback(activeFile: MediaFile | null, isScrubbing: boolean) {
  const containerRef = useRef<HTMLDivElement>(null);
  const videoRef = useRef<HTMLVideoElement>(null);
  const seekSchedulerRef = useRef<VideoSeekScheduler | null>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [hasFrameAtPlayhead, setHasFrameAtPlayhead] = useState(true);
  const [viewport, setViewport] = useState<PreviewViewport>(EMPTY_VIEWPORT);

  const activeFileRef = useRef(activeFile);
  const isPlayingRef = useRef(isPlaying);
  useEffect(() => {
    activeFileRef.current = activeFile;
    isPlayingRef.current = isPlaying;
  });

  const lastHubSyncRef = useRef(0);
  const timelineDurationMs = activeFile ? getTimelineDurationMs(activeFile.clips) : 0;

  const getScheduler = useCallback(() => {
    if (!seekSchedulerRef.current) {
      seekSchedulerRef.current = new VideoSeekScheduler();
    }
    return seekSchedulerRef.current;
  }, []);

  const updateViewport = useCallback(() => {
    const container = containerRef.current;
    const video = videoRef.current;
    const file = activeFileRef.current;
    if (!container || !file) {
      setViewport(EMPTY_VIEWPORT);
      return;
    }
    const vw = video?.videoWidth || file.width || 16;
    const vh = video?.videoHeight || file.height || 9;
    setViewport(computeContainedViewport(container.clientWidth, container.clientHeight, vw, vh));
  }, []);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;
    updateViewport();
    const observer = new ResizeObserver(updateViewport);
    observer.observe(container);
    return () => observer.disconnect();
  }, [updateViewport, activeFile?.id]);

  // Attach seek scheduler to video element
  useEffect(() => {
    const video = videoRef.current;
    const scheduler = getScheduler();
    scheduler.attach(video);
    if (!video) return;

    const handleSeeked = () => scheduler.onSeeked();
    video.addEventListener('seeked', handleSeeked);
    return () => {
      video.removeEventListener('seeked', handleSeeked);
      scheduler.clear();
    };
  }, [getScheduler]);

  // Sync video source when active file changes
  const activeFileId = activeFile?.id ?? null;
  const activeFilePath = activeFile?.path ?? null;
  const activeFileStatus = activeFile?.status ?? null;
  useEffect(() => {
    const video = videoRef.current;
    const file = activeFileRef.current;
    getScheduler().clear();
    playbackClock.update({ playheadMs: file?.playheadMs ?? 0, isPlaying: false });

    if (!video || !file || file.status !== 'ready') {
      if (video) {
        video.pause();
        video.removeAttribute('src');
      }
      return;
    }

    const src = convertFileSrc(file.path);
    if (video.src !== src) {
      video.src = src;
      video.load();
    }
    const resolved = resolveActiveClipAtTime(file.clips, file.playheadMs);
    if (resolved) {
      video.currentTime = resolved.sourceTimeMs / 1000;
    }
  }, [activeFileId, activeFilePath, activeFileStatus, getScheduler]);

  // Sync volume & mute
  useEffect(() => {
    const video = videoRef.current;
    if (!video || !activeFile) return;
    const resolved = resolveActiveClipAtTime(activeFile.clips, playbackClock.getSnapshot().playheadMs);
    const clipMuted = resolved?.clip.muted ?? false;
    video.muted = activeFile.previewMuted || clipMuted;
    video.volume = clamp(activeFile.previewVolume ?? 0.85, 0, 1);
  }, [activeFile]);

  const syncVideoElementToTime = useCallback(
    (timeMs: number, useCoalescedSeek: boolean) => {
      const video = videoRef.current;
      const file = activeFileRef.current;
      if (!video || !file) return;
      const resolved = resolveActiveClipAtTime(file.clips, timeMs);
      setHasFrameAtPlayhead(Boolean(resolved));
      if (!resolved) return;

      const targetSec = resolved.sourceTimeMs / 1000;
      if (useCoalescedSeek) {
        getScheduler().requestSeek(targetSec);
      } else if (Math.abs(video.currentTime - targetSec) > 0.002) {
        video.currentTime = targetSec;
      }
      video.muted = file.previewMuted || resolved.clip.muted;
    },
    [getScheduler],
  );

  const stopPlayback = useCallback(() => {
    const video = videoRef.current;
    if (video && !video.paused) {
      video.pause();
    }
    setIsPlaying(false);
    playbackClock.setIsPlaying(false);
    const file = activeFileRef.current;
    if (file) {
      useMediaStore.getState().syncPlayheadToHub(file.id, playbackClock.getSnapshot().playheadMs);
    }
  }, []);

  const seekTo = useCallback(
    (timeMs: number, preservePlayback = false, commit = true) => {
      const file = activeFileRef.current;
      if (!file) return;
      const maxMs = getTimelineDurationMs(file.clips);
      const nextMs = clamp(timeMs, 0, maxMs);
      playbackClock.setPlayheadMs(nextMs);
      syncVideoElementToTime(nextMs, !commit);

      if (!preservePlayback && isPlayingRef.current) {
        stopPlayback();
      }
      if (commit) {
        useMediaStore.getState().syncPlayheadToHub(file.id, nextMs);
      }
    },
    [stopPlayback, syncVideoElementToTime],
  );

  const seekBy = useCallback(
    (deltaMs: number) => {
      const current = playbackClock.getSnapshot().playheadMs;
      seekTo(current + deltaMs, isPlayingRef.current, true);
    },
    [seekTo],
  );

  const togglePlay = useCallback(() => {
    const file = activeFileRef.current;
    const video = videoRef.current;
    if (!file || !video || file.status !== 'ready' || timelineDurationMs <= 0) return;

    if (isPlayingRef.current) {
      stopPlayback();
      return;
    }

    let startMs = playbackClock.getSnapshot().playheadMs;
    if (startMs >= timelineDurationMs - 20) {
      startMs = 0;
      playbackClock.setPlayheadMs(0);
    }
    syncVideoElementToTime(startMs, false);
    void video.play().catch(() => {
      setIsPlaying(false);
      playbackClock.setIsPlaying(false);
    });
    setIsPlaying(true);
    playbackClock.setIsPlaying(true);
  }, [stopPlayback, syncVideoElementToTime, timelineDurationMs]);

  useEffect(() => {
    if (!isPlaying || isScrubbing) return;
    let frameId = 0;

    const tick = () => {
      const file = activeFileRef.current;
      const video = videoRef.current;
      if (!file || !video) return;

      const currentClockMs = playbackClock.getSnapshot().playheadMs;
      const resolved = resolveActiveClipAtTime(file.clips, currentClockMs);

      if (!resolved) {
        setHasFrameAtPlayhead(false);
        stopPlayback();
        return;
      }

      const videoMs = video.currentTime * 1000;
      const nextTimelineMs = resolved.clip.startMs + (videoMs - resolved.clip.inPointMs);
      const maxDuration = getTimelineDurationMs(file.clips);

      if (nextTimelineMs >= maxDuration - 10 || video.ended) {
        playbackClock.setPlayheadMs(maxDuration);
        stopPlayback();
        return;
      }

      playbackClock.setPlayheadMs(nextTimelineMs);

      const now = performance.now();
      if (now - lastHubSyncRef.current >= 250) {
        lastHubSyncRef.current = now;
        useMediaStore.getState().syncPlayheadToHub(file.id, nextTimelineMs);
      }

      frameId = requestAnimationFrame(tick);
    };

    frameId = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frameId);
  }, [isPlaying, isScrubbing, stopPlayback]);

  useEffect(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;

    void events.playerCommandEvent
      .listen((event) => {
        if (!mounted) return;
        const cmd = event.payload;
        if (activeFileRef.current?.id !== cmd.fileId) return;
        if (cmd.type === 'seekTo') {
          seekTo(cmd.timeMs, false, true);
        } else if (cmd.type === 'setPlaying') {
          if (cmd.playing !== isPlayingRef.current) {
            togglePlay();
          }
        }
      })
      .then((fn) => {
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
  }, [seekTo, togglePlay]);

  return {
    containerRef,
    videoRef,
    viewport,
    isPlaying,
    hasFrameAtPlayhead,
    onLoadedMetadata: updateViewport,
    togglePlay,
    seekTo,
    seekBy,
    stopPlayback,
  };
}
