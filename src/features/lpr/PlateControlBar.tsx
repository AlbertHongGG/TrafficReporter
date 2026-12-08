import React from 'react';
import { Clock, RotateCcw, ScanSearch, Search, Target } from 'lucide-react';
import type { LprProfile } from '../../bindings/tauri';
import { Select } from '../../components/ui/Select';
import { formatRangeSummary } from './lprHelpers';
import { useLprStore } from './useLprStore';
import styles from './PlateConsole.module.css';

const PROFILE_OPTIONS: readonly { value: LprProfile; label: string }[] = [
  { value: 'balanced', label: 'Balanced' },
  { value: 'precision', label: 'Precision' },
  { value: 'fast', label: 'Fast' },
];

export const PlateControlBar: React.FC = () => {
  const activeFile = useLprStore((s) => s.activeFile);
  const engineReady = useLprStore((s) => s.engineStatus?.ready ?? false);
  const busy = useLprStore((s) => s.progress.active);
  const profile = useLprStore((s) => s.profile);
  const rangeStartMs = useLprStore((s) => s.rangeStartMs);
  const rangeEndMs = useLprStore((s) => s.rangeEndMs);
  const hasResults = useLprStore(
    (s) =>
      Boolean(s.snapshot?.selectedPlate) ||
      (s.snapshot?.targets.length ?? 0) > 0 ||
      (s.snapshot?.candidates.length ?? 0) > 0 ||
      (s.snapshot?.evidence.length ?? 0) > 0
  );

  const scanTargets = useLprStore((s) => s.scanTargets);
  const analyzeFrame = useLprStore((s) => s.analyzeFrame);
  const analyzeRange = useLprStore((s) => s.analyzeRange);
  const resetSession = useLprStore((s) => s.resetSession);
  const setProfile = useLprStore((s) => s.setProfile);
  const setRangeFromClip = useLprStore((s) => s.setRangeFromClip);
  const setRangeIn = useLprStore((s) => s.setRangeIn);
  const setRangeOut = useLprStore((s) => s.setRangeOut);
  const clearRange = useLprStore((s) => s.clearRange);

  const canRun = Boolean(activeFile) && engineReady && !busy;
  const canRunRange = canRun && rangeStartMs !== null && rangeEndMs !== null && rangeEndMs > rangeStartMs;
  const hasRange = rangeStartMs !== null || rangeEndMs !== null;

  return (
    <section className={styles.controlsSection}>
      <div className={styles.actionRow}>
        <div className={styles.primaryActions}>
          <button
            type="button"
            className={styles.actionBtn}
            disabled={!canRun}
            onClick={() => void scanTargets()}
          >
            <Target size={14} className={styles.actionIcon} />
            Targets
          </button>
          <button
            type="button"
            className={styles.actionBtn}
            disabled={!canRun}
            onClick={() => void analyzeFrame()}
          >
            <Search size={14} className={styles.actionIcon} />
            Frame
          </button>
          <button
            type="button"
            className={styles.actionBtn}
            disabled={!canRunRange}
            onClick={() => void analyzeRange()}
          >
            <ScanSearch size={14} className={styles.actionIcon} />
            Range
          </button>
        </div>

        <button
          type="button"
          className={styles.resetBtn}
          disabled={!hasResults || busy}
          onClick={() => void resetSession()}
          title="Reset results"
          aria-label="Reset results"
        >
          <RotateCcw size={14} />
        </button>
      </div>

      <div className={styles.rangeRow}>
        <div className={styles.rangeGroup}>
          <button
            type="button"
            className={styles.rangeSegBtn}
            disabled={!activeFile || busy}
            onClick={setRangeFromClip}
          >
            Clip
          </button>
          <button
            type="button"
            className={styles.rangeSegBtn}
            disabled={!activeFile || busy}
            onClick={setRangeIn}
          >
            In
          </button>
          <button
            type="button"
            className={styles.rangeSegBtn}
            disabled={!activeFile || busy}
            onClick={setRangeOut}
          >
            Out
          </button>
          <button
            type="button"
            className={styles.rangeSegBtn}
            disabled={!hasRange || busy}
            onClick={clearRange}
          >
            Clear
          </button>
        </div>

        <div className={styles.rangeTimePill}>
          <Clock size={12} />
          <span>{formatRangeSummary(rangeStartMs, rangeEndMs)}</span>
        </div>

        <div className={styles.profileSelectWrap}>
          <Select<LprProfile>
            options={PROFILE_OPTIONS}
            value={profile}
            disabled={busy}
            onChange={setProfile}
            ariaLabel="Analysis profile"
          />
        </div>
      </div>
    </section>
  );
};
