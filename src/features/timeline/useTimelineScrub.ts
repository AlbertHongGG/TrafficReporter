import { useCallback, useEffect, useState } from 'react';
import { playbackClock } from '../../stores/playbackClock';
import { pxToMs } from './timelineMath';

interface ScrubState {
  pointerId: number;
  surfaceEl: HTMLElement;
  preservePlayback: boolean;
}

interface UseTimelineScrubOptions {
  zoomRef: React.MutableRefObject<number>;
  hasActiveFile: boolean;
  hasSelectedClips: boolean;
  onClearSelection: () => void;
  onSeekTo: (timeMs: number, preservePlayback: boolean, commit: boolean) => void;
  onScrubStateChange: (isScrubbing: boolean) => void;
}

export function useTimelineScrub({
  zoomRef,
  hasActiveFile,
  hasSelectedClips,
  onClearSelection,
  onSeekTo,
  onScrubStateChange,
}: UseTimelineScrubOptions) {
  const [scrub, setScrub] = useState<ScrubState | null>(null);

  useEffect(() => {
    onScrubStateChange(scrub !== null);
  }, [onScrubStateChange, scrub]);

  const seekFromClientX = useCallback(
    (clientX: number, surfaceEl: HTMLElement, preservePlayback: boolean, commit: boolean) => {
      // `surfaceEl` is already inside the horizontal scroll container, so its
      // `getBoundingClientRect().left` already includes `-scroller.scrollLeft`.
      const localX = Math.max(0, clientX - surfaceEl.getBoundingClientRect().left);
      onSeekTo(pxToMs(localX, zoomRef.current), preservePlayback, commit);
    },
    [onSeekTo, zoomRef],
  );

  const handleScrubStart = useCallback(
    (event: React.PointerEvent<HTMLElement>) => {
      if (event.button !== 0 || !hasActiveFile) return;
      event.preventDefault();
      const surfaceEl = event.currentTarget;
      surfaceEl.setPointerCapture?.(event.pointerId);

      const preservePlayback = playbackClock.getSnapshot().isPlaying;
      if (hasSelectedClips) onClearSelection();

      seekFromClientX(event.clientX, surfaceEl, preservePlayback, false);
      setScrub({ pointerId: event.pointerId, surfaceEl, preservePlayback });
    },
    [hasActiveFile, hasSelectedClips, onClearSelection, seekFromClientX],
  );

  useEffect(() => {
    if (!scrub) return;

    const handleMove = (event: PointerEvent) => {
      if (event.pointerId !== scrub.pointerId) return;
      seekFromClientX(event.clientX, scrub.surfaceEl, scrub.preservePlayback, false);
    };
    const handleUp = (event: PointerEvent) => {
      if (event.pointerId !== scrub.pointerId) return;
      seekFromClientX(event.clientX, scrub.surfaceEl, scrub.preservePlayback, true);
      setScrub(null);
    };
    const cancel = () => {
      onSeekTo(playbackClock.getSnapshot().playheadMs, scrub.preservePlayback, true);
      setScrub(null);
    };

    window.addEventListener('pointermove', handleMove);
    window.addEventListener('pointerup', handleUp);
    window.addEventListener('pointercancel', cancel);
    window.addEventListener('blur', cancel);
    return () => {
      window.removeEventListener('pointermove', handleMove);
      window.removeEventListener('pointerup', handleUp);
      window.removeEventListener('pointercancel', cancel);
      window.removeEventListener('blur', cancel);
    };
  }, [onSeekTo, scrub, seekFromClientX]);

  return handleScrubStart;
}
