import { formatProgress, formatRemaining, formatSize } from "@web/files/format";
import type { Transfer } from "@web/transfers/queue";

/** `3.2 of 8.4 GB · 41 MB/s · 2 min left` */
export function progressText(transfer: Transfer): string {
  const { state, source, size, sent, speed } = transfer;
  if (state === "waiting") return `${formatSize(size)} · waiting`;
  if (!source) return state === "running" ? "Copying on the server" : "";
  const parts = [formatProgress(sent, size)];
  if (state === "paused") parts.push("paused");
  if (state === "running" && speed > 0) {
    parts.push(`${formatSize(speed)}/s`, formatRemaining((size - sent) / speed));
  }
  return parts.join(" · ");
}

export function progressValue({ source, sent, size, state }: Transfer): number | null {
  if (!source && state === "running") return null;
  return size > 0 ? sent / size : 0;
}
