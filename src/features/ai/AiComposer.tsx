import React from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Brain, RotateCcw, Target, X } from 'lucide-react';
import { formatShortTime } from '../lpr/lprHelpers';
import { useAiStore } from './useAiStore';
import styles from './AiConsole.module.css';

export const AiComposer: React.FC = () => {
  const lprSnapshot = useAiStore((s) => s.lprSnapshot);
  const providerReady = useAiStore((s) => s.providerStatus?.ready ?? false);
  const statusMessage = useAiStore((s) => s.providerStatus?.message ?? '');
  const prompt = useAiStore((s) => s.prompt);
  const setPrompt = useAiStore((s) => s.setPrompt);
  const progress = useAiStore((s) => s.progress);
  const scanningTargets = useAiStore((s) => s.scanningTargets);
  const hasResults = useAiStore((s) => (s.snapshot?.violations.length ?? 0) > 0);
  const scanTargetsAtPlayhead = useAiStore((s) => s.scanTargetsAtPlayhead);
  const runEvidence = useAiStore((s) => s.runEvidence);
  const cancelTask = useAiStore((s) => s.cancelTask);
  const resetSession = useAiStore((s) => s.resetSession);

  const selectedTarget = lprSnapshot?.targets.find(
    (t) => t.id === lprSnapshot.selectedTargetId
  );
  const plate = lprSnapshot?.selectedPlate ?? null;

  return (
    <section className={styles.composerSection}>
      {selectedTarget && (
        <div className={styles.targetContextStrip}>
          <div className={styles.targetContextLeft}>
            {selectedTarget.thumbnailPath && (
              <img
                src={convertFileSrc(selectedTarget.thumbnailPath)}
                alt={selectedTarget.label}
                className={styles.targetMiniThumb}
              />
            )}
            <span className={styles.targetContextLabel}>{selectedTarget.label}</span>
            {plate && <span className={styles.targetPlateBadge}>{plate}</span>}
            <span className={styles.targetTimeBadge}>
              @ {formatShortTime(selectedTarget.timestampMs)}
            </span>
          </div>

          <button
            type="button"
            className={styles.rescanBtn}
            disabled={progress.active || scanningTargets}
            onClick={() => void scanTargetsAtPlayhead()}
          >
            <Target size={12} />
            {scanningTargets ? 'Scanning...' : 'Re-scan'}
          </button>
        </div>
      )}

      <div className={styles.composerBox}>
        <textarea
          className={styles.textarea}
          rows={2}
          value={prompt}
          disabled={progress.active}
          onChange={(e) => setPrompt(e.target.value)}
          placeholder="選填：描述想查核的違規（例：右轉未打方向燈），留空將自動偵測所有違規"
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey && !progress.active && providerReady) {
              e.preventDefault();
              void runEvidence();
            }
          }}
        />
        <div className={styles.composerActions}>
          <span className={styles.statusHint}>
            {progress.active
              ? progress.message || 'Analyzing...'
              : !providerReady
                ? statusMessage
                : 'Ready'}
          </span>

          <div className={styles.actionButtons}>
            <button
              type="button"
              className={styles.iconActionBtn}
              disabled={!hasResults || progress.active}
              onClick={() => void resetSession()}
              title="Reset AI results"
              aria-label="Reset AI results"
            >
              <RotateCcw size={13} />
            </button>

            {progress.active ? (
              <button
                type="button"
                className={styles.cancelPill}
                onClick={() => void cancelTask()}
              >
                <X size={12} />
                Cancel
              </button>
            ) : (
              <button
                type="button"
                className={styles.analyzeBtn}
                disabled={!providerReady || !selectedTarget}
                onClick={() => void runEvidence()}
              >
                <Brain size={13} />
                Analyze
              </button>
            )}
          </div>
        </div>
      </div>

      {progress.active && (
        <div className={styles.progressRail}>
          <div className={styles.progressFill} style={{ width: `${progress.progress}%` }} />
        </div>
      )}
    </section>
  );
};
