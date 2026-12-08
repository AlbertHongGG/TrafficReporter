import React, { useMemo } from 'react';
import type {
  CompressionPreset,
  MediaFile,
  ResolutionCap,
  VideoCodec,
  VideoFormat,
} from '../../bindings/tauri';
import { Select } from '../../components/ui/Select';
import { buildResolutionOptions, normalizeResolutionCap } from './resolutionOptions';
import { useExportStore } from './useExportStore';
import styles from './ExportConsole.module.css';

const FORMAT_OPTIONS = [
  { value: 'mp4', label: 'MP4' },
  { value: 'mkv', label: 'MKV' },
] as const;

const CODEC_OPTIONS = [
  { value: 'h264', label: 'H.264' },
  { value: 'h265', label: 'H.265' },
  { value: 'av1', label: 'AV1' },
] as const;

const QUALITY_OPTIONS = [
  { value: 'high', label: 'High' },
  { value: 'balanced', label: 'Balanced' },
  { value: 'compact', label: 'Compact' },
] as const;

interface VideoSettingsFormProps {
  file: MediaFile;
  disabled: boolean;
}

export const VideoSettingsForm: React.FC<VideoSettingsFormProps> = ({ file, disabled }) => {
  const format = useExportStore((s) => s.videoFormat);
  const codec = useExportStore((s) => s.videoCodec);
  const quality = useExportStore((s) => s.videoQuality);
  const resolution = useExportStore((s) => s.resolution);
  const setFormat = useExportStore((s) => s.setVideoFormat);
  const setCodec = useExportStore((s) => s.setVideoCodec);
  const setQuality = useExportStore((s) => s.setVideoQuality);
  const setResolution = useExportStore((s) => s.setResolution);

  const resolutionOptions = useMemo(
    () => buildResolutionOptions(file.width, file.height),
    [file.width, file.height],
  );
  const effectiveResolution = normalizeResolutionCap(resolution, file.width, file.height);

  return (
    <div className={styles.grid2}>
      <div className={styles.field}>
        <span className={styles.fieldLabel}>Format</span>
        <Select<VideoFormat>
          disabled={disabled}
          options={FORMAT_OPTIONS}
          value={format}
          onChange={setFormat}
          ariaLabel="Video format"
        />
      </div>

      <div className={styles.field}>
        <span className={styles.fieldLabel}>Codec</span>
        <Select<VideoCodec>
          disabled={disabled}
          options={CODEC_OPTIONS}
          value={codec}
          onChange={setCodec}
          ariaLabel="Video codec"
        />
      </div>

      <div className={styles.field}>
        <span className={styles.fieldLabel}>Resolution</span>
        <Select<ResolutionCap>
          disabled={disabled}
          options={resolutionOptions}
          value={effectiveResolution}
          onChange={setResolution}
          ariaLabel="Video resolution"
        />
      </div>

      <div className={styles.field}>
        <span className={styles.fieldLabel}>Quality</span>
        <Select<CompressionPreset>
          disabled={disabled}
          options={QUALITY_OPTIONS}
          value={quality}
          onChange={setQuality}
          ariaLabel="Video quality"
        />
      </div>
    </div>
  );
};
