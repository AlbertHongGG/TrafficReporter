import React from 'react';
import { Target } from 'lucide-react';
import { useAiStore } from './useAiStore';
import styles from './AiConsole.module.css';

export const AiTargetGate: React.FC = () => {
  const activeFile = useAiStore((s) => s.activeFile);
  const scanningTargets = useAiStore((s) => s.scanningTargets);
  const scanTargetsAtPlayhead = useAiStore((s) => s.scanTargetsAtPlayhead);

  return (
    <section className={styles.gateContainer}>
      <div className={styles.gateIconRing}>
        <Target size={26} />
      </div>
      <h2 className={styles.gateTitle}>Select a target vehicle to analyze</h2>
      <p className={styles.gateDesc}>
        Scan the current frame and pick a target vehicle in the main viewport so AI inspects only
        relevant segments.
      </p>
      <button
        type="button"
        className={styles.gateButton}
        disabled={!activeFile || scanningTargets}
        onClick={() => void scanTargetsAtPlayhead()}
      >
        <Target size={14} />
        {scanningTargets ? 'Scanning...' : 'Scan Targets Here'}
      </button>
    </section>
  );
};
