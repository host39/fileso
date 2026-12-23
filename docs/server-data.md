# Data on the Server

What a Fileso server stores, field by field, and who can read it. This page follows the schema and the code as of December 2026. Accounts, sessions and access tokens are in [RSAuth's page](https://github.com/atb00ker/rsauth/blob/main/docs/server-data.md).

Nothing in Fileso is encrypted end to end. The server shares folders that lie on it, and other programs use the same files.

## Fields

| Data | Where | Protection |
| --- | --- | --- |
| Shared files with their names, sizes and times | The folders of the [shares file](./shares.md) | Readable. Encrypt the disk |
| Parts of uploads | Hidden files inside the share | Readable until the upload is complete or expires |
| Which folders are shared, and for whom | The shares file | Readable, never in the database |
| `uploads` | Share, path, size, progress, overwrite, revision, times, error, and the network address of a caller without an account | Readable. Deleted after `expires_at` |
| `devices` | Name, kind, when it was added and last seen | Readable |
| `devices.key_digest` | Key of the device | Hashed |

## Data That Only Passes Through

| Data | What the server sees |
| --- | --- |
| Files on [connected devices](./devices.md) | Names and content while they are transferred. It stores neither, and does not store what a device shares |
| Search and previews | Made from the files at that moment |

Each connection is protected by TLS, but the server reads what passes between them ([ADR-009](./adr/009-transfer-routes-and-ios.md)).

## Where End-to-End Encryption Does Not Apply

| Case | Why |
| --- | --- |
| Files of the server | They belong to the owner's folders, and file managers, WebDAV and other programs open them |
| The web app | It shows, searches and previews files on the server |
| Files between devices | The web app shows them too. Encryption between devices is not part of this version |
| Saved connections of the phone app | They never leave the phone. If they are ever synchronized, they have to be encrypted end to end ([ADR-006](./adr/006-product-and-protocol-boundaries.md)) |

## Leftovers and Copies

- The request log has the method, path, status and duration of each request, never a body or query. Requests over WebDAV and requests to a connected device have the path of the file in their own path, so **the log can contain names of files and folders**. Shares of the web app send it in the query, which is not logged.
- Backups of the folders and the database are as readable as the originals.

## Differences From the Design

Found while writing this page and not changed.

1. The server does not store what a device shares, but names of files on a device can reach the server's log.
