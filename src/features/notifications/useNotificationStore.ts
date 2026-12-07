import { create } from 'zustand';
import type { AppNotification, NotificationLevel, NotifyOptions } from './types';

const MAX_VISIBLE_NOTIFICATIONS = 3;

const DEFAULT_DURATIONS: Record<NotificationLevel, number> = {
  info: 3200,
  success: 3000,
  warning: 4200,
  error: 5200,
};

interface NotificationStoreState {
  items: AppNotification[];
  push: (options: NotifyOptions) => string;
  dismiss: (id: string) => void;
  clear: () => void;
}

let seq = 0;

export const useNotificationStore = create<NotificationStoreState>((set) => ({
  items: [],

  push: (options) => {
    const level: NotificationLevel = options.level ?? 'info';
    const durationMs = options.durationMs ?? DEFAULT_DURATIONS[level];
    const now = Date.now();
    const id = `notif-${++seq}-${now}`;

    set((state) => {
      const deduplicated = state.items.filter(
        (item) => !(item.level === level && item.message === options.message),
      );
      const nextItem: AppNotification = {
        id,
        level,
        title: options.title,
        message: options.message,
        durationMs,
        createdAt: now,
      };
      const next = [...deduplicated, nextItem];
      return {
        items: next.slice(-MAX_VISIBLE_NOTIFICATIONS),
      };
    });

    return id;
  },

  dismiss: (id) => {
    set((state) => ({
      items: state.items.filter((item) => item.id !== id),
    }));
  },

  clear: () => set({ items: [] }),
}));

export const notify = {
  push: (options: NotifyOptions) => useNotificationStore.getState().push(options),
  info: (message: string, title?: string) =>
    useNotificationStore.getState().push({ level: 'info', message, title }),
  success: (message: string, title?: string) =>
    useNotificationStore.getState().push({ level: 'success', message, title }),
  warning: (message: string, title?: string) =>
    useNotificationStore.getState().push({ level: 'warning', message, title }),
  error: (message: string, title?: string) =>
    useNotificationStore.getState().push({ level: 'error', message, title }),
  dismiss: (id: string) => useNotificationStore.getState().dismiss(id),
};
