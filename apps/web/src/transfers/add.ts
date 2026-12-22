// Turns what a person drops, chooses or pastes into transfers.

import type { EntryDto } from "@fileso/contracts";
import { ApiError } from "@web/api/client";
import { createFolder, fetchFolder } from "@web/api/routes/files";
import { child, freeName, isSame, type Place, parent } from "@web/files/place";
import { addTransfers, type NewTransfer } from "@web/transfers/queue";
import { fileSource, remoteSource } from "@web/transfers/source";

/** Something to put into a folder under `name`. */
export type Item =
  | { type: "file"; name: string; file: File }
  | { type: "folder"; name: string; folder: FileSystemDirectoryEntry }
  | { type: "entry"; name: string; entry: EntryDto; place: Place };

/** What to do with names that are taken. */
export type Choice = "replace" | "keep both" | "skip";

export function filesOf(files: Iterable<File>): Item[] {
  return Array.from(files, (file) => ({ type: "file", name: file.name, file }));
}

/** Reads what was dropped. Must run inside the event, which forgets its data afterwards. */
export function droppedItems(data: DataTransfer): Item[] {
  return Array.from(data.items).flatMap((item): Item[] => {
    const entry = item.webkitGetAsEntry();
    if (entry?.isDirectory) {
      return [{ type: "folder", name: entry.name, folder: entry as FileSystemDirectoryEntry }];
    }
    const file = item.getAsFile();
    return file ? [{ type: "file", name: file.name, file }] : [];
  });
}

/** The items whose name `folder` already holds. Copies beside their original just get a new name. */
export function conflicts(items: readonly Item[], folder: Place, present: readonly EntryDto[]) {
  const names = new Set(present.map((entry) => entry.name));
  return items.filter((item) => names.has(item.name) && !isBeside(item, folder));
}

function isBeside(item: Item, folder: Place): boolean {
  if (item.type !== "entry") return false;
  const home = parent(item.place);
  return home !== null && isSame(home, folder);
}

export type Assigned<T extends Item> = { item: T; target: Place; replaces: boolean };

/** Where each item goes. Skipped ones are left out. */
export function assign<T extends Item>(
  folder: Place,
  items: readonly T[],
  present: readonly EntryDto[],
  choice: Choice
): Assigned<T>[] {
  const taken = new Set(present.map((entry) => entry.name));
  const clashing = new Set<Item>(conflicts(items, folder, present));
  return items.flatMap((item) => {
    if (clashing.has(item) && choice === "skip") return [];
    const replaces = clashing.has(item) && choice === "replace";
    const name = replaces ? item.name : freeName(item.name, taken);
    taken.add(name);
    return [{ item, target: child(folder, name), replaces }];
  });
}

export async function putInto(
  folder: Place,
  items: readonly Item[],
  present: readonly EntryDto[],
  choice: Choice
): Promise<void> {
  for (const { item, target, replaces } of assign(folder, items, present, choice)) {
    await put(target, item, replaces);
  }
}

async function put(target: Place, item: Item, overwrite: boolean): Promise<void> {
  if (item.type === "file") {
    const source = fileSource(item.file);
    addTransfers([{ target, from: null, source, size: source.size, overwrite }]);
    return;
  }
  if (item.type === "folder") {
    await makeFolder(target);
    for (const entry of await readFolder(item.folder)) await putDropped(target, entry, overwrite);
    return;
  }
  await putEntry(target, item.place, item.entry, overwrite);
}

async function putEntry(
  target: Place,
  from: Place,
  entry: EntryDto,
  overwrite: boolean
): Promise<void> {
  const { size, revision } = entry;
  if (from.device === target.device) {
    addTransfers([{ target, from, source: null, size, overwrite }]);
  } else if (entry.kind === "file") {
    const source = remoteSource(from, size, revision);
    addTransfers([{ target, from, source, size, overwrite }]);
  } else if (entry.kind === "folder") {
    await makeFolder(target);
    for (const inner of await fetchFolder(from)) {
      if (inner.isLink) continue;
      await putEntry(child(target, inner.name), child(from, inner.name), inner, overwrite);
    }
  }
}

async function putDropped(folder: Place, entry: FileSystemEntry, overwrite: boolean) {
  const target = child(folder, entry.name);
  if (entry.isDirectory) {
    await makeFolder(target);
    const inner = await readFolder(entry as FileSystemDirectoryEntry);
    for (const next of inner) await putDropped(target, next, overwrite);
    return;
  }
  const file = await new Promise<File>((resolve, reject) =>
    (entry as FileSystemFileEntry).file(resolve, reject)
  );
  const source = fileSource(file);
  const transfer: NewTransfer = { target, from: null, source, size: source.size, overwrite };
  addTransfers([transfer]);
}

/** A folder that is already there gets the new files added. */
async function makeFolder(place: Place): Promise<void> {
  try {
    await createFolder(place);
  } catch (error) {
    if (!(error instanceof ApiError && error.code === "ENTRY_EXISTS")) throw error;
  }
}

async function readFolder(folder: FileSystemDirectoryEntry): Promise<FileSystemEntry[]> {
  const reader = folder.createReader();
  const found: FileSystemEntry[] = [];
  for (;;) {
    // Browsers hand out a folder in parts of up to 100 entries.
    const part = await new Promise<FileSystemEntry[]>((resolve, reject) =>
      reader.readEntries(resolve, reject)
    );
    if (part.length === 0) return found;
    found.push(...part);
  }
}
