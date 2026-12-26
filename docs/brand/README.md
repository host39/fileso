# Fileso Brand Kit

The brand for **Fileso**, a self-hosted file manager for the web, Linux and Android: the logo, app icons, social images and color tokens.

The mark is an open folder with a page inside: an indigo back with its tab on the right, and a blue front with a soft stripe. The folder says what Fileso holds, and the tab on the right sets it apart from other folder icons. The logo is the folder alone, with no tile behind it. A white square is added only where a phone needs a background.

## What's Inside

- `logo/svg` and `logo/png` (square logos at 1024 px, the others at 2x):
  - `fileso-icon`: the folder on a transparent background. The main logo, for light and dark pages.
  - `fileso-icon-dark`: the same folder, kept for code that asks for a dark version.
  - `fileso-icon-on-dark`: the folder on a near-black tile.
  - `fileso-lockup`: folder and name, for headers. `fileso-lockup-white` is for dark backgrounds.
  - `fileso-wordmark`: "Fileso" as outlines (no font needed). `fileso-wordmark-white` is for dark backgrounds.
  - `fileso-mark`: the folder alone. `fileso-mark-ink` and `fileso-mark-white` are the one-color versions.
  - `fileso-favicon` and `fileso-favicon-dark`: the folder drawn larger, for browser tabs.
  - `fileso-maskable`: a full white square with the folder inside the safe zone.
- `icons`: `favicon.ico` (16, 32, 48), `favicon.svg`, `icon-16` to `icon-1024`, `apple-touch-icon-180.png`, `android-chrome-192.png`, `android-chrome-512.png` and `maskable-512.png`.
- `social`: `github-avatar-500.png`, `banner-1280x640` (repository social preview) and `banner-dark-1280x640`.
- `colors`: `fileso-tokens.css` (CSS variables, light then dark) and `tokens.json`.
- `android`: the adaptive launcher foreground and its background color.
- `scripts`: `node docs/brand/scripts/build.mjs --png` writes the logos, icons, social images and color tokens from one geometry. Do not edit those files by hand.

## Copies In The Apps

| Kit file | Copy in the repository |
| --- | --- |
| `logo/svg/fileso-icon.svg` | `apps/web/src/assets/images/fileso-icon.svg` |
| `logo/svg/fileso-icon-dark.svg` | `apps/web/src/assets/images/fileso-icon-dark.svg` |
| `icons/favicon.svg` | `apps/web/src/assets/images/favicon.svg` |
| `icons/apple-touch-icon-180.png` | `apps/web/src/assets/images/apple-touch-icon-180.png` |
| `icons/android-chrome-192.png`, `android-chrome-512.png`, `maskable-512.png` | `apps/web/public/icons/` |
| `icons/icon-128.png` | `apps/apk/icons/icon.png` |
| `android/ic_launcher_foreground.xml` | `apps/apk/gen/android/app/src/main/res/drawable/` |
| `android/colors.xml` | `apps/apk/gen/android/app/src/main/res/values/colors.xml` |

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
| 16, 32, 48 | `icon-16.png`, `icon-32.png`, `icon-48.png`, `favicon.ico` | Browser tabs. The folder is drawn larger so it stays readable. |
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
| `accent` | `#2F62B3` | `#8FB4EC` | Primary buttons, selection |
| `accent-strong` | `#2F62B3` | `#8FB4EC` | Accent fills behind a label |
| `on-accent` | `#FFFFFF` | `#0F1524` | Labels on an accent fill |
| `accent-text` | `#2F62B3` | `#A9C6F5` | Links and accent text |
| `indigo` | `#3D3A99` | `#3D3A99` | The folder's back and tab, never text on dark |
| `blue` | `#4F86D9` | `#4F86D9` | The folder's front, never small text |
| `soft-blue` | `#8FB4EC` | `#8FB4EC` | The stripe on the folder, never text on light |
| `sheet` | `#EDF3FD` | `#EDF3FD` | The page inside the folder |
| `ok` | `#2E7D4F` | `#7FD1A0` | Finished, online |
| `danger` | `#B3261E` | `#F2928A` | Failed, destructive actions |

## Typography

Figtree for text and JetBrains Mono for sizes, paths and codes, both under the SIL Open Font License. Bundle them with the app; never load them from a font service.

## Usage

- Write the name as "Fileso", with a capital F.
- Keep clear space of at least a quarter of the icon's width around the logo.
- Smallest sizes: icon 16 px, lockup 96 px wide.
- Do not stretch, rotate, outline, recolor or add effects to the logo.

## Branding Permissions

See [BRANDING.md](../../BRANDING.md) for logo and icon reuse, including in forks.
