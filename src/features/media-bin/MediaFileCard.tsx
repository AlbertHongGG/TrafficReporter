import React, { useEffect, useState } from 'react';
import { Film, Link2, Trash2 } from 'lucide-react';
import type { MediaFile } from '../../bindings/tauri';
import { formatTransportTime } from '../timeline/timelineMath';
import { getVideoThumbnail } from './videoThumbnail';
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
  const [thumbUrl, setThumbUrl] = useState<string | null>(null);

  useEffect(() => {
    if (isMissing) return;
    let active = true;
    void getVideoThumbnail(file.path).then((url) => {
      if (active && url) setThumbUrl(url);
    });
    return () => {
      active = false;
    };
  }, [file.path, isMissing]);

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
          {thumbUrl && !isMissing ? (
            <img className={styles.assetThumb} src={thumbUrl} alt={file.name} />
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
