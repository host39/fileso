// Uploads and copies of this page. They run while the page is open, whichever screen it shows.

import { ApiError, describe, isConnectionProblem } from "@web/api/client";
import { copyEntry, fetchFolder } from "@web/api/routes/files";
import {
  cancelUpload,
  createUpload,
  fetchOffset,
  finishUpload,
  sendPart,
} from "@web/api/routes/uploads";
import { child, freeName, nameOf, type Place, parent } from "@web/files/place";
import { getSettings } from "@web/state/settings";
import { createStore, useStore } from "@web/state/storage";
import type { Source } from "@web/transfers/source";

/**
 * - `waiting`: for its turn
 * - `running`: also while it waits for a lost connection, with a `message`
 * - `taken`: the name is in use, so a person has to decide
 */
export type TransferState = "waiting" | "running" | "paused" | "failed" | "taken" | "finished";

export type Transfer = {
  id: number;
  target: Place;
  /** What is copied. `null` for a file from this computer. */
  from: Place | null;
  /** `null` when the server copies by itself, which reports no progress. */
  source: Source | null;
  size: number;
  sent: number;
  /** Bytes per second, 0 while unknown. */
  speed: number;
  state: TransferState;
  message: string | null;
  overwrite: boolean;
  /** The upload on the server. */
  upload: string | null;
  finishedAt: number | null;
};

export type NewTransfer = Pick<Transfer, "target" | "from" | "source" | "size" | "overwrite"> &
  Partial<Pick<Transfer, "upload">>;

/** Small enough for proxies that limit a request, and for a copy to hold in memory. */
const PART = 32 * 1024 * 1024;
const PAUSES_MS = [1000, 2000, 5000, 10_000, 30_000];

const store = createStore<readonly Transfer[]>([]);
const running = new Map<number, AbortController>();
const listeners = new Set<(target: Place) => void>();
let last = 0;

export const getTransfers = store.get;

export function useTransfers(): readonly Transfer[] {
  return useStore(store);
}

/** Calls `listener` with the place of every file or folder that arrived. */
export function onArrival(listener: (target: Place) => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function find(id: number): Transfer | undefined {
  return store.get().find((transfer) => transfer.id === id);
}

function change(id: number, values: Partial<Transfer>): void {
  store.set(
    store.get().map((transfer) => (transfer.id === id ? { ...transfer, ...values } : transfer))
  );
}

export function addTransfers(added: readonly NewTransfer[]): void {
  const transfers = added.map((transfer): Transfer => {
    last += 1;
    return {
      upload: null,
      ...transfer,
      id: last,
      sent: 0,
      speed: 0,
      state: "waiting",
      message: null,
      finishedAt: null,
    };
  });
  store.set([...store.get(), ...transfers]);
  startWaiting();
}

/** Goes on with an upload the server still holds, once its file was chosen again. */
export function resumeUpload(upload: string, target: Place, source: Source): void {
  addTransfers([{ target, from: null, source, size: source.size, overwrite: false, upload }]);
}

function startWaiting(): void {
  for (const transfer of store.get()) {
    if (running.size >= getSettings().uploadsAtOnce) return;
    if (transfer.state === "waiting" && !running.has(transfer.id)) void run(transfer.id);
  }
}

async function run(id: number): Promise<void> {
  const control = new AbortController();
  running.set(id, control);
  change(id, { state: "running", message: null, speed: 0 });
  await repeat(id, control.signal);
  running.delete(id);
  startWaiting();
}

/** Tries until the transfer is done, or trying again makes no sense. */
async function repeat(id: number, signal: AbortSignal): Promise<void> {
  const nextPause = growingPauses();
  for (let transfer = find(id); transfer && !signal.aborted; transfer = find(id)) {
    try {
      const skipped = await perform(transfer, signal);
      finish(id, transfer.target, skipped ? `Left out ${skipped} links or special files.` : null);
      return;
    } catch (error) {
      if (signal.aborted) return;
      const pause = nextPause((find(id) ?? transfer).sent);
      if (!(await recover(id, error, pause, signal))) return;
    }
  }
}

/** Longer after every failure, and short again once something was sent. */
function growingPauses(): (sent: number) => number {
  let attempt = -1;
  let known = 0;
  return (sent) => {
    attempt = sent > known ? 0 : Math.min(attempt + 1, PAUSES_MS.length - 1);
    known = sent;
    return PAUSES_MS[attempt] ?? 0;
  };
}

function finish(id: number, target: Place, message: string | null): void {
  const sent = find(id)?.size ?? 0;
  change(id, { target, state: "finished", sent, message, finishedAt: Date.now() });
  for (const listener of listeners) listener(target);
}

/** Whether to try again, after waiting for as long as it makes sense. */
async function recover(
  id: number,
  error: unknown,
  pause: number,
  signal: AbortSignal
): Promise<boolean> {
  const transfer = find(id);
  if (!transfer) return false;
  if (error instanceof ApiError && error.code === "ENTRY_EXISTS") {
    change(id, { state: "taken", speed: 0, message: `${nameOf(transfer.target)} already exists.` });
    return false;
  }
  if (transfer.upload && error instanceof ApiError && error.status === 404) {
    // The server gave the upload up, for example because it was away for a week.
    change(id, { upload: null, sent: 0 });
    return true;
  }
  if (transfer.upload && error instanceof ApiError && error.status === 409) return true;
  // The server may have made the copy, so trying again by itself could make a second one.
  const canRepeat = transfer.source !== null && isConnectionProblem(error);
  if (!canRepeat || !getSettings().autoResume) {
    change(id, { state: "failed", speed: 0, message: describe(error) });
    return false;
  }
  change(id, { speed: 0, message: `${describe(error)} Trying again soon.` });
  await wait(pause, signal);
  if (!signal.aborted) change(id, { message: null });
  return true;
}

/** Ends early when the browser is online again or `signal` aborts. */
function wait(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const done = () => {
      clearTimeout(timer);
      removeEventListener("online", done);
      signal.removeEventListener("abort", done);
      resolve();
    };
    const timer = setTimeout(done, ms);
    addEventListener("online", done);
    signal.addEventListener("abort", done);
  });
}

