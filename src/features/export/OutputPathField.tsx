import React from 'react';
import { FolderOpen } from 'lucide-react';
import type { MediaFile } from '../../bindings/tauri';
import { activeExtension, suggestedFilename, useExportStore } from './useExportStore';
import styles from './ExportConsole.module.css';

interface OutputPathFieldProps {
  file: MediaFile;
  disabled: boolean;
}

export const OutputPathField: React.FC<OutputPathFieldProps> = ({ file, disabled }) => {
  const mode = useExportStore((s) => s.mode);
  const videoFormat = useExportStore((s) => s.videoFormat);
  const imageFormat = useExportStore((s) => s.imageFormat);
  const outputPath = useExportStore((s) => s.outputPath);
  const setOutputPath = useExportStore((s) => s.setOutputPath);
  const pickOutputPath = useExportStore((s) => s.pickOutputPath);

  const ext = activeExtension(mode, videoFormat, imageFormat);

  return (
    <div className={styles.fieldRow}>
      <span className={styles.fieldLabel}>Save to</span>
      <div className={styles.pathGroup}>
        <input
          type="text"
          disabled={disabled}
          value={outputPath}
          placeholder={suggestedFilename(file.name, ext)}
          onChange={(e) => setOutputPath(e.target.value)}
          className={styles.pathInput}
        />
        <button
          type="button"
          disabled={disabled}
          className={styles.browseBtn}
          onClick={() => void pickOutputPath(file)}
          aria-label="Choose output path"
        >
          <FolderOpen size={15} />
        </button>
      </div>
    </div>
  );
};
