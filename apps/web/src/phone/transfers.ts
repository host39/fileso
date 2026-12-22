// Transfers run in the app itself (`packages/phone`), so they go on while this page is away.

import {
  listResponseSchema,
  type StartTransferRequest,
  type TransferDto,
  transferSchema,
} from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchJson, send } from "@web/api/client";
import { queryClient } from "@web/api/queries";
import { fetchFolder } from "@web/api/routes/files";
import { formatProgress, formatRemaining, formatSize } from "@web/files/format";
import type { Place } from "@web/files/place";
import { type Found, refreshFiles } from "@web/phone/entries/found";
import { assign, type Item } from "@web/transfers/add";
import { useEffect, useRef } from "react";

const transfers = listResponseSchema(transferSchema);
const KEY = ["transfers"];

export function isActive({ state }: TransferDto): boolean {
  return state === "waiting" || state === "running";
}

export function needsAttention({ state }: TransferDto): boolean {
  return state === "failed" || state === "taken";
}

export function useTransfers(): TransferDto[] {
  const { data = [] } = useQuery({
    queryKey: KEY,
    queryFn: async ({ signal }) => (await fetchJson("/transfers", transfers, { signal })).items,
    refetchInterval: ({ state }) => (state.data?.some(isActive) ? 700 : 5000),
  });
  return data;
}

/** Shows what arrived in the folder on the screen. */
export function useArrivals(all: readonly TransferDto[]): void {
  const finished = all.filter(({ state }) => state === "finished").length;
  const known = useRef(finished);
  useEffect(() => {
    if (finished > known.current) refreshFiles();
    known.current = finished;
  }, [finished]);
}

async function act(path: string, method: string, body?: unknown): Promise<void> {
  await send(`/transfers${path}`, { method, body });
  await queryClient.invalidateQueries({ queryKey: KEY });
}

export async function start(requests: readonly StartTransferRequest[]): Promise<void> {
  try {
    for (const body of requests) await send("/transfers", { method: "POST", body });
  } finally {
    await queryClient.invalidateQueries({ queryKey: KEY });
  }
}

/** Copies into a folder of this phone. Names that are taken get a number. */
export async function download(found: readonly Found[], folder: Place): Promise<void> {
  const items = found.map(
    ({ entry, place }): Extract<Item, { type: "entry" }> => ({
      type: "entry",
      name: entry.name,
      entry,
      place,
    })
  );
  const chosen = assign(folder, items, await fetchFolder(folder), "keep both");
  await start(
    chosen.map(({ item, target }) => ({
      source: item.place,
      target,
      moves: false,
      overwrite: false,
    }))
  );
}

export const pause = (id: string) => act(`/${id}/pause`, "POST");
export const resume = (id: string) => act(`/${id}/resume`, "POST");
export const cancel = (id: string) => act(`/${id}`, "DELETE");
export const settle = (id: string, overwrite: boolean) =>
  act(`/${id}/settle`, "POST", { overwrite });
export const clearFinished = () => act("", "DELETE");

/** `Sending`, `Downloading`, `Copying` or `Moving`. */
export function verbOf({ source, target, moves }: TransferDto): string {
  if (moves) return "Moving";
  if (source.device === null && target.device !== null) return "Sending";
  if (source.device !== null && target.device === null) return "Downloading";
  return "Copying";
}

/** `2.6 of 4.2 GB · 18 MB/s · 1 min left` */
export function progressText({ state, size, sent, speed }: TransferDto): string {
  if (state === "waiting") return "Waiting";
  if (size === 0) return state === "running" ? "Working" : "";
  const parts = [formatProgress(sent, size)];
  if (state === "paused") parts.push("paused");
  if (state === "running" && speed > 0) {
    parts.push(`${formatSize(speed)}/s`, formatRemaining((size - sent) / speed));
  }
  return parts.join(" · ");
}

/** `null` while nobody knows. */
export function progressValue({ state, size, sent }: TransferDto): number | null {
  if (size === 0) return state === "running" ? null : 0;
  return Math.min(1, sent / size);
}
