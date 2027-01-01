# Fileso Features

A personal file manager for a self-hosted server, selected folders on connected devices, Android storage and remote file services. Local phone use is independent. A server share is a named directory with a fixed access ceiling. No public link service, shared team workspace or replacement desktop explorer is implied.

Supported describes behavior present in the reviewed revision. Required identifies approved work that remains. Open questions are outside those commitments.

## Feature Index

| ID | Area | Outcome | Status |
| --- | --- | --- | --- |
| [F-001](#f-001-publish-named-folders) | Server access | Publish named folders | Supported |
| [F-002](#f-002-enforce-independent-access-limits) | Server access | Enforce independent access limits | Supported |
| [F-003](#f-003-identify-network-access) | Server access | Identify network access | Supported |
| [F-004](#f-004-inspect-storage-and-find-entries) | File operations | Inspect storage and find entries | Supported |
| [F-005](#f-005-manage-ordinary-entries) | File operations | Manage ordinary entries | Supported |
| [F-006](#f-006-confine-links-and-special-entries) | File operations | Confine links and special entries | Supported |
| [F-007](#f-007-use-the-browser-workspace) | File operations | Use the browser workspace | Supported |
| [F-008](#f-008-continue-a-download) | Transfer recovery | Continue a download | Supported |
| [F-009](#f-009-upload-in-stages) | Transfer recovery | Upload in stages | Supported |
| [F-010](#f-010-resolve-unfinished-work) | Transfer recovery | Resolve unfinished work | Supported |
| [F-011](#f-011-choose-the-transfer-path) | Transfer recovery | Choose the transfer path | Supported |
| [F-012](#f-012-offer-selected-device-folders) | Device enrollment | Offer selected device folders | Supported |
| [F-013](#f-013-recognize-reachability) | Device enrollment | Recognize reachability | Supported |
| [F-014](#f-014-explore-an-offline-phone) | Clients and integrations | Explore an offline phone | Supported |
| [F-015](#f-015-review-cleanup-suggestions) | Clients and integrations | Review cleanup suggestions | Supported |
| [F-016](#f-016-connect-android-to-other-services) | Clients and integrations | Connect Android to other services | Supported |
| [F-017](#f-017-mount-a-share-with-webdav) | Clients and integrations | Mount a share with WebDAV | Supported |
| [F-018](#f-018-preserve-existing-files-on-every-route) | Approved safeguards | Preserve existing files on every route | Required |
| [F-019](#f-019-end-access-consistently) | Approved safeguards | End access consistently | Required |
| [F-020](#f-020-preserve-availability) | Approved safeguards | Preserve availability | Required |

## Server access

### F-001 Publish named folders

**Supported.** Load a TOML shares file at startup. Each share needs a unique name of up to 64 lowercase letters, digits or hyphens and an absolute path. Default to read-only, allow explicit read-write and optional trusted CIDR networks. Reject unknown keys, relative paths, repeated names and malformed networks. Leave all other storage private.

**Acceptance.** A headless deployment with a bad network refuses startup. Correcting it exposes only the configured roots.

### F-002 Enforce independent access limits

**Supported.** Bootstrap the first administrator with a setup token. Use the canonical public origin and configured authentication including second-factor checks. Manage sessions and sign out. Create expiring read-only or read-write tokens in Settings, copy the secret once, inspect expiry and revoke to end program access. A signed-in administrator reaches every share. An administrator's personal token additionally needs read or write scope for the requested operation. An unauthenticated client on an explicitly listed network can use just that share within its configured limits. Other accounts gain no general file access. Conceal inaccessible shares as missing. A read-only ceiling applies to everyone.

**Acceptance.** An administrator cannot rename inside a read-only archive. A network guest can read the listed archive without discovering another disk.

### F-003 Identify network access

**Supported.** For anonymous access accept only an IP host, localhost or a configured public hostname. Trust forwarded client addresses only from configured proxies. Treat unknown proxy paths as lacking network access. Avoid authorizing a Docker bridge shared by unrelated clients.

**Acceptance.** A request with an unrecognized hostname cannot use an otherwise eligible local address. Signed-in access can work on another name.

## File operations

### F-004 Inspect storage and find entries

**Supported.** List accessible shares, group by disk with capacity and free space, browse folders and inspect names, kinds, sizes, times and link indicators. Search recursively by name fragment under a chosen folder. Stop at 500 results or ten seconds and flag incomplete results.

**Acceptance.** Two accessible shares on one disk report the same underlying capacity. A truncated search cannot claim there were no more matches.

### F-005 Manage ordinary entries

**Supported.** Create folders, upload, rename, copy, move and permanently delete with write permission. Support reading and downloading without mutation. Resolve destination collisions before replacing content. Hide reserved names starting with .fileso-part-. For ordinary file copies and uploads flush a neighboring temporary file before publishing it.

**Acceptance.** A full disk during a replacement leaves the previous file usable. Canceling the web deletion confirmation keeps the entry. There is no trash.

### F-006 Confine links and special entries

**Supported.** On the server follow links only within the same share. Show out-of-bounds links and special files as other and refuse opening. Removing or moving a link acts on the link. Recursive copies skip links and special entries and report skipped counts. Cross-machine moves leave those links behind.

**Acceptance.** Copy a directory with one regular file, one link and one pipe. Only the file arrives and two omissions are reported.

### F-007 Use the browser workspace

**Supported.** Serve the browser from the API origin. Navigate with keyboard, folders and paths. Filter, select multiple entries, inspect details, drag in files, open supported media, download individual files and configure appearance and conflict prompts. Use the same screens for a connected device. Use WebDAV for whole-folder retrieval.

**Acceptance.** A collision awaits a decision with prompts enabled. Saving a single file hands download progress to the browser. Reloading loses the page's local file grant.

## Transfer recovery

### F-008 Continue a download

**Supported.** Accept a byte range with the previous revision as If-Range. If content changed, restart with the new complete version. Issue a single-file read URL for browser playback or saving, valid up to twelve hours and bounded by the authorizing session or token.

**Acceptance.** Resume at the first missing byte of an unchanged video. Never append bytes from a revised video to an earlier version.

### F-009 Upload in stages

**Supported.** Support tus 1.0 creation, expiration and termination. Use Upload-Length and Upload-Metadata for size and destination information. Declare replacement choice and optionally require the known revision. Reject insufficient space, a conflicting name without replacement and read-only targets before content. Track safe progress, accept bytes at the current offset and query that offset after interruption. A simple one-request write lacks resume.

**Acceptance.** After a connection loss query the stored offset and continue there. A stale offset never appends duplicate bytes. After server failure at most 16 MiB need retransmission.

### F-010 Resolve unfinished work

**Supported.** Keep receiving data hidden. On final placement conflict mark the upload blocked with a reason. Accept a different path or explicit overwrite without retransmission. Show finished only after publication. Allow cancellation and expire partial uploads after seven days without new bytes. List finished transfers for a day. Scope anonymous transfers by client address. Restart a missing upload after a 404. Relist unfinished work after reload and reselect the source.

**Acceptance.** A second writer takes the destination mid-transfer. Choose a new name and finish without sending the file again.

### F-011 Choose the transfer path

**Supported.** Within one machine have that machine copy locally. Never automatically repeat a server copy whose outcome is unknown. Between machines keep the page open to read and upload in parts through the server. Stop if source revision changes. Registered devices do not expose direct peer listeners.

**Acceptance.** Closing the page interrupts a cross-machine transfer. Inspect an uncertain destination before retrying. An unavailable relay does not prevent independent local phone use.

## Device enrollment

### F-012 Offer selected device folders

**Supported.** Register a named computer or phone with its own credential. Only the signed-in owner reaches the device. Display its key once. Removing the device disconnects it immediately and invalidates its key while preserving local files. Register again to rotate it. Enrollment alone publishes nothing. The computer agent takes a server address, private key file, local shares file and transfer state directory. Default to HTTPS with system trust. Explicit HTTP exposes credentials and data. Restart to load changed folders. Only the device can expand its offered paths.

**Acceptance.** Register an empty device. No server-side choice reveals its home folder. After enabling a read-only directory remote writes still fail.

### F-013 Recognize reachability

**Supported.** Devices initiate outbound connections. List type, last seen and online state. Allow up to 35 seconds to detect a silent disconnect. Relay live file operations without keeping a remote mirror. Android background serving displays a notification and requires reopening after a swipe-away or restart.

**Acceptance.** Offline requests report DEVICE_OFFLINE (503). Pending transfers can resume after agent restart. A disconnected phone remains identifiable but unavailable. Reopening restores access only to its selected folders.

## Clients and integrations

### F-014 Explore an offline phone

**Supported.** Android 11 and later supports internal storage and cards with All files access. Without permission limit browsing to permitted storage. Browse, search, create, rename, copy, move, share, delete and open files without login or Google services. View pictures and play audio and video. Hand unsupported formats to an external app.

**Acceptance.** With networking disabled, copy a picture to a card and preview it. Refusing storage permission cannot grant a wider view.

### F-015 Review cleanup suggestions

**Supported.** Scan on demand and keep short-lived results for search and media views. Identify large files, downloads unchanged for 90 days, installers and empty folders. Preselect nothing. Require deliberate deletion because recovery through trash is unavailable.

**Acceptance.** An old installer remains present after a cleanup scan and after leaving the screen without selecting it.

### F-016 Connect Android to other services

**Supported.** Add Fileso at its configured public address, using an access token for second-factor accounts. Also support SMB 2/3, password SFTP with Ed25519 or ECDSA host keys, explicit TLS FTP or warned plain FTP, and password WebDAV including Nextcloud. Exclude implicit port 990 TLS. Compare unknown fingerprints before trust. Android 17 can require local network permission. Continue transfers in background. Removing the app leaves ordinary user files intact.

**Acceptance.** Switch apps during a copy. An interrupted ordinary WebDAV upload restarts. Denying network permission leaves local browsing available.

### F-017 Mount a share with WebDAV

**Supported.** Expose the root and individual shares to Dolphin, Thunar with GVfs and compatible clients. Prefer encrypted WebDAV. If any network shares are open the root lists those shares. Use an individual URL for a private share and /api/devices/{id}/dav/ for a device. Use any username and a token as password outside a permitted anonymous network. Support property reads, folder creation, copy, move, updates and deletion under normal permissions. No persistent custom properties or locking. Last completed write wins without a revision condition.

**Acceptance.** Bookmark a single read-only folder. Attempts to create files fail. An interrupted ordinary transfer must restart.

## Approved safeguards

### F-018 Preserve existing files on every route

**Required.** Extend safe replacement and restrictive file permissions to WebDAV and copied files. Android remote recursive deletion must respect link boundaries. Do not expand a device operation to an unrelated destination.

**Acceptance.** A failed WebDAV replacement preserves the previous tree. Deleting a remote directory with links leaves targets elsewhere untouched.

### F-019 End access consistently

**Required.** Recheck authority for long-running requests. Revoke removed Android connections and invalidate inappropriate device access after credential changes. Prevent unrelated web origins embedding private network media and reject untrusted device redirects.

**Acceptance.** After disconnecting an account, its former connection cannot continue acting. An expired grant cannot complete a later write.

### F-020 Preserve availability

**Required.** Limit upload ownership and resource consumption, bound WebDAV work and incomplete connections, and preserve ordinary access when another client is busy.

**Acceptance.** An unrelated client can browse while large property queries or uploads run. Cancelled work releases capacity.

## Open Questions

Additional Nextcloud chunking, OneDrive, Google Drive and dedicated desktop extensions are unscheduled options. Synchronizing endpoints or credentials would require end-to-end encryption. Physical device and network combinations remain unverified.
