import React from 'react';
import type { CompressionPreset, ImageFormat } from '../../bindings/tauri';
import { Select } from '../../components/ui/Select';
import { useExportStore } from './useExportStore';
import styles from './ExportConsole.module.css';

const IMAGE_FORMAT_OPTIONS = [
  { value: 'jpg', label: 'JPG' },
  { value: 'webp', label: 'WebP' },
  { value: 'png', label: 'PNG' },
] as const;

const QUALITY_OPTIONS = [
  { value: 'high', label: 'High' },
  { value: 'balanced', label: 'Balanced' },
  { value: 'compact', label: 'Compact' },
] as const;

interface FrameSettingsFormProps {
  disabled: boolean;
}

export const FrameSettingsForm: React.FC<FrameSettingsFormProps> = ({ disabled }) => {
  const format = useExportStore((s) => s.imageFormat);
  const quality = useExportStore((s) => s.imageQuality);
  const includeMarkers = useExportStore((s) => s.includeMarkers);
  const setFormat = useExportStore((s) => s.setImageFormat);
  const setQuality = useExportStore((s) => s.setImageQuality);
  const setIncludeMarkers = useExportStore((s) => s.setIncludeMarkers);

  return (
    <>
      <div className={styles.grid2}>
        <div className={styles.field}>
          <span className={styles.fieldLabel}>Format</span>
          <Select<ImageFormat>
            disabled={disabled}
            options={IMAGE_FORMAT_OPTIONS}
            value={format}
            onChange={setFormat}
            ariaLabel="Image format"
          />
        </div>

        <div className={styles.field}>
          <span className={styles.fieldLabel}>Quality</span>
          <Select<CompressionPreset>
            disabled={disabled || format === 'png'}
            options={QUALITY_OPTIONS}
            value={quality}
            onChange={setQuality}
            ariaLabel="Image quality"
          />
        </div>
      </div>

      <div className={styles.field}>
        <span className={styles.fieldLabel}>Markers</span>
        <button
          type="button"
          role="switch"
          aria-checked={includeMarkers}
          disabled={disabled}
          className={styles.toggleRow}
          onClick={() => setIncludeMarkers(!includeMarkers)}
        >
          <span>Include ROI Markers</span>
          <span className={`${styles.togglePill} ${includeMarkers ? styles.togglePillActive : ''}`}>
            <span className={styles.toggleThumb} />
          </span>
        </button>
      </div>
    </>
  );
};
