import type { TransferDto } from "@fileso/contracts";
import { describe, expect, test } from "@rstest/core";
import { phoneModel } from "@web/phone/connections";
import { progressText, progressValue, verbOf } from "@web/phone/transfers";

const here = { device: null, share: "phone", path: "a.bin" };
const there = { device: "d1", share: "files", path: "a.bin" };
const transfer: TransferDto = {
  id: "t1",
  source: here,
  target: there,
  moves: false,
  size: 4_000_000,
  sent: 1_000_000,
  speed: 1_000_000,
  state: "running",
  message: null,
  finishedAt: null,
};

describe("phone", () => {
  test("finds the model in what a web view tells", () => {
    const start = "Mozilla/5.0 (Linux; Android 15; ";
    expect(phoneModel(`${start}Pixel 8 Build/AP3A.1; wv) AppleWebKit`)).toBe("Pixel 8");
    expect(phoneModel(`${start}Pixel 8; wv) AppleWebKit`)).toBe("Pixel 8");
    expect(phoneModel(`${start}Pixel 8) AppleWebKit`)).toBe("Pixel 8");
    expect(phoneModel("Mozilla/5.0 (X11; Linux x86_64)")).toBe("My Phone");
  });

  test("says which way a transfer goes", () => {
    expect(verbOf(transfer)).toBe("Sending");
    expect(verbOf({ ...transfer, source: there, target: here })).toBe("Downloading");
    expect(verbOf({ ...transfer, target: here })).toBe("Copying");
    expect(verbOf({ ...transfer, moves: true })).toBe("Moving");
  });

  test("tells how far a transfer is", () => {
    expect(progressText(transfer)).toMatch(/ of .+ · .+\/s · .+ left$/);
    expect(progressText({ ...transfer, state: "paused" })).toMatch(/ · paused$/);
    expect(progressText({ ...transfer, state: "waiting" })).toBe("Waiting");
    expect(progressValue(transfer)).toBe(0.25);
    expect(progressValue({ ...transfer, size: 0 })).toBeNull();
  });
});
