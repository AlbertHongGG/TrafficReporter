import React, { useEffect, useState, useSyncExternalStore } from 'react';
import {
  commands,
  events,
  type LprSessionSnapshot,
  type LprTarget,
  type TimelineClip,
} from '../../bindings/tauri';
import { playbackClock } from '../../stores/playbackClock';
import type { PreviewViewport } from '../player/useVideoPlayback';
import styles from '../player/Player.module.css';
import { resolveActiveClipAtTime } from '../timeline/timelineMath';
import { toSafeBox } from './lprHelpers';

interface LprPreviewOverlayLayerProps {
  fileId: string;
  clips: readonly TimelineClip[];
  viewport: PreviewViewport;
}

function resolveBoxAtSourceTime(target: LprTarget, sourceMs: number) {
  const track = target.track ?? [];
  if (track.length > 1) {
    let best = track[0];
    let minDiff = Math.abs((best?.timestampMs ?? 0) - sourceMs);
    for (let i = 1; i < track.length; i += 1) {
      const candidate = track[i];
      if (!candidate) continue;
      const diff = Math.abs(candidate.timestampMs - sourceMs);
      if (diff < minDiff) {
        minDiff = diff;
        best = candidate;
      }
    }
    if (!best || minDiff > 700) return null;
    return toSafeBox(best.box);
  }

  // Static scan box: visible near the scanned source frame so user can easily click it
  if (Math.abs(target.timestampMs - sourceMs) > 2500) return null;
  return toSafeBox(target.box);
}

export const LprPreviewOverlayLayer: React.FC<LprPreviewOverlayLayerProps> = ({
  fileId,
  clips,
  viewport,
}) => {
  const [snapshot, setSnapshot] = useState<LprSessionSnapshot | null>(null);
  const clock = useSyncExternalStore(
    (cb) => playbackClock.subscribe(cb),
    () => playbackClock.getSnapshot()
  );

  useEffect(() => {
    let active = true;
    void commands.lprGetSnapshot(fileId).then((res) => {
      if (active && res.status === 'ok') {
        setSnapshot(res.data);
      }
    });

    let unlisten: (() => void) | undefined;
    void events.lprStateChangedEvent
      .listen(({ payload }) => {
        if (active && payload.fileId === fileId) {
          setSnapshot(payload);
        }
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, [fileId]);

  if (
    !snapshot ||
    snapshot.fileId !== fileId ||
    snapshot.targets.length === 0 ||
    viewport.width <= 0 ||
    viewport.height <= 0
  ) {
    return null;
  }

  const resolvedClip = resolveActiveClipAtTime(clips, clock.playheadMs);
  if (!resolvedClip) return null;
  const sourceMs = resolvedClip.sourceTimeMs;

  return (
    <>
      {snapshot.targets.map((target) => {
        const box = resolveBoxAtSourceTime(target, sourceMs);
        if (!box || box.width <= 0 || box.height <= 0) return null;

        const selected = snapshot.selectedTargetId === target.id;
        return (
          <button
            key={target.id}
            type="button"
            className={`${styles.lprTargetBox} ${selected ? styles.lprTargetBoxSelected : ''}`}
            style={{
              left: `${viewport.left + box.x * viewport.width}px`,
              top: `${viewport.top + box.y * viewport.height}px`,
              width: `${box.width * viewport.width}px`,
              height: `${box.height * viewport.height}px`,
            }}
            onClick={() => void commands.lprSelectTarget(fileId, selected ? null : target.id)}
            title={`${target.label} (${target.confidence}%)`}
          >
            <span className={styles.lprTargetTag}>{target.label}</span>
          </button>
        );
      })}
    </>
  );
};
