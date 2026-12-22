import { describe } from "@web/api/client";
import { moveEntry } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { FormError } from "@web/components/Dialog/ConfirmDialog";
import { Dialog } from "@web/components/Dialog/Dialog";
import { child, nameOf, type Place, parent } from "@web/files/place";
import { refreshFiles } from "@web/phone/entries/found";
import { type FC, type FormEvent, useId, useState } from "react";

export const RenameDialog: FC<{ place: Place; onClose: () => void }> = ({ place, onClose }) => {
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
      refreshFiles();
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
          <Button onClick={onClose}>Cancel</Button>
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
