// Builds the Fileso brand kit (docs/brand/README.md) from one geometry.
//
//   node docs/brand/scripts/build.mjs          writes the SVGs and color tokens
//   node docs/brand/scripts/build.mjs --png    also renders the PNGs and the ICO
//
// `--png` needs Playwright (`require("playwright")`) with its Chromium.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";

const KIT = path.join(import.meta.dirname, "..");

const COBALT = "#2350A8";
const CORAL = "#FF7A59";
const SKY = "#8FB0F0";
const INK = "#1F2A44";
const NIGHT = "#141B2D";
const WHITE = "#FFFFFF";
const LINE = "#DCE3E8";
const PAPER = "#F6F8FC";

/** "Fileso" and the tagline as outlines, so no font is needed. */
const { wordmark: WORDMARK, tagline: TAGLINE } = JSON.parse(
  readFileSync(path.join(import.meta.dirname, "outlines.json"), "utf8")
);

/** Every color of the kit: light value, dark value, what it is for. */
const TOKENS = {
  canvas: ["#F6F8FC", "#0F1524", "Page background"],
  surface: ["#FFFFFF", "#182033", "Cards, menus and dialogs"],
  line: ["#DCE3E8", "#2C3650", "Borders and dividers"],
  fg: ["#1F2A44", "#EEF2FA", "Body text and the wordmark"],
  muted: ["#56627A", "#A9B8D6", "Secondary text"],
  accent: ["#2350A8", "#8FB0F0", "Cobalt: the folder, primary buttons, selection"],
  "accent-strong": ["#2350A8", "#8FB0F0", "Accent fills behind a label"],
  "on-accent": ["#FFFFFF", "#0F1524", "Labels on an accent fill"],
  "accent-text": ["#2350A8", "#A9C2F5", "Links and accent text"],
  coral: ["#FF7A59", "#FF8F73", "The folder's tab, small highlights, never text"],
  "coral-text": ["#B5401F", "#FFA58E", "Coral text"],
  ok: ["#2E7D4F", "#7FD1A0", "Finished, online"],
  danger: ["#B3261E", "#F2928A", "Failed, destructive actions"],
};

const svg = (width, height, body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img"><title>Fileso</title>${body}</svg>\n`;

/** The mark: a folder with a coral tab, on a 104 unit canvas. */
const folder = (color, scale = 1) =>
  `<g transform="translate(52 52) scale(${scale}) translate(-52 -55)"><path d="M20 38a4 4 0 0 1 4-4h56a4 4 0 0 1 4 4v38a4 4 0 0 1-4 4H24a4 4 0 0 1-4-4z" fill="${color}"/><path d="M20 34a4 4 0 0 1 4-4h18l7 7H20z" fill="${CORAL}"/><path d="M20 37h64v6H20z" fill="${color}"/></g>`;

/** The mark in one color; the notch keeps the tab apart from the folder. */
const mono = (color) =>
  `<g transform="translate(0 -3)"><path d="M20 30h22l7 7H20z" fill="${color}"/><path d="M20 41a4 4 0 0 1 4-4h56a4 4 0 0 1 4 4v35a4 4 0 0 1-4 4H24a4 4 0 0 1-4-4z" fill="${color}"/></g>`;

/** A rounded app tile; a white one gets a hairline edge so it reads on white pages. */
const tile = (background, color, scale = 1) => {
  const edge = background === WHITE ? ` stroke="${LINE}" stroke-width="2"` : "";
  return `<rect x="1" y="1" width="102" height="102" rx="25" fill="${background}"${edge}/>${folder(color, scale)}`;
};

const square = (background, color, scale) =>
  `<rect width="104" height="104" fill="${background}"/>${folder(color, scale)}`;

const words = (color, transform) =>
  `<path d="${WORDMARK}" fill="${color}" transform="${transform}"/>`;

const lockup = (icon, text) =>
  svg(415, 120, `<g transform="translate(8 8)">${icon}</g>${words(text, "translate(136 12)")}`);

/** The repository social preview; the icon, the name and the tagline share one left edge. */
const banner = (background, icon, text, tagline) =>
  svg(
    1280,
    640,
    `<rect width="1280" height="640" fill="${background}"/><g transform="translate(144.5 200) scale(2.2)">${icon}</g>${words(text, "translate(424.5 228) scale(1.6)")}<path d="${TAGLINE}" fill="${tagline}" transform="translate(135.2 470)"/>`
  );

const icon = tile(WHITE, COBALT);
const iconDark = tile(COBALT, WHITE);

const LOGOS = {
  icon: svg(104, 104, icon),
  "icon-dark": svg(104, 104, iconDark),
  "icon-on-dark": svg(104, 104, tile(NIGHT, SKY)),
  lockup: lockup(icon, INK),
  "lockup-white": lockup(iconDark, WHITE),
  wordmark: svg(279, 88, words(INK, "translate(0 4)")),
  "wordmark-white": svg(279, 88, words(WHITE, "translate(0 4)")),
  mark: svg(104, 104, folder(COBALT)),
  "mark-ink": svg(104, 104, mono(INK)),
  "mark-white": svg(104, 104, mono(WHITE)),
  favicon: svg(104, 104, tile(WHITE, COBALT, 1.22)),
  "favicon-dark": svg(104, 104, tile(COBALT, WHITE, 1.22)),
  maskable: svg(104, 104, square(COBALT, WHITE, 0.72)),
};

const BANNERS = {
  "banner-1280x640": banner(PAPER, icon, INK, "#4D5A70"),
  "banner-dark-1280x640": banner(NIGHT, iconDark, WHITE, "#A9B8D6"),
};

const variables = (index, indent) =>
  Object.entries(TOKENS)
    .map(([name, token]) => `${indent}--fileso-${name}: ${token[index].toLowerCase()};`)
    .join("\n");

const CSS = `/* Fileso color tokens (docs/brand/README.md). Light first, then dark. */
:root {
${variables(0, "  ")}
}

@media (prefers-color-scheme: dark) {
  :root {
${variables(1, "    ")}
  }
}
`;

const JSON_TOKENS = Object.fromEntries(
  Object.entries(TOKENS).map(([name, [light, dark, usage]]) => [name, { light, dark, usage }])
);

function write(file, data) {
  const target = path.join(KIT, file);
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, data);
}

