import { nameOf } from "@web/files/place";
import type { Found } from "@web/phone/entries/found";
import { createStore, useStore } from "@web/state/storage";
import type { Item } from "@web/transfers/add";

/** What was copied or cut, ready to paste. */
export type Held = { moves: boolean; items: Extract<Item, { type: "entry" }>[] };

const store = createStore<Held | null>(null);

export const hold = store.set;

export function useHeld(): Held | null {
  return useStore(store);
}

export function holdAll(found: readonly Found[], moves: boolean): void {
  hold({
    moves,
    items: found.map(({ entry, place }) => ({ type: "entry", name: nameOf(place), entry, place })),
  });
}