/** Does the work and returns how many links were left out. */
async function perform(transfer: Transfer, signal: AbortSignal): Promise<number> {
  const { id, target, from, source, size, overwrite } = transfer;
  if (!source) return from ? copyEntry(from, target, overwrite, signal) : 0;

  const { device } = target;
  let { upload } = transfer;
  let offset = 0;
  if (upload) {
    offset = await fetchOffset(device, upload, signal);
  } else {
    upload = await createUpload(target, size, overwrite, signal);
    change(id, { upload });
  }
  change(id, { sent: offset });
  const measure = speedometer(offset);
  while (offset < size) {
    const part = await source.read(offset, Math.min(offset + PART, size), signal);
    const progress = (sent: number) => change(id, { sent, speed: measure(sent) });
    offset = await sendPart(device, upload, offset, part, progress, signal);
  }
  return 0;
}

/** Measures the speed over the last few seconds. */
function speedometer(start: number): (sent: number) => number {
  const samples: [time: number, sent: number][] = [[performance.now(), start]];
  return (sent) => {
    const now = performance.now();
    samples.push([now, sent]);
    while (samples.length > 2 && now - (samples[1]?.[0] ?? now) > 5000) samples.shift();
    const [time, before] = samples[0] ?? [now, sent];
    return now - time < 500 ? 0 : ((sent - before) * 1000) / (now - time);
  };
}

export function pause(id: number): void {
  running.get(id)?.abort();
  change(id, { state: "paused", speed: 0, message: null });
}

export function resume(id: number): void {
  change(id, { state: "waiting", message: null });
  startWaiting();
}

/** Stops a transfer and deletes what arrived of it. */
export async function cancel(id: number): Promise<void> {
  const transfer = find(id);
  running.get(id)?.abort();
  store.set(store.get().filter((other) => other.id !== id));
  if (transfer?.upload) await cancelUpload(transfer.target.device, transfer.upload);
}

/** Settles a `taken` name: replace what is there, or use a free name next to it. */
export async function settle(id: number, choice: "replace" | "keep both"): Promise<void> {
  const transfer = find(id);
  if (!transfer) return;
  let { target } = transfer;
  const folder = parent(target);
  if (choice === "keep both" && folder) {
    const names = new Set((await fetchFolder(folder)).map((entry) => entry.name));
    target = child(folder, freeName(nameOf(target), names));
  }
  const overwrite = choice === "replace";
  if (transfer.upload) {
    // Every byte is on the server, which only needs to know the name.
    await finishUpload(target.device, transfer.upload, target.path, overwrite);
    finish(id, target, null);
    return;
  }
  change(id, { target, overwrite });
  resume(id);
}

export function clearFinished(): void {
  store.set(store.get().filter((transfer) => transfer.state !== "finished"));
}

/** Forgets every transfer, for when the owner signs out. The server keeps what arrived. */
export function clearAll(): void {
  for (const control of running.values()) control.abort();
  store.set([]);
}

export function isActive(transfer: Transfer): boolean {
  return transfer.state === "waiting" || transfer.state === "running";
}

export function needsAttention(transfer: Transfer): boolean {
  return ["paused", "failed", "taken"].includes(transfer.state);
}

/** Asks before the page closes while something would be cut off. */
export function guardClosing(): void {
  addEventListener("beforeunload", (event) => {
    if (store.get().some(isActive)) event.preventDefault();
  });
}
