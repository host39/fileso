import { Icon, type IconName } from "@web/components/Icon/Icon";
import type { FC } from "react";

type TileProps = { icon: IconName; color: string; className?: string };

/** An icon on a light square of its own color. */
export const Tile: FC<TileProps> = ({ icon, color, className = "size-10" }) => (
  <span className={`tile ${color} ${className}`}>
    <Icon name={icon} size={20} />
  </span>
);
