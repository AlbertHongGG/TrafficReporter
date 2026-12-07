export type NotificationLevel = 'info' | 'success' | 'warning' | 'error';

export interface AppNotification {
  id: string;
  level: NotificationLevel;
  title?: string;
  message: string;
  durationMs: number;
  createdAt: number;
}

export interface NotifyOptions {
  level?: NotificationLevel;
  title?: string;
  message: string;
  durationMs?: number;
}
