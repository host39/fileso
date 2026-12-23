import { describe, expect, test } from "@rstest/core";
import {
  child,
  folderUrl,
  freeName,
  label,
  nameOf,
  type Place,
  parent,
  titleOf,
} from "@web/files/place";

const share: Place = { device: null, share: "media", path: "" };

describe("place", () => {
  test("goes down and up again", () => {
    const videos = child(share, "Videos");
    const trip = child(videos, "Trip");
    expect(trip.path).toBe("Videos/Trip");
    expect(parent(trip)).toEqual(videos);
    expect(parent(videos)).toEqual(share);
    expect(parent(share)).toBeNull();
  });

  test("names a share after itself", () => {
    expect(nameOf(share)).toBe("media");
    expect(nameOf(child(share, "a"))).toBe("a");
    expect(titleOf({ ...share, share: "photos-2026" })).toBe("Photos 2026");
    expect(titleOf(child(share, "a-b"))).toBe("a-b");
    expect(label(child(child(share, "a"), "b"))).toBe("Media › a › b");
  });

  test("writes names that mean something else in an address", () => {
    expect(folderUrl(child(share, "100% a/b?#"))).toBe("/files/media/100%25%20a/b%3F%23");
    expect(folderUrl({ ...share, device: "d1" })).toBe("/devices/d1/files/media");
  });

  test("finds a free name next to a taken one", () => {
    expect(freeName("a.txt", new Set())).toBe("a.txt");
    expect(freeName("a.txt", new Set(["a.txt", "a (2).txt"]))).toBe("a (3).txt");
    expect(freeName(".env", new Set([".env"]))).toBe(".env (2)");
    expect(freeName("Trip", new Set(["Trip"]))).toBe("Trip (2)");
  });
});
