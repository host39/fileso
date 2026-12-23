import { Dialog } from "@web/components/Dialog/Dialog";
import path from "@web/routes/path";
import { showSearch } from "@web/search/open";
import { createStore, useStore } from "@web/state/storage";
import { type FC, useEffect } from "react";
import { useNavigate } from "react-router-dom";

const isShown = createStore(false);

export const showShortcuts = () => isShown.set(true);

const GROUPS: [title: string, keys: [action: string, ...keys: string[]][]][] = [
  [
    "Moving Around",
    [
      ["Search", "Ctrl", "K"],
      ["Back", "Alt", "Left"],
      ["Forward", "Alt", "Right"],
      ["Up One Folder", "Alt", "Up"],
      ["Open", "Enter"],
      ["Transfers", "Ctrl", "J"],
      ["This Help", "Shift", "?"],
    ],
  ],
  [
    "Files",
    [
      ["Copy", "Ctrl", "C"],
      ["Paste", "Ctrl", "V"],
      ["Rename", "F2"],
      ["Delete", "Delete"],
      ["New Folder", "Alt", "N"],
      ["Upload", "Ctrl", "U"],
      ["Download", "Ctrl", "D"],
    ],
  ],
  [
    "Selection And View",
    [
      ["Select Next", "Down"],
      ["Select Previous", "Up"],
      ["Select All", "Ctrl", "A"],
      ["Clear Selection", "Esc"],
      ["Show Details", "I"],
      ["List View", "Ctrl", "1"],
      ["Grid View", "Ctrl", "2"],
    ],
  ],
];

/** `ctrl+shift+a`. The command key of a Mac counts as Ctrl. */
export function shortcutOf(event: KeyboardEvent): string {
  const keys = [
    (event.ctrlKey || event.metaKey) && "ctrl",
    event.altKey && "alt",
    event.key.toLowerCase(),
  ];
  return keys.filter(Boolean).join("+");
}

/** Whether a key press belongs to a text field or an open dialog instead of the page. */
export function isElsewhere(event: KeyboardEvent): boolean {
  const target = event.target as HTMLElement;
  return (
    target.matches("input:not([type=checkbox]), textarea, select") ||
    document.querySelector("dialog[open], [role=menu]:popover-open") !== null
  );
}

export const Shortcuts: FC = () => {
  const navigate = useNavigate();

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (isElsewhere(event)) return;
      const shortcut = shortcutOf(event);
      if (shortcut === "?") showShortcuts();
      else if (shortcut === "ctrl+k") showSearch();
      else if (shortcut === "ctrl+j") navigate(path.transfers);
      else return;
      event.preventDefault();
    };
    addEventListener("keydown", press);
    return () => removeEventListener("keydown", press);
  }, [navigate]);

  if (!useStore(isShown)) return null;
  return (
    <Dialog title="Keyboard Shortcuts" className="max-w-[900px]" onClose={() => isShown.set(false)}>
      <div className="grid gap-x-8 gap-y-4 sm:grid-cols-3">
        {GROUPS.map(([title, shortcuts]) => (
          <section key={title}>
            <h3 className="hint pb-1.5 font-semibold">{title}</h3>
            <dl>
              {shortcuts.map(([action, ...keys]) => (
                <div key={action} className="flex h-10 items-center justify-between gap-2">
                  <dt>{action}</dt>
                  <dd className="flex gap-1">
                    {keys.map((key) => (
                      <kbd key={key} className="key">
                        {key}
                      </kbd>
                    ))}
                  </dd>
                </div>
              ))}
            </dl>
          </section>
        ))}
      </div>
    </Dialog>
  );
};
