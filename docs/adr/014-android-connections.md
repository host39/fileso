# ADR-014: Connections, Transfers and Sharing on Android

## Status

Accepted

## Context

The Android app reaches other storage: SMB, SFTP, FTP, WebDAV and a Fileso server ([#8](https://github.com/host39/fileso/issues/8)). It also offers chosen folders of the phone to the owner's other devices ([#12](https://github.com/host39/fileso/issues/12)). Copies to and from them take long enough that the app is often no longer on the screen.

## Decision

### Every Connection Is a Device

`packages/phone` serves each connection below `/devices/{id}` with the routes it already has for the phone's own files. The page shows a remote folder with the same screens and only changes the start of the address, as the web app does for [devices](./011-devices.md).

- SMB, SFTP, FTP and WebDAV are file stores in `packages/remote`. Each has one share, `files`.
- A Fileso server needs no store. The phone passes requests on to it, and its devices are reached the same way. The access token is added on the phone, so the page never has it.

### Rust Speaks the Protocols

The protocols are Rust libraries inside the app rather than Android ones. The same code runs in tests on Linux against real servers (`scripts/test-remote.sh`), and copying keeps one set of rules for names, revisions and complete-or-absent files.

### Nobody Is Trusted Silently

The first connection to an SSH server, and to a server whose certificate no known authority signed, stops and shows the fingerprint. The connection remembers what a person accepted. When the server shows something else later, the app says that it changed and stops again. FTP uses TLS unless someone turns it off, and the app warns about addresses with `http://`.

### Passwords Stay in the Key Store

Passwords and tokens are encrypted with a key in the Android key store, which cannot leave the phone. For Fileso the phone signs in once, creates an access token of its own and forgets the password. The token can be revoked in the web app. A person can also choose that nothing is saved and enter the password after each start.

### The Phone Copies, Not the Page

A queue in `packages/phone` does all copying, two transfers at once, and writes its state to a file. It resumes where the target allows it. While it works, or while folders are shared, a foreground service keeps Android from stopping the app, with a notification that shows the progress. It has the type `specialUse`, because `dataSync` ends after six hours a day and folders are shared for longer.

### Sharing Uses the Device Tunnel

The phone registers as a device of one Fileso server and serves the chosen folders with `packages/tunnel`, like a Linux computer. A folder is read only unless its owner changes that. The device's own store knows only the chosen folders, so a mistake of the server cannot reach others.

## Consequences

### Positive

- One file client, one set of screens and one set of rules for all storage.
- A remote store can be tested and used without Android.

### Negative

- SSH servers that only have an RSA host key cannot be used: the `rsa` crate has an open advisory. There is no sign-in with SSH keys.
- WebDAV knows only a user name with a password, and an interrupted upload to it starts again. FTP servers that begin with TLS on a port of their own are not supported.
- An account with a second factor connects with an access token from the web app.
- Swiping the app away stops transfers and sharing. They go on when it opens again.
- Copying from one server to another passes through the phone.

## References

- [Devices](../devices.md)
- [ADR-011: Devices](./011-devices.md)
- [ADR-013: Android App](./013-android-app.md)
