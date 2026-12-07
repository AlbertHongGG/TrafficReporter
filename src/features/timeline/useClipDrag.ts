import { useCallback, useEffect, useState } from 'react';
import type { MediaFile, TimelineClip } from '../../bindings/tauri';
import { useMediaStore } from '../../stores/useMediaStore';
import { clamp, MIN_CLIP_DURATION_MS, pxToMs } from './timelineMath';

export type ClipInteraction =
  | { type: 'move'; clipId: string; startClientX: number; previewStartMs: number; originStartMs: number }
  | { type: 'trim-start'; clipId: string; startClientX: number; previewInPointMs: number; originInPointMs: number }
  | { type: 'trim-end'; clipId: string; startClientX: number; previewOutPointMs: number; originOutPointMs: number };

interface UseClipDragOptions {
  activeFile: MediaFile | null;
  stopPlayback: () => void;
}

export function useClipDrag({ activeFile, stopPlayback }: UseClipDragOptions) {
  const [interaction, setInteraction] = useState<ClipInteraction | null>(null);
  const selectClips = useMediaStore((s) => s.selectClips);
  const moveClip = useMediaStore((s) => s.moveClip);
  const trimClipStart = useMediaStore((s) => s.trimClipStart);
  const trimClipEnd = useMediaStore((s) => s.trimClipEnd);

  useEffect(() => {
    if (!interaction || !activeFile) return;

    const handleMove = (event: PointerEvent) => {
      const deltaMs = pxToMs(event.clientX - interaction.startClientX, activeFile.zoom ?? 60);
      if (interaction.type === 'move') {
        setInteraction({ ...interaction, previewStartMs: Math.max(0, interaction.originStartMs + deltaMs) });
        return;
      }
      const clip = activeFile.clips.find((c) => c.id === interaction.clipId);
      if (!clip) return;

      if (interaction.type === 'trim-start') {
        setInteraction({
          ...interaction,
          previewInPointMs: clamp(interaction.originInPointMs + deltaMs, 0, clip.outPointMs - MIN_CLIP_DURATION_MS),
        });
      } else {
        setInteraction({
          ...interaction,
          previewOutPointMs: clamp(
            interaction.originOutPointMs + deltaMs,
            clip.inPointMs + MIN_CLIP_DURATION_MS,
            activeFile.durationMs,
          ),
        });
      }
    };

    const handleUp = () => {
      if (interaction.type === 'move') {
        void moveClip(interaction.clipId, interaction.previewStartMs);
      } else if (interaction.type === 'trim-start') {
        void trimClipStart(interaction.clipId, interaction.previewInPointMs);
      } else {
        void trimClipEnd(interaction.clipId, interaction.previewOutPointMs);
      }
      setInteraction(null);
    };

    window.addEventListener('pointermove', handleMove);
    window.addEventListener('pointerup', handleUp, { once: true });
    return () => {
      window.removeEventListener('pointermove', handleMove);
      window.removeEventListener('pointerup', handleUp);
    };
  }, [activeFile, interaction, moveClip, trimClipEnd, trimClipStart]);

  const startMove = useCallback(
    (event: React.PointerEvent<HTMLDivElement>, clip: TimelineClip) => {
      event.stopPropagation();
      stopPlayback();
      void selectClips([clip.id]);
      setInteraction({
        type: 'move',
        clipId: clip.id,
        startClientX: event.clientX,
        previewStartMs: clip.startMs,
        originStartMs: clip.startMs,
      });
    },
    [selectClips, stopPlayback],
  );

  const startTrimBegin = useCallback(
    (event: React.PointerEvent<HTMLButtonElement>, clip: TimelineClip) => {
      event.stopPropagation();
      stopPlayback();
      void selectClips([clip.id]);
      setInteraction({
        type: 'trim-start',
        clipId: clip.id,
        startClientX: event.clientX,
        previewInPointMs: clip.inPointMs,
        originInPointMs: clip.inPointMs,
      });
    },
    [selectClips, stopPlayback],
  );

  const startTrimEnd = useCallback(
    (event: React.PointerEvent<HTMLButtonElement>, clip: TimelineClip) => {
      event.stopPropagation();
      stopPlayback();
      void selectClips([clip.id]);
      setInteraction({
        type: 'trim-end',
        clipId: clip.id,
        startClientX: event.clientX,
        previewOutPointMs: clip.outPointMs,
        originOutPointMs: clip.outPointMs,
      });
    },
    [selectClips, stopPlayback],
  );

  return { interaction, startMove, startTrimBegin, startTrimEnd };
}
