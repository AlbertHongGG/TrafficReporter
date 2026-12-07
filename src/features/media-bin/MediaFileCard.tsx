import React from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Film, Link2, Trash2 } from 'lucide-react';
import type { MediaFile } from '../../bindings/tauri';
import { formatTransportTime } from '../timeline/timelineMath';
import styles from './MediaBin.module.css';

interface MediaFileCardProps {
  file: MediaFile;
  selected: boolean;
  onSelect: (fileId: string) => void;
  onRelink: (fileId: string) => void;
  onRemove: (fileId: string) => void;
}

export const MediaFileCard: React.FC<MediaFileCardProps> = ({
  file,
  selected,
  onSelect,
  onRelink,
  onRemove,
}) => {
  const isMissing = file.status === 'missing';
  const thumbSrc = !isMissing && file.thumbnailPath ? convertFileSrc(file.thumbnailPath) : null;

  const cardClasses = [
    styles.assetCard,
    isMissing ? styles.assetCardMissing : '',
    selected ? styles.assetCardSelected : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div className={cardClasses}>
      <button type="button" className={styles.assetSelectBtn} onClick={() => onSelect(file.id)}>
        <div className={styles.assetVisual}>
          {thumbSrc ? (
            <img className={styles.assetThumb} src={thumbSrc} alt={file.name} />
          ) : (
            <Film size={16} />
          )}
        </div>
        <div className={styles.assetMeta}>
          <strong>{file.name}</strong>
          <span>{formatTransportTime(file.durationMs)}</span>
          <span>{isMissing ? 'Missing file' : `${file.clips.length} segment(s)`}</span>
        </div>
      </button>

      <div className={styles.assetActions}>
        {isMissing && (
          <button
            type="button"
            className={styles.cardActionBtn}
            onClick={() => onRelink(file.id)}
            aria-label={`Relink ${file.name}`}
          >
            <Link2 size={14} />
          </button>
        )}
        <button
          type="button"
          className={styles.cardActionBtn}
          onClick={() => onRemove(file.id)}
          aria-label={`Remove ${file.name}`}
        >
          <Trash2 size={14} />
        </button>
      </div>
    </div>
  );
};
