import { useCallback, useEffect, useState } from 'react';
import { playbackClock } from '../../stores/playbackClock';
import { pxToMs } from './timelineMath';

interface ScrubState {
  pointerId: number;
  surfaceLeft: number;
  preservePlayback: boolean;
}

interface UseTimelineScrubOptions {
  scrollRef: React.RefObject<HTMLDivElement | null>;
  zoomRef: React.MutableRefObject<number>;
  hasActiveFile: boolean;
  hasSelectedClips: boolean;
  onClearSelection: () => void;
  onSeekTo: (timeMs: number, preservePlayback: boolean, commit: boolean) => void;
  onScrubStateChange: (isScrubbing: boolean) => void;
}

export function useTimelineScrub({
  scrollRef,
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
    (clientX: number, surfaceLeft: number, preservePlayback: boolean, commit: boolean) => {
      const scroller = scrollRef.current;
      if (!scroller) return;
      const localX = Math.max(0, clientX - surfaceLeft + scroller.scrollLeft);
      onSeekTo(pxToMs(localX, zoomRef.current), preservePlayback, commit);
    },
    [onSeekTo, scrollRef, zoomRef],
  );

  const handleScrubStart = useCallback(
    (event: React.PointerEvent<HTMLElement>) => {
      if (event.button !== 0 || !hasActiveFile || !scrollRef.current) return;
      event.preventDefault();
      event.currentTarget.setPointerCapture?.(event.pointerId);

      const surfaceLeft = event.currentTarget.getBoundingClientRect().left;
      const preservePlayback = playbackClock.getSnapshot().isPlaying;
      if (hasSelectedClips) onClearSelection();

      seekFromClientX(event.clientX, surfaceLeft, preservePlayback, false);
      setScrub({ pointerId: event.pointerId, surfaceLeft, preservePlayback });
    },
    [hasActiveFile, hasSelectedClips, onClearSelection, scrollRef, seekFromClientX],
  );

  useEffect(() => {
    if (!scrub) return;

    const handleMove = (event: PointerEvent) => {
      if (event.pointerId !== scrub.pointerId) return;
      seekFromClientX(event.clientX, scrub.surfaceLeft, scrub.preservePlayback, false);
    };
    const handleUp = (event: PointerEvent) => {
      if (event.pointerId !== scrub.pointerId) return;
      seekFromClientX(event.clientX, scrub.surfaceLeft, scrub.preservePlayback, true);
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
