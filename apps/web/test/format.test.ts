import { expect, test } from "@rstest/core";
import { count, formatProgress, formatRemaining, formatSize } from "@web/files/format";

test("sizes change the unit where a person would", () => {
  const sizes = [0, 999, 1000, 4200, 99_950, 999_499, 999_500, 4_200_000_000];
  expect(sizes.map(formatSize)).toEqual([
    "0 B",
    "999 B",
    "1 KB",
    "4.2 KB",
    "100 KB",
    "999 KB",
    "1 MB",
    "4.2 GB",
  ]);
});

test("progress names a unit both sizes share only once", () => {
  expect(formatProgress(3.2e9, 8.4e9)).toBe("3.2 of 8.4 GB");
  expect(formatProgress(900e6, 8.4e9)).toBe("900 MB of 8.4 GB");
});

test("remaining time", () => {
  expect([0.2, 59, 120, 5400].map(formatRemaining)).toEqual([
    "1 s left",
    "59 s left",
    "2 min left",
    "1.5 h left",
  ]);
});

test("counts", () => {
  expect(count(1, "item")).toBe("1 item");
  expect(count(1200, "item")).toBe("1,200 items");
});
