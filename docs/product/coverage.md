# Requirements Coverage

Maps each item in [requirements.md](./requirements.md) to an issue or an explicit scope decision. Update this table when an issue closes or a requirement changes.

| Requirement | Covered by | State |
| --- | --- | --- |
| Product boundaries: no public sharing, no replacement desktop explorer, HTTP not mandatory | [ADR-006](../adr/006-product-and-protocol-boundaries.md) | Done ([#3](https://github.com/host39/fileso/issues/3)) |
| Self-hosted Docker server with headless, scoped, read-only or read-write shares | [Shares](../shares.md), [deployment](../deployment-container.md) | Done ([#4](https://github.com/host39/fileso/issues/4)) |
| Browse, open, copy, upload, download, create and delete over the API | [ADR-007](../adr/007-file-server.md) | Done ([#4](https://github.com/host39/fileso/issues/4)) |
| Optional sign-in for trusted local use, strong authorization for remote access | [Shares](../shares.md#who-reaches-a-share) | Done ([#4](https://github.com/host39/fileso/issues/4)) |
| Large transfers with progress and recovery after a dropped connection | [Large transfers](../transfers.md) (server, done in [#5](https://github.com/host39/fileso/issues/5)), [ADR-014](../adr/014-android-connections.md) (background operation on Android, done in [#8](https://github.com/host39/fileso/issues/8)), [#10](https://github.com/host39/fileso/issues/10) (iOS) | Done except iOS |
| Web file browser | [ADR-012](../adr/012-web-file-manager.md) | Done ([#6](https://github.com/host39/fileso/issues/6)) |
| Offline Android explorer without an account, with cleanup and playback | [Android app](../../apps/apk/README.md), [ADR-013](../adr/013-android-app.md) | Done ([#7](https://github.com/host39/fileso/issues/7)) |
| Android connections to SMB, FTP, SFTP or FISH, WebDAV and the Fileso server | [Android app](../../apps/apk/README.md#connections), [ADR-014](../adr/014-android-connections.md). SFTP, not FISH | Done ([#8](https://github.com/host39/fileso/issues/8)) |
| Direct transfer or relay through the server, and iOS platform limits | [ADR-009](../adr/009-transfer-routes-and-ios.md) | Done ([#9](https://github.com/host39/fileso/issues/9)) |
| iOS file and transfer workflows | [#10](https://github.com/host39/fileso/issues/10) | Waits for the owner |
| Shared locations in Dolphin, Thunar if feasible | [File managers](../file-managers.md) | Done ([#11](https://github.com/host39/fileso/issues/11)) |
| Optional device registration, chosen folders per device, online state | [Devices](../devices.md) | Done ([#12](https://github.com/host39/fileso/issues/12)) |
| Nextcloud, OneDrive, Google Drive and native desktop plugins | [Order and conditions](./integrations.md) ([#13](https://github.com/host39/fileso/issues/13)) | Deferred, each waits for its own issue |
| Synchronized endpoints and credentials | None. End-to-end encryption is required if it is ever added | Deferred |
| Public links, multi-user collaboration, Windows and macOS explorers | None | Out of scope |
| Validate: offline browse without sign-in | `apps/apk/test/device.js`, in an emulator without a network | Done ([#7](https://github.com/host39/fileso/issues/7)) |
| Validate: a large transfer that recovers | `apps/api/src/tests/uploads.rs` | Done ([#5](https://github.com/host39/fileso/issues/5)) |
| Validate: browse a remote server | `scripts/test-remote.sh`, and `apps/apk/test/device.js` in an emulator | Done ([#8](https://github.com/host39/fileso/issues/8)) |
| Validate: a refused write to a read-only share | `refuses_every_write_to_a_read_only_share` in `apps/api/src/tests/files.rs` | Done ([#4](https://github.com/host39/fileso/issues/4)) |

## Notes

- `idea.md` and `requirements.md` hold the supplied text. Each file gained a top-level heading, headings use title case, and the two sections both named "Additional project details" have distinct names, because markdownlint and the title case rule require it.
