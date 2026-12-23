import { isSame, type Place } from "@web/files/place";
import type { Item } from "@web/transfers/add";

let waiting: { target: Place; items: Item[] } | null = null;

/** Keeps files that one folder could not take for the next one that opens. */
export function passOn(target: Place, items: Item[]): void {
  waiting = { target, items };
}

/** The files that are meant for `folder`, once. */
export function takeOver(folder: Place): Item[] {
  const items = waiting && isSame(waiting.target, folder) ? waiting.items : [];
  waiting = null;
  return items;
}
