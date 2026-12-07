import React, { useEffect, useState } from 'react';
import { AlertCircle, AlertTriangle, CheckCircle2, Info, X } from 'lucide-react';
import type { AppNotification, NotificationLevel } from './types';
import { useNotificationStore } from './useNotificationStore';
import styles from './Notification.module.css';

const LEVEL_ICON: Record<NotificationLevel, React.ReactNode> = {
  info: <Info size={13} />,
  success: <CheckCircle2 size={13} />,
  warning: <AlertTriangle size={13} />,
  error: <AlertCircle size={13} />,
};

interface NotificationToastProps {
  item: AppNotification;
  onDismiss: (id: string) => void;
}

const NotificationToast: React.FC<NotificationToastProps> = ({ item, onDismiss }) => {
  const [paused, setPaused] = useState(false);

  useEffect(() => {
    if (paused || item.durationMs <= 0) return;
    const timer = window.setTimeout(() => onDismiss(item.id), item.durationMs);
    return () => window.clearTimeout(timer);
  }, [item.durationMs, item.id, onDismiss, paused]);

  return (
    <div
      role="status"
      aria-live={item.level === 'error' ? 'assertive' : 'polite'}
      data-level={item.level}
      className={styles.toast}
      onMouseEnter={() => setPaused(true)}
      onMouseLeave={() => setPaused(false)}
    >
      <span className={styles.iconBadge}>{LEVEL_ICON[item.level]}</span>
      <div className={styles.body}>
        {item.title && <strong className={styles.title}>{item.title}</strong>}
        <span className={styles.message}>{item.message}</span>
      </div>
      <button
        type="button"
        className={styles.closeBtn}
        onClick={() => onDismiss(item.id)}
        aria-label="Dismiss notification"
      >
        <X size={12} />
      </button>
    </div>
  );
};

export const NotificationHost: React.FC = () => {
  const items = useNotificationStore((s) => s.items);
  const dismiss = useNotificationStore((s) => s.dismiss);

  if (items.length === 0) return null;

  return (
    <div className={styles.host} aria-label="Notifications">
      {items.map((item) => (
        <NotificationToast key={item.id} item={item} onDismiss={dismiss} />
      ))}
    </div>
  );
};
