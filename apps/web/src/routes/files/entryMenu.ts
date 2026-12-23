import type { EntryDto } from "@fileso/contracts";
import type { MenuItem } from "@web/components/Popup/Menu";
import { kindOf } from "@web/files/kinds";

type EntryActions = Record<
  "open" | "download" | "copy" | "rename" | "details" | "delete",
  () => void
>;

/** What can be done with one entry. */
export function entryMenu(entry: EntryDto, canWrite: boolean, run: EntryActions): MenuItem[] {
  const { family, opens } = kindOf(entry);
  const plays = family === "video" || family === "audio";
  const items: (MenuItem | false)[] = [
    (opens || entry.kind === "folder") && {
      label: plays ? "Play" : "Open",
      icon: plays ? "play" : "open",
      run: run.open,
    },
    entry.kind === "file" && { label: "Download", icon: "download", run: run.download },
    { label: "Copy", icon: "copy", run: run.copy },
    { label: "Rename", icon: "edit", isDisabled: !canWrite, run: run.rename },
    { label: "Details", icon: "info", run: run.details },
    { label: "Delete", icon: "delete", isDanger: true, isDisabled: !canWrite, run: run.delete },
  ];
  return items.filter((item) => item !== false);
}
