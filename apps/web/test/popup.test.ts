import { expect, test } from "@rstest/core";
import { place } from "@web/components/Popup/position";

const screen = { width: 400, height: 800 };
const menu = { width: 200, height: 300 };

const near = (left: number, top: number) =>
  place({ left, right: left + 40, top, bottom: top + 40 }, menu, screen);

test("opens below, in line with the start of its button", () => {
  expect(near(20, 100)).toEqual({ left: 20, top: 146 });
});

test("turns around at the end of the window", () => {
  expect(near(350, 700)).toEqual({ left: 190, top: 394 });
});

test("stays inside a window that is too small", () => {
  const tall = { width: 390, height: 790 };
  const anchor = { left: 100, right: 140, top: 400, bottom: 440 };
  expect(place(anchor, tall, screen)).toEqual({ left: 8, top: 8 });
});
