import type { ShareDto } from "@fileso/contracts";
import { Icon } from "@web/components/Icon/Icon";
import { folderUrl, shareTitle } from "@web/files/place";
import { CardRow } from "@web/phone/components/Card";
import type { FC } from "react";

/** The shares of a server or a device, as rows of a card. */
export const Shares: FC<{ device: string; shares: readonly ShareDto[] }> = ({ device, shares }) =>
  shares.map(({ name, access }) => (
    <CardRow
      key={name}
      icon="folder"
      title={shareTitle(name)}
      hint={access === "read_only" ? "Read Only" : "Read Write"}
      to={folderUrl({ device, share: name, path: "" })}
    >
      {access === "read_only" && <Icon name="lock" size={17} className="text-ink-soft" />}
    </CardRow>
  ));
