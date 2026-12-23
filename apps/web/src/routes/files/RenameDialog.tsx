import { describe } from "@web/api/client";
import { moveEntry } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { FormError } from "@web/components/Dialog/ConfirmDialog";
import { Dialog } from "@web/components/Dialog/Dialog";
import { child, nameOf, type Place, parent } from "@web/files/place";
import { type FC, type FormEvent, useId, useState } from "react";

type RenameDialogProps = {
  place: Place;
  onClose: () => void;
  onRenamed: (name: string) => void;
};

export const RenameDialog: FC<RenameDialogProps> = ({ place, onClose, onRenamed }) => {
  const form = useId();
  const [error, setError] = useState<string | null>(null);
  const old = nameOf(place);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const name = String(new FormData(event.currentTarget).get("name")).trim();
    const folder = parent(place);
    if (!folder || name === old) return onClose();
    if (name.includes("/")) return setError("A name cannot contain a slash.");
    try {
      await moveEntry(place, child(folder, name), false);
      onRenamed(name);
      onClose();
    } catch (caught) {
      setError(describe(caught));
    }
  };

  return (
    <Dialog
      title="Rename"
      onClose={onClose}
      footer={
        <>
          <Button variant="bare" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" form={form} variant="main">
            Rename
          </Button>
        </>
      }
    >
      <form id={form} onSubmit={submit}>
        <label>
          <span className="field-label">Name</span>
          <input
            required
            name="name"
            maxLength={255}
            autoComplete="off"
            autoCapitalize="none"
            defaultValue={old}
            className="field"
          />
        </label>
        <FormError message={error} />
      </form>
    </Dialog>
  );
};
