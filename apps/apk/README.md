# Fileso for Android

A file explorer for Android 11 and later. It shows the storage of the phone and memory cards, copies, moves, renames, shares and deletes, shows pictures, plays video and sound, searches, and finds what takes space. It needs no account, no server and no network. Why it is built this way is in [ADR-013](../../docs/adr/013-android-app.md).

## Install

Get `fileso-android-arm64.apk` from a [release](https://github.com/host39/fileso/releases), or from the artifacts of the latest run of the [Android workflow](https://github.com/host39/fileso/actions/workflows/android.yml), and open it on the phone. Each build is signed with a new debug key, so uninstall the old version first. Your files stay.

The app asks for "All files access" once. Without it Android shows an app only its own files.

## Layout

| Path | Role |
| --- | --- |
| `src/commands.rs` | What the page can ask for: the address of the files, the settings page, open with, share |
| `src/device.rs` and `DevicePlugin.kt` | What only Android can tell or do |
| `gen/android/` | The Gradle project. Written by `tauri android init`, then changed, so it is not generated again |
| `test/device.js` | Uses the app on a phone or emulator |
| `../../packages/phone` | Serves the files to the page |
| `../../apps/web/src/phone` | The screens |

## Work on It

Building needs the Android SDK, an NDK (`NDK_HOME`), Java 21 and `rustup target add aarch64-linux-android x86_64-linux-android`.

| Command | What it does |
| --- | --- |
| `pnpm --filter @fileso/apk dev` | Runs the app on a connected phone or emulator, with the web dev server |
| `pnpm --filter @fileso/apk run build` | Builds the APK for phones into `gen/android/app/build/outputs/apk` |
| `pnpm --filter @fileso/apk test:device <debug.apk>` | Installs a debug build and uses it. Clears the app's own data and `Documents/Fileso Test` on the phone, and needs a memory card |

The Android workflow does the last two for every change that reaches the app.
