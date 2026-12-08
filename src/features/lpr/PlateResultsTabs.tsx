import React from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { ArrowUpRight } from 'lucide-react';
import { formatShortTime } from './lprHelpers';
import { type PlateTab, useLprStore } from './useLprStore';
import styles from './PlateConsole.module.css';

const TABS: readonly { id: PlateTab; label: string }[] = [
  { id: 'targets', label: 'Targets' },
  { id: 'candidates', label: 'Candidates' },
  { id: 'evidence', label: 'Evidence' },
];

export const PlateResultsTabs: React.FC = () => {
  const activeTab = useLprStore((s) => s.activeTab);
  const setActiveTab = useLprStore((s) => s.setActiveTab);
  const snapshot = useLprStore((s) => s.snapshot);
  const selectTarget = useLprStore((s) => s.selectTarget);
  const selectCandidate = useLprStore((s) => s.selectCandidate);
  const seekMainPlayer = useLprStore((s) => s.seekMainPlayer);

  const targets = snapshot?.targets ?? [];
  const candidates = snapshot?.candidates ?? [];
  const evidence = snapshot?.evidence ?? [];
  const selectedTargetId = snapshot?.selectedTargetId ?? null;
  const selectedPlate = snapshot?.selectedPlate ?? null;

  return (
    <>
      <nav className={styles.tabsBar} aria-label="Plate recognition views">
        {TABS.map((tab) => (
          <button
            key={tab.id}
            type="button"
            className={`${styles.tabBtn} ${activeTab === tab.id ? styles.tabBtnActive : ''}`}
            onClick={() => setActiveTab(tab.id)}
          >
            {tab.label}
          </button>
        ))}
      </nav>

      <div className={styles.resultsBody}>
        {activeTab === 'targets' && (
          targets.length === 0 ? (
            <div className={styles.emptyResults}>No targets detected.</div>
          ) : (
            <div className={styles.grid2}>
              {targets.map((target) => {
                const selected = target.id === selectedTargetId;
                return (
                  <button
                    key={target.id}
                    type="button"
                    className={`${styles.targetCard} ${selected ? styles.targetCardSelected : ''}`}
                    onClick={() => {
                      void selectTarget(selected ? null : target.id);
                      void seekMainPlayer(target.timestampMs);
                    }}
                  >
                    {target.thumbnailPath && (
                      <img
                        src={convertFileSrc(target.thumbnailPath)}
                        alt={target.label}
                        className={styles.targetThumb}
                      />
                    )}
                    <div className={styles.targetInfo}>
                      <span className={styles.targetLabel}>{target.label}</span>
                      <span className={styles.targetConf}>
                        {target.confidence}% · {formatShortTime(target.timestampMs)}
                      </span>
                    </div>
                  </button>
                );
              })}
            </div>
          )
        )}

        {activeTab === 'candidates' && (
          candidates.length === 0 ? (
            <div className={styles.emptyResults}>No plate candidates yet.</div>
          ) : (
            <div className={styles.grid2}>
              {candidates.map((cand) => {
                const active = cand.plate === selectedPlate;
                return (
                  <button
                    key={cand.plate}
                    type="button"
                    className={`${styles.candidatePill} ${active ? styles.candidatePillActive : ''}`}
                    onClick={() => void selectCandidate(cand.plate)}
                  >
                    <span className={styles.candidatePlate}>{cand.plate}</span>
                    <span className={styles.candidateMeta}>
                      {cand.confidence}% · {cand.supportCount}f
                    </span>
                  </button>
                );
              })}
            </div>
          )
        )}

        {activeTab === 'evidence' && (
          evidence.length === 0 ? (
            <div className={styles.emptyResults}>No plate evidence yet.</div>
          ) : (
            <div className={styles.grid2}>
              {evidence.map((item) => (
                <button
                  key={item.id}
                  type="button"
                  className={styles.evidenceCard}
                  onClick={() => void seekMainPlayer(item.timestampMs)}
                  title="Jump main video to this frame"
                >
                  <img
                    src={convertFileSrc(item.imagePath)}
                    alt={item.plate}
                    className={styles.evidenceImg}
                  />
                  <div className={styles.evidenceFooter}>
                    <span className={styles.evidencePlate}>{item.plate}</span>
                    <span className={styles.evidenceMeta}>
                      {item.confidence}% · {formatShortTime(item.timestampMs)}
                      <ArrowUpRight size={12} />
                    </span>
                  </div>
                </button>
              ))}
            </div>
          )
        )}
      </div>
    </>
  );
};
