import React from 'react';
import { AlertCircle, X } from 'lucide-react';
import styles from './NoticeBanner.module.css';

interface NoticeBannerProps {
  message: string | null;
  onDismiss: () => void;
}

export const NoticeBanner: React.FC<NoticeBannerProps> = ({ message, onDismiss }) => {
  if (!message) return null;

  return (
    <section className={styles.noticeBar} role="alert">
      <div className={styles.noticeContent}>
        <AlertCircle size={15} />
        <span>{message}</span>
      </div>
      <button type="button" className={styles.dismissBtn} onClick={onDismiss} aria-label="Dismiss notice">
        <X size={13} />
      </button>
    </section>
  );
};
