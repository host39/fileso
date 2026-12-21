import type { EntryDto } from "@fileso/contracts";

export type Family = "folder" | "video" | "audio" | "image" | "document" | "archive" | "other";

/** Endings with their family, their name and whether browsers can show them. */
const KINDS: Record<string, [Family, string, boolean?]> = {
  mp4: ["video", "MPEG-4 Video", true],
  m4v: ["video", "MPEG-4 Video", true],
  webm: ["video", "WebM Video", true],
  mov: ["video", "QuickTime Video", true],
  mkv: ["video", "Matroska Video"],
  avi: ["video", "AVI Video"],
  mp3: ["audio", "MP3 Audio", true],
  m4a: ["audio", "MPEG-4 Audio", true],
  flac: ["audio", "FLAC Audio", true],
  ogg: ["audio", "Ogg Audio", true],
  opus: ["audio", "Opus Audio", true],
  wav: ["audio", "WAV Audio", true],
  jpg: ["image", "JPEG Image", true],
  jpeg: ["image", "JPEG Image", true],
  png: ["image", "PNG Image", true],
  gif: ["image", "GIF Image", true],
  webp: ["image", "WebP Image", true],
  avif: ["image", "AVIF Image", true],
  svg: ["image", "SVG Image", true],
  heic: ["image", "HEIC Image"],
  tif: ["image", "TIFF Image"],
  tiff: ["image", "TIFF Image"],
  pdf: ["document", "PDF Document"],
  txt: ["document", "Text"],
  md: ["document", "Markdown"],
  csv: ["document", "CSV Table"],
  doc: ["document", "Word Document"],
  docx: ["document", "Word Document"],
  odt: ["document", "OpenDocument Text"],
  xls: ["document", "Excel Table"],
  xlsx: ["document", "Excel Table"],
  ods: ["document", "OpenDocument Table"],
  ppt: ["document", "PowerPoint Slides"],
  pptx: ["document", "PowerPoint Slides"],
  zip: ["archive", "ZIP Archive"],
  "7z": ["archive", "7-Zip Archive"],
  rar: ["archive", "RAR Archive"],
  tar: ["archive", "TAR Archive"],
  gz: ["archive", "Gzip Archive"],
  xz: ["archive", "XZ Archive"],
  zst: ["archive", "Zstandard Archive"],
};

export type Kind = {
  family: Family;
  name: string;
  /** Browsers can show or play it. */
  opens: boolean;
};

export function kindOf(entry: Pick<EntryDto, "kind" | "name">): Kind {
  if (entry.kind === "folder") return { family: "folder", name: "Folder", opens: false };
  if (entry.kind === "other") return { family: "other", name: "Cannot Be Opened", opens: false };
  const ending = entry.name.includes(".") ? (entry.name.split(".").pop() ?? "").toLowerCase() : "";
  const known = Object.hasOwn(KINDS, ending) ? KINDS[ending] : undefined;
  if (known) return { family: known[0], name: known[1], opens: known[2] ?? false };
  return { family: "other", name: ending ? `${ending.toUpperCase()} File` : "File", opens: false };
}
