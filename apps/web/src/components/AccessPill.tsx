import type { ShareAccess } from "@fileso/contracts";
import { Icon } from "@web/components/Icon/Icon";
import type { FC } from "react";

export const AccessPill: FC<{ access: ShareAccess }> = ({ access }) =>
  access === "read_only" ? (
    <span className="pill pill-locked">
      <Icon name="lock" size={12} />
      Read Only
    </span>
  ) : (
    <span className="pill pill-on">Read Write</span>
  );
