import { createStore, useStore } from "@web/state/storage";
import { useEffect, useRef } from "react";

/** What the New button can do in the folder on the screen. */
type FolderCommands = Record<"newFolder" | "upload" | "paste", () => void>;

/** `null` while no folder is open that takes files. */
const store = createStore<FolderCommands | null>(null);

export function useFolderCommands(): FolderCommands | null {
  return useStore(store);
}

/** Lends the New button to a folder while it is open and takes files. */
export function useNewButton(canWrite: boolean, commands: FolderCommands): void {
  const latest = useRef(commands);
  useEffect(() => {
    latest.current = commands;
  });
  useEffect(() => {
    if (!canWrite) return;
    store.set({
      newFolder: () => latest.current.newFolder(),
      upload: () => latest.current.upload(),
      paste: () => latest.current.paste(),
    });
    return () => store.set(null);
  }, [canWrite]);
}
