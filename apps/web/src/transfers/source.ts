import { fetchPart } from "@web/api/routes/files";
import type { Place } from "@web/files/place";

/** Where the bytes of an upload come from. Reads any part again after an interruption. */
export type Source = {
  size: number;
  read: (start: number, end: number, signal: AbortSignal) => Promise<Blob>;
};

export function fileSource(file: File): Source {
  return { size: file.size, read: async (start, end) => file.slice(start, end) };
}

/** A file on one device on its way to another: this page fetches each part and sends it on. */
export function remoteSource(place: Place, size: number, revision: string): Source {
  return { size, read: (start, end, signal) => fetchPart(place, revision, start, end, signal) };
}
