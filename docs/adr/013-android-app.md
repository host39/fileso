# ADR-013: Android App

## Status

Accepted

## Context

The phone needs a file explorer that works without a network, an account or a server ([#7](https://github.com/host39/fileso/issues/7)). Later the same app connects to other storage ([#8](https://github.com/host39/fileso/issues/8)).

## Decision

### The Web App in a Tauri Shell

`apps/apk` shows the web app in Android's web view. The screens for the phone are in `apps/web/src/phone` and share the file client, the copy queue, the dialogs and the styles with the browser version.

### The Phone Serves Its Own Files

`packages/phone` runs the routes of the server (`packages/routes`) inside the app, on a random port of the loopback interface. Copying, moving, revisions and complete-or-absent writes are the code that the server uses, and video can seek because the web view plays from a normal HTTP address. Tauri's own commands would have needed a second file interface and a way to stream media.

Every app on the phone can open that port. Each address therefore starts with a random 256-bit secret, new at every start, which only the page of the app gets. Requests from other origins are refused by CORS.

### All Files Access

Android's media permissions show only pictures, video and sound that apps registered. An explorer needs `MANAGE_EXTERNAL_STORAGE`, which exists since Android 11, so that is the oldest version supported. The app explains it before sending the person to the settings, and stops serving when it is taken away. Folders under `Android/data` stay closed, which Android allows no app to change.

### Looking Through Everything on Demand

"Images", "Large Files" and search walk the storage when someone opens them and keep the result for a short time. An index would be faster on phones with very many files, but it could be out of date and would need a database.

### Clean Up Selects Nothing

The app lists large files, downloads that did not change for 90 days, installers and empty folders. It selects none of them, because it cannot know what someone still needs, and Android has no trash for these files.

## Consequences

### Positive

- One set of rules for files on the server, on a computer and on a phone.
- Most of the app can be tried in a desktop browser.
- The app needs no Google services.

### Negative

- Formats that the web view cannot play open in another app.
- The APK is signed with a debug key. It installs by hand and is not in an app store.
