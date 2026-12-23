import type { EntryDto } from "@fileso/contracts";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { count } from "@web/files/format";
import type { FC } from "react";

type DeleteDialogProps = {
  entries: readonly EntryDto[];
  onConfirm: () => Promise<void>;
  onClose: () => void;
};

export const DeleteDialog: FC<DeleteDialogProps> = ({ entries, onConfirm, onClose }) => {
  const [only] = entries.length === 1 ? entries : [];
  const hasFolders = entries.some((entry) => entry.kind === "folder");
  return (
    <ConfirmDialog
      title={`Delete ${count(entries.length, "Item")}`}
      action="Delete"
      onClose={onClose}
      onConfirm={onConfirm}
    >
      <p>
        {only ? <b className="font-semibold wrap-anywhere">{only.name}</b> : "These items"} will be
        deleted for good
        {hasFolders && ", with everything in the folders"}. There is no trash to get them back from.
      </p>
    </ConfirmDialog>
  );
};
