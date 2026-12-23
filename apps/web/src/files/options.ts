// The choices behind the filter chips: the value in a view and what a person reads. The first
// one of each is the usual.

const MB = 1_000_000;

export const FAMILIES = [
  ["any", "Any"],
  ["folder", "Folders"],
  ["video", "Videos"],
  ["audio", "Audio"],
  ["image", "Images"],
  ["document", "Documents"],
  ["archive", "Archives"],
] as const;

export const DAYS = [
  [0, "Any Time"],
  [1, "Last 24 Hours"],
  [7, "Last 7 Days"],
  [30, "Last 30 Days"],
  [365, "Last 12 Months"],
] as const;

export const SIZES = [
  [0, "Any"],
  [10 * MB, "Over 10 MB"],
  [100 * MB, "Over 100 MB"],
  [1000 * MB, "Over 1 GB"],
] as const;

type Options<T> = readonly [readonly [T, string], ...(readonly [T, string])[]];

export function optionNames(options: Options<unknown>): string[] {
  return options.map(([, name]) => name);
}

export function pickOption<T>(options: Options<T>, index: number): T {
  return (options[index] ?? options[0])[0];
}
