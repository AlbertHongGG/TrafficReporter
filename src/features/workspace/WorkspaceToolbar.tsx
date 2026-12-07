import React from 'react';
import { Archive, Brain, FileOutput, ImageDown, Import, Target } from 'lucide-react';
import type { MediaFile } from '../../bindings/tauri';
import { openImportVideoDialog } from '../media-bin/mediaDialogs';
import { notify } from '../notifications/useNotificationStore';
import { useMediaStore } from '../../stores/useMediaStore';
import styles from './Workspace.module.css';

interface WorkspaceToolbarProps {
  activeFile: MediaFile | null;
}

export const WorkspaceToolbar: React.FC<WorkspaceToolbarProps> = ({ activeFile }) => {
  const isImporting = useMediaStore((s) => s.isImporting);

  const notifyPlaceholder = (featureName: string) => {
    notify.info(`${featureName} module is scheduled for the next implementation phase.`);
  };

  return (
    <section className={styles.toolbar}>
      <div className={styles.toolbarActions}>
        <button
          type="button"
          className={styles.toolbarButton}
          disabled={!activeFile || activeFile.status !== 'ready'}
          onClick={() => notifyPlaceholder('Frame capture')}
        >
          <ImageDown size={14} />
          Frame
        </button>
        <button
          type="button"
          className={styles.toolbarButton}
          onClick={() => notifyPlaceholder('Export')}
        >
          <FileOutput size={14} />
          Export
        </button>
        <button
          type="button"
          className={styles.toolbarButton}
          onClick={() => notifyPlaceholder('Plate (LPR Console)')}
        >
          <Target size={14} />
          Plate
        </button>
        <button
          type="button"
          className={styles.toolbarButton}
          onClick={() => notifyPlaceholder('AI (Evidence Console)')}
        >
          <Brain size={14} />
          AI
        </button>
        <button
          type="button"
          className={styles.toolbarButton}
          disabled={!activeFile}
          onClick={() => notifyPlaceholder('Compact')}
        >
          <Archive size={14} />
          Compact
        </button>
        <button
          type="button"
          className={styles.primaryButton}
          disabled={isImporting}
          onClick={() => void openImportVideoDialog()}
        >
          <Import size={14} />
          Import
        </button>
      </div>
    </section>
  );
};
