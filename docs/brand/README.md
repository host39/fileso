# Fileso Brand Kit

The brand for **Fileso**, a self-hosted file manager for the web, Linux and Android: the logo, app icons, social images and color tokens.

The mark is a folder in cobalt with a coral tab. The folder says what Fileso holds, and the tab is the one warm spot that makes it easy to find among other folder icons, down to 16 pixels.

## What's Inside

- `logo/svg` and `logo/png` (square logos at 1024 px, the others at 2x):
  - `fileso-icon`: cobalt folder on a white tile. The main logo.
  - `fileso-icon-dark`: white folder on a cobalt tile, for dark pages or where a white tile gets lost.
  - `fileso-icon-on-dark`: light blue folder on a near-black tile, for a quiet icon on a dark surface.
  - `fileso-lockup`: icon and name, for headers. `fileso-lockup-white` is for dark backgrounds.
  - `fileso-wordmark`: "Fileso" as outlines (no font needed). `fileso-wordmark-white` is for dark backgrounds.
  - `fileso-mark`: the folder alone. `fileso-mark-ink` and `fileso-mark-white` are the monochrome versions.
  - `fileso-favicon` and `fileso-favicon-dark`: a larger folder on the tile, for browser tabs.
  - `fileso-maskable`: a full cobalt square with the folder inside the safe zone.
- `icons`: `favicon.ico` (16, 32, 48), `favicon.svg`, `icon-16` to `icon-1024`, `apple-touch-icon-180.png`, `android-chrome-192.png`, `android-chrome-512.png` and `maskable-512.png`.
- `social`: `github-avatar-500.png`, `banner-1280x640` (repository social preview) and `banner-dark-1280x640`.
- `colors`: `fileso-tokens.css` (CSS variables, light then dark) and `tokens.json`.
- `scripts`: `node docs/brand/scripts/build.mjs --png` writes every other file here from one geometry. Do not edit the generated files by hand.

## Quick Use

Website `<head>`:

```html
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon-180.png">
```

Web manifest icons:

```json
"icons": [
  { "src": "/android-chrome-192.png", "sizes": "192x192", "type": "image/png" },
  { "src": "/android-chrome-512.png", "sizes": "512x512", "type": "image/png" },
  { "src": "/maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" }
]
```

## Icon Sizes

| Size | Files | Use |
| --- | --- | --- |
| 16, 32, 48 | `icon-16.png`, `icon-32.png`, `icon-48.png`, `favicon.ico` | Browser tabs. The folder is larger on the tile so it stays readable. |
| 64 to 1024 | `icon-64.png` to `icon-1024.png` | App lists, docs and stores |
| 180 | `apple-touch-icon-180.png` | iOS home screen, square because iOS rounds it |
| 192, 512 | `android-chrome-192.png`, `android-chrome-512.png` | Web manifest |
| 512 | `maskable-512.png` | Android adaptive icon |

## Colors

| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| `canvas` | `#F6F8FC` | `#0F1524` | Page background |
| `surface` | `#FFFFFF` | `#182033` | Cards, menus and dialogs |
| `line` | `#DCE3E8` | `#2C3650` | Borders and dividers |
| `fg` | `#1F2A44` | `#EEF2FA` | Body text and the wordmark |
| `muted` | `#56627A` | `#A9B8D6` | Secondary text |
| `accent` | `#2350A8` | `#8FB0F0` | Cobalt: the folder, primary buttons, selection |
| `accent-strong` | `#2350A8` | `#8FB0F0` | Accent fills behind a label |
| `on-accent` | `#FFFFFF` | `#0F1524` | Labels on an accent fill |
| `accent-text` | `#2350A8` | `#A9C2F5` | Links and accent text |
| `coral` | `#FF7A59` | `#FF8F73` | The folder's tab, small highlights, never text |
| `coral-text` | `#B5401F` | `#FFA58E` | Coral text |
| `ok` | `#2E7D4F` | `#7FD1A0` | Finished, online |
| `danger` | `#B3261E` | `#F2928A` | Failed, destructive actions |

## Typography

Figtree for text and JetBrains Mono for sizes, paths and codes, both under the SIL Open Font License. Bundle them with the app; never load them from a font service.

## Usage

- Write the name as "Fileso", with a capital F.
- Keep clear space of at least a quarter of the icon's width around the logo.
- Smallest sizes: icon 16 px, lockup 96 px wide.
- Do not stretch, rotate, outline, recolor or add effects to the logo.

## Trademark

The Fileso™ name and logo are trademarks of this project. The repository's license does not cover them or the image files in this folder, and nobody may use them for another project. See [TRADEMARKS.md](../../TRADEMARKS.md).
