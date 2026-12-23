import { Icon, type IconName } from "@web/components/Icon/Icon";
import type { FC } from "react";

type TileProps = { icon: IconName; color?: string };

/** An icon on a quiet square. */
export const Tile: FC<TileProps> = ({ icon, color = "text-ink-soft" }) => (
  <span
    className={`flex size-11 flex-none items-center justify-center rounded-xl bg-quiet ${color}`}
  >
    <Icon name={icon} size={21} />
  </span>
);
