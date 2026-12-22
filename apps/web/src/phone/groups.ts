import type { Group } from "@fileso/contracts";
import type { IconName } from "@web/components/Icon/Icon";

type Look = { title: string; icon: IconName; color: string };

/** `color` sets the icon and a light version of it behind it. */
export const GROUPS: Record<Group, Look> = {
  all: { title: "Search", icon: "search", color: "text-ink-soft" },
  images: { title: "Images", icon: "image", color: "text-image" },
  videos: { title: "Videos", icon: "video", color: "text-video" },
  music: { title: "Music", icon: "music", color: "text-music" },
  documents: { title: "Documents", icon: "document", color: "text-ink-soft" },
  downloads: { title: "Downloads", icon: "download", color: "text-image" },
  installers: { title: "App Installers", icon: "app", color: "text-app" },
  large_files: { title: "Large Files", icon: "file", color: "text-video" },
  old_downloads: { title: "Old Downloads", icon: "download", color: "text-image" },
  empty_folders: { title: "Empty Folders", icon: "folder", color: "text-folder" },
};

export const KINDS = [
  "images",
  "videos",
  "music",
  "documents",
  "downloads",
  "installers",
] satisfies Group[];

export const CLUTTER = [
  "large_files",
  "old_downloads",
  "installers",
  "empty_folders",
] satisfies Group[];

export function isGroup(text: string | undefined): text is Group {
  return text !== undefined && Object.hasOwn(GROUPS, text);
}
