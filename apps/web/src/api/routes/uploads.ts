// Resumable uploads with the tus 1.0 protocol. See `docs/transfers.md`.

import { listResponseSchema, type UploadDto, uploadSchema } from "@fileso/contracts";
import { addressOf, failure, fetchJson, requestHeaders, send } from "@web/api/client";
import { filesOf } from "@web/api/routes/files";
import type { Place } from "@web/files/place";

const TUS = { "Tus-Resumable": "1.0.0" };
/** A connection that moves no byte for this long is given up. */
const STALL_MS = 60_000;

const uploads = listResponseSchema(uploadSchema);

const uploadPath = (device: string | null, id: string) => `${filesOf(device)}/uploads/${id}`;

function base64(text: string): string {
  return btoa(String.fromCodePoint(...new TextEncoder().encode(text)));
}

export async function fetchUploads(device: string | null): Promise<UploadDto[]> {
  return (await fetchJson(`${filesOf(device)}/uploads`, uploads)).items;
}

/** Starts an upload and returns its id. */
export async function createUpload(
  target: Place,
  size: number,
  overwrite: boolean,
  signal: AbortSignal
): Promise<string> {
  const metadata = [`share ${base64(target.share)}`, `path ${base64(target.path)}`];
  if (overwrite) metadata.push(`overwrite ${base64("true")}`);
  const answer = await send(`${filesOf(target.device)}/uploads`, {
    method: "POST",
    headers: { ...TUS, "Upload-Length": String(size), "Upload-Metadata": metadata.join(",") },
    signal,
  });
  const id = answer.headers.get("Location")?.split("/").pop();
  if (!id) throw new Error("The server did not name the upload.");
  return id;
}

/** How many bytes the server holds. Ends a request for this upload that is still open. */
export async function fetchOffset(
  device: string | null,
  id: string,
  signal: AbortSignal
): Promise<number> {
  const answer = await send(uploadPath(device, id), { method: "HEAD", headers: TUS, signal });
  return Number(answer.headers.get("Upload-Offset"));
}

/**
 * Sends `part`, which starts at `offset`, and returns the next offset. `fetch` cannot report the
 * progress of a request body, so this uses the older API.
 */
export function sendPart(
  device: string | null,
  id: string,
  offset: number,
  part: Blob,
  onProgress: (sent: number) => void,
  signal: AbortSignal
): Promise<number> {
  const path = uploadPath(device, id);
  return new Promise((resolve, reject) => {
    const request = new XMLHttpRequest();
    let stalled = 0;
    const abort = () => request.abort();
    const watch = () => {
      clearTimeout(stalled);
      stalled = window.setTimeout(abort, STALL_MS);
    };
    const broken = () => reject(signal.aborted ? signal.reason : new TypeError("Connection lost"));
    request.open("PATCH", addressOf(path));
    const headers = {
      ...requestHeaders(),
      ...TUS,
      "Upload-Offset": String(offset),
      "Content-Type": "application/offset+octet-stream",
    };
    for (const [name, value] of Object.entries(headers)) request.setRequestHeader(name, value);
    request.upload.onprogress = (event) => {
      watch();
      onProgress(offset + event.loaded);
    };
    // The server answers once the bytes are on its disk, which can take a while for a large file.
    request.upload.onload = () => clearTimeout(stalled);
    request.onload = () => {
      if (request.status === 204) resolve(Number(request.getResponseHeader("Upload-Offset")));
      else reject(failure(request.status, request.responseText, path));
    };
    request.onerror = broken;
    request.onabort = broken;
    request.onloadend = () => {
      clearTimeout(stalled);
      signal.removeEventListener("abort", abort);
    };
    if (signal.aborted) return broken();
    signal.addEventListener("abort", abort);
    watch();
    request.send(part);
  });
}

/** Stores an upload whose name was taken, under `path`. */
export async function finishUpload(
  device: string | null,
  id: string,
  path: string,
  overwrite: boolean
): Promise<void> {
  const body = { path, overwrite };
  await send(`${uploadPath(device, id)}/finish`, { method: "POST", body });
}

export async function cancelUpload(device: string | null, id: string): Promise<void> {
  await send(uploadPath(device, id), { method: "DELETE", headers: TUS });
}
