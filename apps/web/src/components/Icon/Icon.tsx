import type { FC } from "react";

/** Line drawings on a 24 by 24 grid. Several paths are separated by `|`. */
const PATHS = {
  archive: "M6 3h8l5 5v13H6z|M14 3v5h5|M10 11h2M10 14h2M10 17h2",
  back: "M15 6l-6 6 6 6",
  check: "M5 12l5 5 9-10",
  close: "M6 6l12 12M18 6 6 18",
  copy: "M10 8h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-8a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z|M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2",
  delete: "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
  desktop: "M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z|M8 20h8M12 16v4",
  document: "M6 3h8l5 5v13H6z|M14 3v5h5M9 13h7M9 17h7",
  download: "M12 4v11M7 10l5 5 5-5M5 20h14",
  file: "M6 3h8l5 5v13H6z|M14 3v5h5",
  folder: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
  down: "M6 9l6 6 6-6",
  forward: "M9 6l6 6-6 6",
  grid: "M5 4h5v6H4V5a1 1 0 0 1 1-1zM14 4h5a1 1 0 0 1 1 1v5h-6zM4 14h6v6H5a1 1 0 0 1-1-1zM14 14h6v5a1 1 0 0 1-1 1h-5z",
  help: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z|M9.5 9a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.7M12 17h.01",
  home: "M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z",
  image:
    "M5 4h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z|M3 16l5-5 4 4 3-3 6 6M16 8.5h.01",
  info: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z|M12 11v5M12 8h.01",
  laptop: "M6 5h12a1.5 1.5 0 0 1 1.5 1.5V16h-15V6.5A1.5 1.5 0 0 1 6 5z|M2.5 19.5h19",
  list: "M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01",
  lock: "M7 11h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2z|M8 11V8a4 4 0 0 1 8 0v3",
  menu: "M4 6h16M4 12h16M4 18h16",
  music: "M9 18V5l11-2v13|M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  newFolder:
    "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z|M12 11v5M9.5 13.5h5",
  paste: "M9 4h6v3H9z|M15 5h3v15H6V5h3M9 12h6M9 16h4",
  pause: "M9 5v14M15 5v14",
  play: "m7 4 13 8-13 8z",
  plus: "M12 5v14M5 12h14",
  retry: "M20 5v5h-5|M20 10a8 8 0 1 0 0 5",
  search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14z|m20 20-3.5-3.5",
  server:
    "M4.5 4h15A1.5 1.5 0 0 1 21 5.5v4A1.5 1.5 0 0 1 19.5 11h-15A1.5 1.5 0 0 1 3 9.5v-4A1.5 1.5 0 0 1 4.5 4z|M4.5 13h15a1.5 1.5 0 0 1 1.5 1.5v4a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5v-4A1.5 1.5 0 0 1 4.5 13z|M7 7.5h.01M7 16.5h.01",
  settings:
    "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z|M12 2v3M12 19v3M4.2 4.2l2.1 2.1M17.7 17.7l2.1 2.1M2 12h3M19 12h3M4.2 19.8l2.1-2.1M17.7 6.3l2.1-2.1",
  signOut: "M15 4h4v16h-4M10 8l-4 4 4 4M6 12h10",
  transfers: "M7 4v16M3 8l4-4 4 4M17 20V4M13 16l4 4 4-4",
  up: "M12 19V5M6 11l6-6 6 6",
  upload: "M12 20V9M7 13l5-5 5 5M5 4h14",
  video: "M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z|m10 9 5 3-5 3z",
  app: "M6 8h12v12H6z|M9 8V6a3 3 0 0 1 6 0v2",
  broom: "M19 4l-7 8M9 11l5 4-3 6-8-3z",
  card: "M7 3h8l4 4v14H5V5a2 2 0 0 1 2-2z|M9 7v3M12 7v3M15 8v2",
  edit: "M4 20h4L19 9l-4-4L4 16z|M13 7l4 4",
  more: "M12.6 5a.6.6 0 1 1-1.2 0 .6.6 0 0 1 1.2 0z|M12.6 12a.6.6 0 1 1-1.2 0 .6.6 0 0 1 1.2 0zM12.6 19a.6.6 0 1 1-1.2 0 .6.6 0 0 1 1.2 0z",
  move: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z|M8 13h7M12.5 10.5 15 13l-2.5 2.5",
  network: "M9 3h6v5H9zM3 16h6v5H3zM15 16h6v5h-6z|M12 8v4M6 16v-4h12v4",
  open: "M14 4h6v6M20 4l-9 9M18 14v6H4V6h6",
  phone: "M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z|M11 18h2",
  share:
    "M8 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM21 5a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM21 19a3 3 0 1 1-6 0 3 3 0 0 1 6 0z|M7.7 10.7l7.6-4.3M7.7 13.3l7.6 4.3",
  warning: "M12 4 2.5 20h19z|M12 10v4M12 17h.01",
} as const;

export type IconName = keyof typeof PATHS;

type IconProps = {
  name: IconName;
  size?: number;
  className?: string;
};

export const Icon: FC<IconProps> = ({ name, size = 18, className = "" }) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={1.8}
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
    className={`shrink-0 ${className}`}
  >
    {PATHS[name].split("|").map((path) => (
      <path key={path} d={path} />
    ))}
  </svg>
);