/** An ICO that holds PNGs. */
function ico(images) {
  const header = Buffer.alloc(6 + 16 * images.length);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(images.length, 4);
  let offset = header.length;
  images.forEach(([size, png], index) => {
    const entry = 6 + 16 * index;
    header.writeUInt8(size, entry);
    header.writeUInt8(size, entry + 1);
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(png.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += png.length;
  });
  return Buffer.concat([header, ...images.map(([, png]) => png)]);
}

async function render() {
  const { chromium } = createRequire(import.meta.url)("playwright");
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const png = async (source, width, height = width) => {
    await page.setViewportSize({ width, height });
    await page.setContent(
      `<style>html,body{margin:0;background:transparent}svg{display:block;width:${width}px;height:${height}px}</style>${source}`
    );
    return page.screenshot({ omitBackground: true });
  };

  for (const [name, source] of Object.entries(LOGOS)) {
    const [width, height] = source
      .match(/viewBox="0 0 (\d+) (\d+)"/)
      .slice(1)
      .map(Number);
    // Square logos are 1024 pixels; the wide ones are at twice their size.
    const size = width === height ? [1024, 1024] : [width * 2, height * 2];
    write(`logo/png/fileso-${name}.png`, await png(source, ...size));
  }

  const tab = [];
  for (const size of [16, 32, 48]) {
    const image = await png(LOGOS.favicon, size);
    tab.push([size, image]);
    write(`icons/icon-${size}.png`, image);
  }
  write("icons/favicon.ico", ico(tab));
  for (const size of [64, 128, 256, 512, 1024])
    write(`icons/icon-${size}.png`, await png(LOGOS.icon, size));
  for (const size of [192, 512])
    write(`icons/android-chrome-${size}.png`, await png(LOGOS.icon, size));
  // iOS rounds the corners itself and shows transparency as black.
  write("icons/apple-touch-icon-180.png", await png(svg(104, 104, square(WHITE, COBALT, 1)), 180));
  write("icons/maskable-512.png", await png(LOGOS.maskable, 512));

  write("social/github-avatar-500.png", await png(svg(104, 104, square(COBALT, WHITE, 1)), 500));
  for (const [name, source] of Object.entries(BANNERS))
    write(`social/${name}.png`, await png(source, 1280, 640));
  await browser.close();
}

for (const [name, source] of Object.entries(LOGOS)) write(`logo/svg/fileso-${name}.svg`, source);
for (const [name, source] of Object.entries(BANNERS)) write(`social/${name}.svg`, source);
write("icons/favicon.svg", LOGOS.favicon);
write("colors/fileso-tokens.css", CSS);
write("colors/tokens.json", `${JSON.stringify(JSON_TOKENS, null, 2)}\n`);
if (process.argv.includes("--png")) await render();
