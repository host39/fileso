import { createStore, useStore } from "@web/state/storage";

export type Notice = {
  id: number;
  tone: "info" | "warning";
  title: string;
  text?: string;
  action?: { label: string; run: () => void };
};

const PATIENCE_MS = 8000;

const store = createStore<readonly Notice[]>([]);
let last = 0;

export function useNotices(): readonly Notice[] {
  return useStore(store);
}

export function dismiss(id: number): void {
  store.set(store.get().filter((notice) => notice.id !== id));
}

export function notify(
  tone: Notice["tone"],
  title: string,
  text?: string,
  action?: Notice["action"]
): void {
  last += 1;
  const notice = { id: last, tone, title, text, action };
  store.set([...store.get().slice(-2), notice]);
  setTimeout(() => dismiss(notice.id), PATIENCE_MS);
}
