/** A file or folder: on a device, or on the server itself while `device` is `null`. */
export type Place = {
  device: string | null;
  share: string;
  /** Names joined with `/`, empty for the share itself. */
  path: string;
};

export function child(folder: Place, name: string): Place {
  return { ...folder, path: folder.path ? `${folder.path}/${name}` : name };
}

/** The folder a place is in, or `null` for a share. */
export function parent(place: Place): Place | null {
  if (!place.path) return null;
  return { ...place, path: place.path.split("/").slice(0, -1).join("/") };
}

export function nameOf(place: Place): string {
  return place.path.split("/").pop() || place.share;
}

export function isSame(a: Place, b: Place): boolean {
  return a.device === b.device && a.share === b.share && a.path === b.path;
}

/** A share as people read it: `photos-2026` is `Photos 2026`. */
export function shareTitle(share: string): string {
  return share.replaceAll("-", " ").replace(/\b[a-z]/g, (letter) => letter.toUpperCase());
}

/** What a place is called on the screen. */
export function titleOf(place: Place): string {
  return place.path.split("/").pop() || shareTitle(place.share);
}

/** `Media › Videos` */
export function label(place: Place): string {
  return [shareTitle(place.share), ...place.path.split("/").filter(Boolean)].join(" › ");
}

/** The address of a folder in this app. */
export function folderUrl(place: Place): string {
  const names = [place.share, ...place.path.split("/").filter(Boolean)];
  const start = place.device === null ? "" : `/devices/${place.device}`;
  return `${start}/files/${names.map(encodeURIComponent).join("/")}`;
}

/** `name`, or the first of `name (2)`, `name (3)` that `taken` does not hold. */
export function freeName(name: string, taken: ReadonlySet<string>): string {
  if (!taken.has(name)) return name;
  const dot = name.lastIndexOf(".");
  const [stem, ending] = dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, ""];
  let number = 2;
  while (taken.has(`${stem} (${number})${ending}`)) number += 1;
  return `${stem} (${number})${ending}`;
}
