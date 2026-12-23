import type { EntryDto, StartTransferRequest } from "@fileso/contracts";
import { describe } from "@web/api/client";
import { moveEntry } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { count } from "@web/files/format";
import { isSame, type Place, parent } from "@web/files/place";
import { refreshFiles } from "@web/phone/entries/found";
import { type Held, hold, useHeld } from "@web/phone/held";
import { start } from "@web/phone/transfers";
import { ConflictDialog } from "@web/routes/files/ConflictDialog";
import { notify } from "@web/state/notices";
import { assign, type Choice, conflicts } from "@web/transfers/add";
import { type FC, useState } from "react";

type PasteBarProps = {
  /** Where to paste. `null` on screens that are not a folder. */
  folder: Place | null;
  isReadOnly?: boolean;
  present: readonly EntryDto[];
};

/** Reminds of what was copied or cut until it is pasted somewhere. */
export const PasteBar: FC<PasteBarProps> = ({ folder, isReadOnly, present }) => {
  const held = useHeld();
  const [clashing, setClashing] = useState<string[]>([]);
  const [isBusy, setBusy] = useState(false);
  if (!held) return null;

  const paste = async (into: Place, choice: Choice) => {
    setClashing([]);
    setBusy(true);
    try {
      await put(held, into, present, choice);
      hold(null);
    } catch (error) {
      notify("warning", "Not Everything Was Pasted", describe(error));
    }
    setBusy(false);
    refreshFiles();
  };

  const begin = (into: Place) => {
    const taken = conflicts(held.items, into, present).map((item) => item.name);
    if (taken.length > 0) setClashing(taken);
    else void paste(into, "keep both");
  };

  return (
    <section
      aria-label="Paste"
      className="mx-3 mb-3 flex flex-none items-center gap-2 rounded-2xl bg-panel px-4 py-2.5 shadow-[0_1px_4px_rgb(0_0_0/0.2)]"
    >
      <p className="min-w-0 flex-1">
        <b className="font-semibold">{count(held.items.length, "Item")}</b>
        <span className="hint block text-xs">
          {isBusy
            ? "Working"
            : isReadOnly
              ? "This share is read only"
              : folder
                ? `Ready to ${held.moves ? "move" : "copy"}`
                : "Open a folder"}
        </span>
      </p>
      <Button className="h-10" disabled={isBusy} onClick={() => hold(null)}>
        Cancel
      </Button>
      {folder && !isReadOnly && (
        <Button
          variant="main"
          icon="paste"
          className="h-10"
          disabled={isBusy}
          onClick={() => begin(folder)}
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

/** Within a share the device only changes names. Everything else is a transfer. */
async function put(
  { items, moves }: Held,
  into: Place,
  present: readonly EntryDto[],
  choice: Choice
): Promise<void> {
  const away = items.filter(({ place }) => {
    const home = parent(place);
    return !moves || (home && !isSame(home, into));
  });
  const transfers: StartTransferRequest[] = [];
  for (const { item, target, replaces } of assign(into, away, present, choice)) {
    const source = item.place;
    if (moves && source.device === target.device && source.share === target.share) {
      await moveEntry(source, target, replaces);
    } else {
      transfers.push({ source, target, moves, overwrite: replaces });
    }
  }
  await start(transfers);
}
