import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { count } from "@web/files/format";
import type { Choice } from "@web/transfers/add";
import type { FC } from "react";

type ConflictDialogProps = {
  names: string[];
  onChoose: (choice: Choice) => void;
  onClose: () => void;
};

const SHOWN = 6;

/** Asks what to do with files whose name the folder already holds. */
export const ConflictDialog: FC<ConflictDialogProps> = ({ names, onChoose, onClose }) => (
  <Dialog
    title={`${count(names.length, "Name")} Already in Use`}
    onClose={onClose}
    footer={
      <>
        <Button onClick={() => onChoose("skip")}>Skip</Button>
        <Button variant="danger" onClick={() => onChoose("replace")}>
          Replace
        </Button>
        <Button variant="main" onClick={() => onChoose("keep both")}>
          Keep Both
        </Button>
      </>
    }
  >
    <p>This folder already holds:</p>
    <ul className="my-2 list-disc pl-5 font-medium wrap-anywhere">
      {names.slice(0, SHOWN).map((name) => (
        <li key={name}>{name}</li>
      ))}
    </ul>
    {names.length > SHOWN && <p>and {names.length - SHOWN} more.</p>}
    <p className="hint">Keep Both adds a number to the new name.</p>
  </Dialog>
);
