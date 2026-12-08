import React from 'react';
import type { CompressionPreset, ResolutionCap, VideoCodec, VideoFormat } from '../../bindings/tauri';
import { SegmentedControl } from '../../components/ui/SegmentedControl';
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

const RESOLUTION_OPTIONS = [
  { value: 'original', label: 'Original' },
  { value: 'p1080', label: '1080p' },
  { value: 'p720', label: '720p' },
] as const;

interface VideoSettingsFormProps {
  disabled: boolean;
}

export const VideoSettingsForm: React.FC<VideoSettingsFormProps> = ({ disabled }) => {
  const format = useExportStore((s) => s.videoFormat);
  const codec = useExportStore((s) => s.videoCodec);
  const quality = useExportStore((s) => s.videoQuality);
  const resolution = useExportStore((s) => s.resolution);
  const setFormat = useExportStore((s) => s.setVideoFormat);
  const setCodec = useExportStore((s) => s.setVideoCodec);
  const setQuality = useExportStore((s) => s.setVideoQuality);
  const setResolution = useExportStore((s) => s.setResolution);

  return (
    <>
      <div className={styles.fieldRow}>
        <span className={styles.fieldLabel}>Format</span>
        <SegmentedControl<VideoFormat>
          fullWidth
          disabled={disabled}
          options={FORMAT_OPTIONS}
          value={format}
          onChange={setFormat}
          ariaLabel="Video format"
        />
      </div>

      <div className={styles.fieldRow}>
        <span className={styles.fieldLabel}>Codec</span>
        <SegmentedControl<VideoCodec>
          fullWidth
          disabled={disabled}
          options={CODEC_OPTIONS}
          value={codec}
          onChange={setCodec}
          ariaLabel="Video codec"
        />
      </div>

      <div className={styles.fieldRow}>
        <span className={styles.fieldLabel}>Quality</span>
        <SegmentedControl<CompressionPreset>
          fullWidth
          disabled={disabled}
          options={QUALITY_OPTIONS}
          value={quality}
          onChange={setQuality}
          ariaLabel="Video quality"
        />
      </div>

      <div className={styles.fieldRow}>
        <span className={styles.fieldLabel}>Resolution</span>
        <SegmentedControl<ResolutionCap>
          fullWidth
          disabled={disabled}
          options={RESOLUTION_OPTIONS}
          value={resolution}
          onChange={setResolution}
          ariaLabel="Video resolution"
        />
      </div>
    </>
  );
};
