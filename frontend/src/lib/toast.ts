import { writable } from 'svelte/store';

export type ToastType = 'info' | 'success' | 'warning' | 'error';

export interface ToastMessage {
  id: string;
  type: ToastType;
  message: string;
  duration?: number;
}

const { subscribe, update } = writable<ToastMessage[]>([]);

export const toasts = {
  subscribe,
  send: (message: string, type: ToastType = 'info', duration: number = 4000) => {
    const id = Math.random().toString(36).substring(2, 9);
    update((all) => [...all, { id, type, message, duration }]);
    if (duration > 0) {
      setTimeout(() => {
        update((all) => all.filter((t) => t.id !== id));
      }, duration);
    }
  },
  remove: (id: string) => update((all) => all.filter((t) => t.id !== id)),
};
