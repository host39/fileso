import type { ShareAccess } from "@fileso/contracts";
import { Icon } from "@web/components/Icon/Icon";
import type { FC } from "react";

export const AccessPill: FC<{ access: ShareAccess }> = ({ access }) =>
  access === "read_only" ? (
    <span className="pill bg-warn-soft text-warn">
      <Icon name="lock" size={11} />
      Read Only
    </span>
  ) : (
    <span className="pill bg-accent-soft text-accent-ink">Read Write</span>
  );
