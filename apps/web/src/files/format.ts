const UNITS = ["B", "KB", "MB", "GB", "TB", "PB"];

/** `4.2 GB`. Counts in 1000s, like disks and the design do. */
export function formatSize(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 999.5 && unit < UNITS.length - 1) {
    value /= 1000;
    unit += 1;
  }
  const digits = unit === 0 || value >= 99.95 ? 0 : 1;
  return `${value.toFixed(digits).replace(/\.0$/, "")} ${UNITS[unit]}`;
}

/** `3.2 of 8.4 GB`, or `900 MB of 8.4 GB` */
export function formatProgress(done: number, total: number): string {
  const [whole, part] = [formatSize(total), formatSize(done)];
  const [amount, unit] = part.split(" ");
  return whole.endsWith(` ${unit}`) ? `${amount} of ${whole}` : `${part} of ${whole}`;
}

const DAY = new Intl.DateTimeFormat("en-US", { dateStyle: "medium" });
const NEAR_DAY = new Intl.DateTimeFormat("en-US", { month: "short", day: "numeric" });
const MOMENT = new Intl.DateTimeFormat("en-US", { dateStyle: "medium", timeStyle: "short" });

export function formatDay(time: string | null): string {
  return time ? DAY.format(new Date(time)) : "";
}

/** `Dec 12`, with the year unless it is the one of `now`. */
export function formatShortDay(time: string | null, now = new Date()): string {
  if (!time) return "";
  const day = new Date(time);
  return (day.getFullYear() === now.getFullYear() ? NEAR_DAY : DAY).format(day);
}

export function formatMoment(time: string | null): string {
  return time ? MOMENT.format(new Date(time)) : "Unknown";
}

/** `2 min left` */
export function formatRemaining(seconds: number): string {
  if (seconds < 60) return `${Math.max(1, Math.round(seconds))} s left`;
  if (seconds < 3600) return `${Math.round(seconds / 60)} min left`;
  return `${(seconds / 3600).toFixed(1).replace(/\.0$/, "")} h left`;
}

/** `1 item`, `3 items` */
export function count(number: number, noun: string): string {
  return `${number.toLocaleString("en-US")} ${noun}${number === 1 ? "" : "s"}`;
}
