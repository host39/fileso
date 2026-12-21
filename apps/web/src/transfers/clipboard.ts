import { createStore, useStore } from "@web/state/storage";
import type { Item } from "@web/transfers/add";

/** What was copied in this tab, ready to paste. */
const store = createStore<readonly Item[]>([]);

export const copyItems = store.set;

export function useClipboard(): readonly Item[] {
  return useStore(store);
}
