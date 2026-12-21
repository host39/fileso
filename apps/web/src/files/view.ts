import type { EntryDto } from "@fileso/contracts";
import { type Family, kindOf } from "@web/files/kinds";

export type Sort = "name" | "size" | "modified" | "kind";

/** Which entries of a folder to show, and in which order. */
export type View = {
  text: string;
  family: Family | "any";
  /** Changed within this many days, 0 for any time. */
  days: number;
  /** At least this many bytes. */
  size: number;
  sort: Sort;
  descending: boolean;
};

export const PLAIN_VIEW: View = {
  text: "",
  family: "any",
  days: 0,
  size: 0,
  sort: "name",
  descending: false,
};

const DAY_MS = 24 * 60 * 60 * 1000;

const names = new Intl.Collator("en", { numeric: true, sensitivity: "base" });

const COMPARE: Record<Sort, (a: EntryDto, b: EntryDto) => number> = {
  name: () => 0,
  size: (a, b) => a.size - b.size,
  modified: (a, b) => Date.parse(a.modifiedAt ?? "0") - Date.parse(b.modifiedAt ?? "0"),
  kind: (a, b) => names.compare(kindOf(a).name, kindOf(b).name),
};

/** Folders stay in front, and equal entries are in the order of their names. */
export function arrange(entries: readonly EntryDto[], view: View, now: number): EntryDto[] {
  const text = view.text.trim().toLowerCase();
  const shown = entries.filter(
    (entry) =>
      (!text || entry.name.toLowerCase().includes(text)) &&
      (view.family === "any" || kindOf(entry).family === view.family) &&
      (!view.days || now - Date.parse(entry.modifiedAt ?? "0") <= view.days * DAY_MS) &&
      (!view.size || (entry.kind === "file" && entry.size >= view.size))
  );
  const direction = view.descending ? -1 : 1;
  const compare = COMPARE[view.sort];
  return shown.sort(
    (a, b) =>
      Number(b.kind === "folder") - Number(a.kind === "folder") ||
      direction * (compare(a, b) || names.compare(a.name, b.name))
  );
}
