import { describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { type FC, type ReactNode, useState } from "react";

type ConfirmDialogProps = {
  title: string;
  /** What the button does, such as `Delete`. */
  action: string;
  children: ReactNode;
  onConfirm: () => Promise<void>;
  onClose: () => void;
};

/** Asks before something that cannot be undone. Stays open and says why when it fails. */
export const ConfirmDialog: FC<ConfirmDialogProps> = (props) => {
  const { title, action, children, onConfirm, onClose } = props;
  const [isBusy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const confirm = async () => {
    setBusy(true);
    try {
      await onConfirm();
      onClose();
    } catch (caught) {
      setError(describe(caught));
      setBusy(false);
    }
  };

  return (
    <Dialog
      title={title}
      onClose={onClose}
      footer={
        <>
          <Button variant="bare" onClick={onClose}>
            Cancel
          </Button>
          <Button variant="danger" disabled={isBusy} onClick={confirm}>
            {action}
          </Button>
        </>
      }
    >
      {children}
      <FormError message={error} />
    </Dialog>
  );
};

export const FormError: FC<{ message: string | null }> = ({ message }) =>
  message && (
    <p role="alert" className="mt-3 rounded-xl bg-problem-soft px-3.5 py-2.5 text-problem-ink">
      {message}
    </p>
  );
