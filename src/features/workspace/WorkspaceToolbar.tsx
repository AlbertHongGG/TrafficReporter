import React from 'react';
import { Brain, FileOutput, Import, Target } from 'lucide-react';
import { commands } from '../../bindings/tauri';
import { openImportVideoDialog } from '../media-bin/mediaDialogs';
import { notify } from '../notifications/useNotificationStore';
import { useMediaStore } from '../../stores/useMediaStore';
import styles from './Workspace.module.css';

export const WorkspaceToolbar: React.FC = () => {
  const isImporting = useMediaStore((s) => s.isImporting);

  const handleOpenConsole = async (kind: 'export' | 'plate') => {
    const res = await commands.windowOpenConsole(kind);
    if (res.status === 'error') {
      notify.error(res.error.message);
    }
  };

  const notifyPlaceholder = (featureName: string) => {
    notify.info(`${featureName} module is scheduled for the next implementation phase.`);
  };

  return (
    <section className={styles.toolbar}>
      <div className={styles.toolbarActions}>
        <button
          type="button"
          className={styles.toolbarButton}
          onClick={() => void handleOpenConsole('export')}
        >
          <FileOutput size={14} />
          Export
        </button>
        <button
          type="button"
          className={styles.toolbarButton}
          onClick={() => void handleOpenConsole('plate')}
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
