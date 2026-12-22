// What the app on a phone can do and a browser cannot. `apps/apk/src/lib.rs` has the other end.

import { invoke } from "@tauri-apps/api/core";
import { listen, TauriEvent } from "@tauri-apps/api/event";
import type { Place } from "@web/files/place";

/** The page runs in the app on a phone, not in a browser. */
export const isApp = "__TAURI_INTERNALS__" in window;

/**
 * Starts serving the files of the phone and returns the address to fetch them from, or `null`
 * while Android does not let the app read them.
 */
export function connect(): Promise<string | null> {
  return invoke("connect");
}

/** Runs `back` when the app comes to the front again. Returns what stops that. */
export function onReturn(back: () => void): Promise<() => void> {
  return listen(TauriEvent.WINDOW_RESUMED, back);
}

/** Opens the page of the system settings that lets the app read files. */
export function openAccessSettings(): Promise<void> {
  return invoke("open_access_settings");
}

/** Lets the person allow servers in the network at home. Goes on whatever they decide. */
export function allowNetwork(): Promise<void> {
  return invoke("allow_network");
}

/** Goes to the background, where transfers go on. */
export function leave(): Promise<void> {
  return invoke("leave");
}

const file = ({ share, path }: Place) => ({ share, path });

/** Opens a file with another app. */
export function openWith(place: Place): Promise<void> {
  return invoke("open_file", { file: file(place) });
}

/** Hands files to another app. */
export function shareWith(places: readonly Place[]): Promise<void> {
  return invoke("share_files", { files: places.map(file) });
}
