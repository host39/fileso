import {
  foundEntrySchema,
  type Group,
  groupSummarySchema,
  listResponseSchema,
  type StorageDto,
  storageSchema,
} from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchJson } from "@web/api/client";
import type { Found } from "@web/phone/entries/found";

const storages = listResponseSchema(storageSchema);
const summary = listResponseSchema(groupSummarySchema);
const entries = listResponseSchema(foundEntrySchema);

export const PAGE = 1000;

export function useStorages() {
  return useQuery({
    queryKey: ["storages"],
    queryFn: async ({ signal }) => (await fetchJson("/storages", storages, { signal })).items,
  });
}

/** The name of a storage, for its share. */
export function useStorageName(): (share: string) => string {
  const { data } = useStorages();
  return (share) => data?.find((storage) => storage.share === share)?.name ?? share;
}

export function usedOf({ size, free }: StorageDto): number {
  return Math.max(0, size - free);
}

/** Looks through the whole phone, which takes seconds when it holds many files. */
export function useSummary() {
  return useQuery({
    queryKey: ["library", "summary"],
    queryFn: async ({ signal }) => (await fetchJson("/library", summary, { signal })).items,
    staleTime: 60_000,
  });
}

export async function fetchGroup(
  group: Group,
  text: string,
  offset: number,
  signal?: AbortSignal
): Promise<{ items: Found[]; total: number }> {
  const query = new URLSearchParams({ text, offset: String(offset), limit: String(PAGE) });
  const page = await fetchJson(`/library/${group}?${query}`, entries, { signal });
  const items = page.items.map(({ share, entry }) => ({
    entry,
    place: { device: null, share, path: entry.path },
  }));
  return { items, total: page.total };
}

/** Everything in `group`. */
export async function fetchWholeGroup(group: Group, signal?: AbortSignal): Promise<Found[]> {
  const found: Found[] = [];
  for (let offset = 0; ; offset += PAGE) {
    const { items, total } = await fetchGroup(group, "", offset, signal);
    found.push(...items);
    if (offset + PAGE >= total) return found;
  }
}
