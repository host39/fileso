import type { EntryDto } from "@fileso/contracts";
import { refreshFolder } from "@web/api/queries";
import { deleteEntry } from "@web/api/routes/files";
import { child, type Place } from "@web/files/place";
import { ConflictDialog } from "@web/routes/files/ConflictDialog";
import { DeleteDialog } from "@web/routes/files/DeleteDialog";
import { NewFolderDialog } from "@web/routes/files/NewFolderDialog";
import { RenameDialog } from "@web/routes/files/RenameDialog";
import { Viewer } from "@web/routes/files/Viewer";
import type { Choice, Item } from "@web/transfers/add";
import type { FC } from "react";

export type Open =
  | { dialog: "new folder" }
  | { dialog: "rename"; entry: EntryDto }
  | { dialog: "delete"; entries: EntryDto[] }
  | { dialog: "conflict"; items: Item[]; clashing: Item[] }
  | { dialog: "view"; entry: EntryDto };

type FolderDialogsProps = {
  open: Open;
  /** The folder. */
  place: Place;
  onClose: () => void;
  onPick: (names: string[]) => void;
  onAdd: (items: Item[], choice: Choice) => Promise<void>;
  onDownload: (entry: EntryDto) => void;
};

/** What a folder can have open above it. */
export const FolderDialogs: FC<FolderDialogsProps> = (props) => {
  const { open, place, onClose, onPick, onAdd, onDownload } = props;
  switch (open.dialog) {
    case "new folder":
      return (
        <NewFolderDialog folder={place} onClose={onClose} onCreated={(name) => onPick([name])} />
      );
    case "rename":
      return (
        <RenameDialog
          place={child(place, open.entry.name)}
          onClose={onClose}
          onRenamed={(name) => {
            void refreshFolder(place);
            onPick([name]);
          }}
        />
      );
    case "delete":
      return (
        <DeleteDialog
          entries={open.entries}
          onClose={onClose}
          onConfirm={async () => {
            try {
              for (const { name } of open.entries) await deleteEntry(child(place, name));
              onPick([]);
            } finally {
              void refreshFolder(place);
            }
          }}
        />
      );
    case "conflict":
      return (
        <ConflictDialog
          names={open.clashing.map((item) => item.name)}
          onClose={onClose}
          onChoose={(choice) => {
            onClose();
            void onAdd(open.items, choice);
          }}
        />
      );
    case "view":
      return (
        <Viewer
          entry={open.entry}
          place={child(place, open.entry.name)}
          onClose={onClose}
          onDownload={() => onDownload(open.entry)}
        />
      );
  }
};
