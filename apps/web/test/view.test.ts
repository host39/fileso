import type { EntryDto } from "@fileso/contracts";
import { expect, test } from "@rstest/core";
import { arrange, PLAIN_VIEW, type View } from "@web/files/view";

const NOW = Date.parse("2026-12-21T12:00:00Z");

function entry(name: string, values: Partial<EntryDto> = {}): EntryDto {
  return {
    name,
    path: name,
    kind: "file",
    isLink: false,
    items: null,
    size: 10,
    modifiedAt: "2026-12-21T00:00:00Z",
    revision: "1",
    ...values,
  };
}

const entries = [
  entry("clip 10.mp4", { size: 5_000_000, modifiedAt: "2026-01-01T00:00:00Z" }),
  entry("Clip 9.mp4", { size: 7_000_000 }),
  entry("notes.txt"),
  entry("Trip", { kind: "folder", size: 0 }),
];

const names = (view: Partial<View>) =>
  arrange(entries, { ...PLAIN_VIEW, ...view }, NOW).map(({ name }) => name);

test("folders come first and numbers count", () => {
  expect(names({})).toEqual(["Trip", "Clip 9.mp4", "clip 10.mp4", "notes.txt"]);
});

test("folders stay first when the order is reversed", () => {
  expect(names({ sort: "size", descending: true })).toEqual([
    "Trip",
    "Clip 9.mp4",
    "clip 10.mp4",
    "notes.txt",
  ]);
});

test("filters add up", () => {
  expect(names({ family: "video" })).toEqual(["Clip 9.mp4", "clip 10.mp4"]);
  expect(names({ family: "video", days: 7 })).toEqual(["Clip 9.mp4"]);
  expect(names({ text: "CLIP", size: 6_000_000 })).toEqual(["Clip 9.mp4"]);
});
