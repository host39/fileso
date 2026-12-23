import { isElsewhere, shortcutOf } from "@web/components/Shell/Shortcuts";
import { changeSettings, getSettings } from "@web/state/settings";
import { useEffect, useRef } from "react";

export type FolderActions = {
  up: () => void;
  open: () => void;
  copy: () => void;
  paste: () => void;
  rename: () => void;
  delete: () => void;
  newFolder: () => void;
  upload: () => void;
  download: () => void;
  selectAll: () => void;
  clear: () => void;
  step: (by: number) => void;
};

/** `Shortcuts` lists these for people. */
const KEYS: Record<string, (actions: FolderActions) => void> = {
  "alt+arrowup": (actions) => actions.up(),
  enter: (actions) => actions.open(),
  "ctrl+c": (actions) => actions.copy(),
  "ctrl+v": (actions) => actions.paste(),
  f2: (actions) => actions.rename(),
  delete: (actions) => actions.delete(),
  "alt+n": (actions) => actions.newFolder(),
  "ctrl+u": (actions) => actions.upload(),
  "ctrl+d": (actions) => actions.download(),
  "ctrl+a": (actions) => actions.selectAll(),
  escape: (actions) => actions.clear(),
  arrowdown: (actions) => actions.step(1),
  arrowup: (actions) => actions.step(-1),
  i: () => changeSettings({ showDetails: !getSettings().showDetails }),
  "ctrl+1": () => changeSettings({ view: "list" }),
  "ctrl+2": () => changeSettings({ view: "grid" }),
};

/** Enter belongs to the link or button that has the focus, and Ctrl+C to selected text. */
function isTaken(shortcut: string, target: HTMLElement): boolean {
  if (shortcut === "enter") return target.matches("a, button");
  return shortcut === "ctrl+c" && Boolean(getSelection()?.toString());
}

export function useFolderKeys(actions: FolderActions): void {
  const latest = useRef(actions);
  useEffect(() => {
    latest.current = actions;
  });

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (isElsewhere(event)) return;
      const shortcut = shortcutOf(event);
      if (isTaken(shortcut, event.target as HTMLElement)) return;
      const act = Object.hasOwn(KEYS, shortcut) ? KEYS[shortcut] : undefined;
      if (!act) return;
      event.preventDefault();
      act(latest.current);
    };
    addEventListener("keydown", press);
    return () => removeEventListener("keydown", press);
  }, []);
}
