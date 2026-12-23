import type { ConnectionDto } from "@fileso/contracts";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { ConnectionSheet } from "@web/phone/components/ConnectionSheet";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { removeConnection } from "@web/phone/connections";
import paths from "@web/phone/paths";
import { type FC, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";

type ConnectionMenuProps = {
  connection: ConnectionDto;
  /** Before those for the connection. */
  actions?: Action[];
  onClose: () => void;
};

/** What can be done with a connection. */
export const ConnectionMenu: FC<ConnectionMenuProps> = ({ connection, actions = [], onClose }) => {
  const navigate = useNavigate();
  const [open, setOpen] = useState<"menu" | "change" | "remove">("menu");
  // The menu closes before its action runs.
  const goesOn = useRef(false);
  const { id, name } = connection;

  if (open === "change") return <ConnectionSheet connection={connection} onClose={onClose} />;
  if (open === "remove") {
    return (
      <ConfirmDialog
        title="Remove Connection"
        action="Remove"
        onClose={onClose}
        onConfirm={async () => {
          await removeConnection(id);
          navigate(paths.network, { replace: true });
        }}
      >
        <p>
          <b className="font-semibold">{name}</b> disappears from this phone, with its password. The
          files on it stay as they are.
        </p>
      </ConfirmDialog>
    );
  }
  const go = (next: "change" | "remove") => () => {
    goesOn.current = true;
    setOpen(next);
  };
  return (
    <Sheet
      label="More Options"
      actions={[
        ...actions,
        { icon: "edit", title: "Change Connection", run: go("change") },
        { icon: "delete", title: "Remove Connection", run: go("remove") },
      ]}
      onClose={() => !goesOn.current && onClose()}
    />
  );
};
