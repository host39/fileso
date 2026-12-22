import type { EntryDto } from "@fileso/contracts";
import { describe } from "@web/api/client";
import { moveEntry } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { count } from "@web/files/format";
import { isSame, type Place, parent } from "@web/files/place";
import { refreshFiles } from "@web/phone/entries/found";
import { type Held, hold, useHeld } from "@web/phone/held";
import { ConflictDialog } from "@web/routes/files/ConflictDialog";
import { notify } from "@web/state/notices";
import { assign, type Choice, conflicts, putInto } from "@web/transfers/add";
import { type FC, useState } from "react";

type PasteBarProps = {
  /** Where to paste. `null` on screens that are not a folder. */
  folder: Place | null;
  present: readonly EntryDto[];
};

/** Reminds of what was copied or cut until it is pasted somewhere. */
export const PasteBar: FC<PasteBarProps> = ({ folder, present }) => {
  const held = useHeld();
  const [clashing, setClashing] = useState<string[]>([]);
  const [isBusy, setBusy] = useState(false);
  if (!held) return null;

  const paste = async (into: Place, choice: Choice) => {
    setClashing([]);
    setBusy(true);
    try {
      if (held.moves) await move(held, into, present, choice);
      else await putInto(into, held.items, present, choice);
      hold(null);
    } catch (error) {
      notify("warning", "Not Everything Was Pasted", describe(error));
    }
    setBusy(false);
    refreshFiles();
  };

  const start = (into: Place) => {
    const taken = conflicts(held.items, into, present).map((item) => item.name);
    if (taken.length > 0) setClashing(taken);
    else void paste(into, "keep both");
  };

  return (
    <section
      aria-label="Paste"
      className="flex flex-none items-center gap-2 border-t border-line bg-panel px-4 py-2.5"
    >
      <p className="min-w-0 flex-1">
        <b className="font-semibold">{count(held.items.length, "Item")}</b>
        <span className="hint block text-xs">
          {isBusy
            ? "Working"
            : folder
              ? `Ready to ${held.moves ? "move" : "copy"}`
              : "Open a folder"}
        </span>
      </p>
      <Button className="h-10" disabled={isBusy} onClick={() => hold(null)}>
        Cancel
      </Button>
      {folder && (
        <Button
          variant="main"
          icon="paste"
          className="h-10"
          disabled={isBusy}
          onClick={() => start(folder)}
        >
          {held.moves ? "Move Here" : "Copy Here"}
        </Button>
      )}
      {folder && clashing.length > 0 && (
        <ConflictDialog
          names={clashing}
          onClose={() => setClashing([])}
          onChoose={(choice) => paste(folder, choice)}
        />
      )}
    </section>
  );
};

async function move(
  { items }: Held,
  into: Place,
  present: readonly EntryDto[],
  choice: Choice
): Promise<void> {
  const away = items.filter(({ place }) => {
    const home = parent(place);
    return home && !isSame(home, into);
  });
  for (const { item, target, replaces } of assign(into, away, present, choice)) {
    await moveEntry(item.place, target, replaces);
  }
}
