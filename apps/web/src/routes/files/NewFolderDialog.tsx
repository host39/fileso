import { describe } from "@web/api/client";
import { refreshFolder } from "@web/api/queries";
import { createFolder } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { FormError } from "@web/components/Dialog/ConfirmDialog";
import { Dialog } from "@web/components/Dialog/Dialog";
import { child, label, type Place } from "@web/files/place";
import { type FC, type FormEvent, useId, useState } from "react";

type NewFolderDialogProps = {
  folder: Place;
  onClose: () => void;
  onCreated: (name: string) => void;
};

export const NewFolderDialog: FC<NewFolderDialogProps> = ({ folder, onClose, onCreated }) => {
  const form = useId();
  const [error, setError] = useState<string | null>(null);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const name = String(new FormData(event.currentTarget).get("name")).trim();
    if (name.includes("/")) {
      setError("A name cannot contain a slash.");
      return;
    }
    try {
      await createFolder(child(folder, name));
      await refreshFolder(folder);
      onCreated(name);
      onClose();
    } catch (caught) {
      setError(describe(caught));
    }
  };

  return (
    <Dialog
      title="New Folder"
      className="max-w-[420px]"
      onClose={onClose}
      footer={
        <>
          <Button variant="bare" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" form={form} variant="main">
            Create
          </Button>
        </>
      }
    >
      <form id={form} onSubmit={submit}>
        <p className="hint mb-4">In {label(folder)}</p>
        <label>
          <span className="field-label">Folder Name</span>
          <input required name="name" maxLength={255} autoComplete="off" className="field" />
        </label>
        <FormError message={error} />
      </form>
    </Dialog>
  );
};
