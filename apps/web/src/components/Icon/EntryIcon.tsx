import type { EntryDto } from "@fileso/contracts";
import { Icon, type IconName } from "@web/components/Icon/Icon";
import { type Family, kindOf } from "@web/files/kinds";
import type { FC } from "react";

export const LOOKS: Record<Family, [IconName, string]> = {
  folder: ["folder", "text-ink-soft"],
  video: ["video", "text-video"],
  audio: ["music", "text-music"],
  image: ["image", "text-image"],
  document: ["document", "text-document"],
  archive: ["archive", "text-archive"],
  other: ["file", "text-ink-soft"],
};

type EntryIconProps = {
  entry: Pick<EntryDto, "kind" | "name">;
  size?: number;
};

export const EntryIcon: FC<EntryIconProps> = ({ entry, size = 20 }) => {
  const [name, color] = LOOKS[kindOf(entry).family];
  return <Icon name={name} size={size} className={color} />;
};
