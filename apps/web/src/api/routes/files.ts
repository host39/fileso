import {
  copyResultSchema,
  type DiskDto,
  detailsResponseSchema,
  diskSchema,
  downloadLinkSchema,
  type EntryDto,
  entrySchema,
  listResponseSchema,
  type SearchResult,
  type ShareDto,
  searchResultSchema,
  shareSchema,
} from "@fileso/contracts";
import { addressOf, fetchJson, type RequestOptions, send } from "@web/api/client";
import type { Place } from "@web/files/place";

const PAGE = 1000;

const entries = listResponseSchema(entrySchema);
const entry = detailsResponseSchema(entrySchema);
const shares = listResponseSchema(shareSchema);
const copied = detailsResponseSchema(copyResultSchema);
const disks = listResponseSchema(diskSchema);
const found = detailsResponseSchema(searchResultSchema);
const link = detailsResponseSchema(downloadLinkSchema);

/** Where the files of a device are, or of the server itself for `null`. */
export function filesOf(device: string | null): string {
  return device === null ? "" : `/devices/${device}`;
}

function address({ device, share, path }: Place, resource: string): string {
  const query = new URLSearchParams({ path });
  return `${filesOf(device)}/shares/${encodeURIComponent(share)}/${resource}?${query}`;
}

export async function fetchShares(device: string | null, signal?: AbortSignal) {
  const { items } = await fetchJson(`${filesOf(device)}/shares`, shares, { signal });
  return items satisfies ShareDto[];
}

/** How full the disks behind the shares are. */
export async function fetchDisks(device: string | null): Promise<DiskDto[]> {
  return (await fetchJson(`${filesOf(device)}/disks`, disks)).items;
}

/** Files and folders below `folder` whose names have every word of `text`. */
export async function searchFolder(
  folder: Place,
  text: string,
  signal?: AbortSignal
): Promise<SearchResult> {
  const url = `${address(folder, "search")}&${new URLSearchParams({ text })}`;
  return (await fetchJson(url, found, { signal })).data;
}

/** Everything in a folder. */
export async function fetchFolder(folder: Place, signal?: AbortSignal): Promise<EntryDto[]> {
  const found: EntryDto[] = [];
  for (;;) {
    const url = `${address(folder, "entries")}&limit=${PAGE}&offset=${found.length}`;
    const { items, total } = await fetchJson(url, entries, { signal });
    found.push(...items);
    if (items.length === 0 || found.length >= total) return found;
  }
}

export async function createFolder(place: Place): Promise<EntryDto> {
  const url = `${filesOf(place.device)}/shares/${encodeURIComponent(place.share)}/folders`;
  return (await fetchJson(url, entry, { method: "POST", body: { path: place.path } })).data;
}

/** Deletes a file, or a folder with everything in it unless only an empty one may go. */
export async function deleteEntry(place: Place, recursive = true): Promise<void> {
  await send(`${address(place, "entry")}&recursive=${recursive}`, { method: "DELETE" });
}

/** Moves or renames within one device. */
export async function moveEntry(source: Place, target: Place, overwrite: boolean): Promise<void> {
  const place = ({ share, path }: Place) => ({ share, path });
  const body = { source: place(source), target: place(target), overwrite };
  await send(`${filesOf(source.device)}/entries/move`, { method: "POST", body });
}

/** Copies within one device. Returns how many links and special files were left out. */
export async function copyEntry(
  source: Place,
  target: Place,
  overwrite: boolean,
  signal: AbortSignal
): Promise<number> {
  const body = {
    source: { share: source.share, path: source.path },
    target: { share: target.share, path: target.path },
    overwrite,
  };
  const options = { method: "POST", body, signal };
  return (await fetchJson(`${filesOf(source.device)}/entries/copy`, copied, options)).data.skipped;
}

/** An address that opens the file without further sign-in, to save it or to play it. */
export async function fetchLink(file: Place): Promise<string> {
  const options: RequestOptions = { method: "POST", body: file };
  return (await fetchJson("/downloads", link, options)).data.url;
}

/** Opens the file on a phone, where the address itself proves who asks. */
export function directLink(file: Place): string {
  return addressOf(address(file, "content"));
}

/** Bytes `start` to `end` of the version of a file that has `revision`. */
export async function fetchPart(
  file: Place,
  revision: string,
  start: number,
  end: number,
  signal: AbortSignal
): Promise<Blob> {
  const headers = { Range: `bytes=${start}-${end - 1}`, "If-Range": `"${revision}"` };
  const answer = await send(address(file, "content"), { headers, signal });
  if (answer.status !== 206) {
    void answer.body?.cancel();
    throw new Error("The file changed while it was copied.");
  }
  return answer.blob();
}
