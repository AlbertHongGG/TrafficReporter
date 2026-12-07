import React from 'react';
import { AlertCircle, Import } from 'lucide-react';
import { useMediaStore } from '../../stores/useMediaStore';
import { DropOverlay } from './DropOverlay';
import { MediaFileCard } from './MediaFileCard';
import { openImportVideoDialog, openRelinkVideoDialog } from './mediaDialogs';
import { useMediaDrop } from './useMediaDrop';
import styles from './MediaBin.module.css';

interface MediaBinProps {
  onBeforeFileSwitch?: () => void;
}

export const MediaBin: React.FC<MediaBinProps> = ({ onBeforeFileSwitch }) => {
  const files = useMediaStore((s) => s.snapshot.files);
  const activeFileId = useMediaStore((s) => s.snapshot.activeFileId);
  const setActiveFile = useMediaStore((s) => s.setActiveFile);
  const removeFile = useMediaStore((s) => s.removeFile);
  const isDropActive = useMediaDrop();

  const missingCount = files.filter((f) => f.status === 'missing').length;

  const handleSelect = (fileId: string) => {
    if (fileId === activeFileId) return;
    onBeforeFileSwitch?.();
    void setActiveFile(fileId);
  };

  const handleRemove = (fileId: string) => {
    if (fileId === activeFileId) {
      onBeforeFileSwitch?.();
    }
    void removeFile(fileId);
  };

  return (
    <aside className={styles.binPanel}>
      <DropOverlay visible={isDropActive} />

      <div className={styles.panelHeader}>
        <h2>Files</h2>
        <span className={styles.badge}>{files.length}</span>
      </div>

      {missingCount > 0 && (
        <div className={styles.missingSummary}>
          <AlertCircle size={15} />
          <span>{missingCount} file(s) missing. Relink them before playback.</span>
        </div>
      )}

      <div className={styles.assetList}>
        {files.length === 0 && (
          <button
            type="button"
            className={styles.emptyState}
            onClick={() => void openImportVideoDialog()}
            aria-label="Import video files"
          >
            <Import size={20} />
          </button>
        )}

        {files.map((file) => (
          <MediaFileCard
            key={file.id}
            file={file}
            selected={file.id === activeFileId}
            onSelect={handleSelect}
            onRelink={(id) => void openRelinkVideoDialog(id)}
            onRemove={handleRemove}
          />
        ))}
      </div>
    </aside>
  );
};
