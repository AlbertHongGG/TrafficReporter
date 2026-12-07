import React, { useCallback, useRef, useState } from 'react';
import { Volume2, VolumeX } from 'lucide-react';
import { IconButton } from './IconButton';
import styles from './VolumeControl.module.css';

interface VolumeControlProps {
  volume: number;
  muted: boolean;
  disabled?: boolean;
  onChangeVolume: (next: number) => void;
  onToggleMute: () => void;
}

function clamp01(value: number): number {
  return Math.max(0, Math.min(1, value));
}

export const VolumeControl: React.FC<VolumeControlProps> = ({
  volume,
  muted,
  disabled = false,
  onChangeVolume,
  onToggleMute,
}) => {
  const trackRef = useRef<HTMLDivElement>(null);
  const [dragging, setDragging] = useState(false);

  const updateFromClientX = useCallback(
    (clientX: number) => {
      const el = trackRef.current;
      if (!el) return;
      const rect = el.getBoundingClientRect();
      if (rect.width <= 0) return;
      const ratio = clamp01((clientX - rect.left) / rect.width);
      onChangeVolume(Math.round(ratio * 100) / 100);
    },
    [onChangeVolume],
  );

  const handlePointerDown = (event: React.PointerEvent<HTMLDivElement>) => {
    if (disabled || event.button !== 0) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    setDragging(true);
    updateFromClientX(event.clientX);
  };

  const handlePointerMove = (event: React.PointerEvent<HTMLDivElement>) => {
    if (!dragging || disabled) return;
    updateFromClientX(event.clientX);
  };

  const handlePointerUp = () => {
    setDragging(false);
  };

  const handleWheel = (event: React.WheelEvent<HTMLDivElement>) => {
    if (disabled) return;
    event.preventDefault();
    const step = event.deltaY < 0 ? 0.05 : -0.05;
    onChangeVolume(Math.round(clamp01(volume + step) * 100) / 100);
  };

  const effectivePercent = muted ? 0 : Math.round(clamp01(volume) * 100);

  return (
    <div className={styles.volumeGroup}>
      <IconButton
        onClick={onToggleMute}
        disabled={disabled}
        aria-label={muted ? 'Unmute preview' : 'Mute preview'}
      >
        {muted ? <VolumeX size={14} /> : <Volume2 size={14} />}
      </IconButton>

      <div
        ref={trackRef}
        role="slider"
        tabIndex={disabled ? -1 : 0}
        aria-label="Adjust preview volume"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={effectivePercent}
        className={[
          styles.trackHitbox,
          disabled ? styles.trackHitboxDisabled : '',
          dragging ? styles.trackHitboxDragging : '',
        ]
          .filter(Boolean)
          .join(' ')}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
        onWheel={handleWheel}
      >
        <div className={styles.volumeTooltip} style={{ left: `${effectivePercent}%` }}>
          {muted ? 'Muted' : `${effectivePercent}%`}
        </div>

        <div className={styles.trackRail}>
          <div
            className={`${styles.trackFill} ${muted ? styles.trackFillMuted : ''}`}
            style={{ width: `${effectivePercent}%` }}
          />
          <div className={styles.trackIndicator} style={{ left: `${effectivePercent}%` }} />
        </div>
      </div>
    </div>
  );
};
