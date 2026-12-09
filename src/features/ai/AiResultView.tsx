import React from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import {
  AlertTriangle,
  ArrowUpRight,
  Car,
  CheckCircle2,
  Clock,
  Download,
  ShieldAlert,
} from 'lucide-react';
import type { AiVerdict } from '../../bindings/tauri';
import { formatShortTime } from '../lpr/lprHelpers';
import { useAiStore } from './useAiStore';
import styles from './AiConsole.module.css';

function verdictLabel(verdict: AiVerdict, confidence: number): string {
  if (verdict === 'confirmed') return `Confirmed · ${confidence}%`;
  if (verdict === 'needsReview') return `Needs Review · ${confidence}%`;
  return 'No Violation';
}

export const AiResultView: React.FC = () => {
  const snapshot = useAiStore((s) => s.snapshot);
  const selectViolation = useAiStore((s) => s.selectViolation);
  const seekMainPlayer = useAiStore((s) => s.seekMainPlayer);
  const saveKeyframe = useAiStore((s) => s.saveKeyframe);

  const violations = snapshot?.violations ?? [];
  if (violations.length === 0) {
    return (
      <div className={styles.emptyResults}>
        Describe a violation above or leave blank to auto-detect all violations for the target.
      </div>
    );
  }

  const activeViolation =
    violations.find((v) => v.id === snapshot?.selectedViolationId) ?? violations[0];
  if (!activeViolation) return null;

  const verdictStyle =
    activeViolation.verdict === 'confirmed'
      ? styles.verdictConfirmed
      : activeViolation.verdict === 'needsReview'
        ? styles.verdictReview
        : styles.verdictNone;

  return (
    <div className={styles.resultsBody}>
      <div className={styles.resultHeader}>
        {violations.length > 1 && (
          <div className={styles.eventSwitcher}>
            {violations.map((ev, idx) => {
              const active = ev.id === activeViolation.id;
              return (
                <button
                  key={ev.id}
                  type="button"
                  className={`${styles.eventChip} ${active ? styles.eventChipActive : ''}`}
                  onClick={() => void selectViolation(ev.id)}
                >
                  {idx + 1}. {ev.title}
                </button>
              );
            })}
          </div>
        )}

        <div className={styles.metricsRow}>
          <span className={`${styles.verdictPill} ${verdictStyle}`}>
            {activeViolation.verdict === 'confirmed' ? (
              <CheckCircle2 size={12} />
            ) : activeViolation.verdict === 'needsReview' ? (
              <AlertTriangle size={12} />
            ) : (
              <ShieldAlert size={12} />
            )}
            {verdictLabel(activeViolation.verdict, activeViolation.confidence)}
          </span>

          {activeViolation.plate && (
            <span className={styles.metricPill}>
              <Car size={12} />
              {activeViolation.plate}
            </span>
          )}

          <button
            type="button"
            className={styles.metricSeekPill}
            onClick={() => void seekMainPlayer(activeViolation.startMs)}
            title="Jump main video to violation start"
          >
            <Clock size={12} />
            {formatShortTime(activeViolation.startMs)} – {formatShortTime(activeViolation.endMs)}
            <ArrowUpRight size={12} />
          </button>
        </div>

        <p className={styles.summaryText}>{activeViolation.summary}</p>
      </div>

      {activeViolation.keyframes.length > 0 && (
        <div className={styles.keyframesScroller}>
          <div className={styles.keyframesGrid}>
            {activeViolation.keyframes.map((kf, idx) => (
              <div key={kf.id} className={styles.keyframeCard}>
                <button
                  type="button"
                  className={styles.keyframeImageBtn}
                  onClick={() => void seekMainPlayer(kf.timestampMs)}
                  title="Jump main video to this evidence frame"
                >
                  <img
                    src={convertFileSrc(kf.imagePath)}
                    alt={kf.caption || `Evidence ${idx + 1}`}
                    className={styles.keyframeImg}
                  />
                </button>

                <button
                  type="button"
                  className={styles.saveFrameBtn}
                  onClick={() =>
                    void saveKeyframe(
                      kf.imagePath,
                      `evidence_${idx + 1}_${formatShortTime(kf.timestampMs).replace(':', '-')}.jpg`
                    )
                  }
                  title="Save original 1080p frame"
                  aria-label="Save original frame"
                >
                  <Download size={12} />
                </button>

                <div className={styles.keyframeFooter}>
                  <span className={styles.keyframeTime}>{formatShortTime(kf.timestampMs)}</span>
                  <span className={styles.keyframeCaption}>{kf.caption}</span>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
