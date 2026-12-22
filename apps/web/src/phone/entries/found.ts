import type { EntryDto } from "@fileso/contracts";
import { queryClient } from "@web/api/queries";
import { deleteEntry } from "@web/api/routes/files";
import type { Place } from "@web/files/place";

/** A file or folder and where it is. */
export type Found = { entry: EntryDto; place: Place };

export function keyOf({ device, share, path }: Place): string {
  return `${device ?? ""}:${share}/${path}`;
}

export function sizeOf(found: readonly Found[]): number {
  return found.reduce((sum, { entry }) => sum + entry.size, 0);
}

export async function deleteAll(found: readonly Found[], recursive = true): Promise<void> {
  try {
    for (const { place } of found) await deleteEntry(place, recursive);
  } finally {
    refreshFiles();
  }
}

/** After a change every list and count can be different. */
export function refreshFiles(): void {
  void queryClient.invalidateQueries();
}
