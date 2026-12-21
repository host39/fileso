# Requirements

## The Product

Fileso is a private way to work with local files and files on the owner's other devices. It should be more dependable for large transfers than the workflows that prompted it. It is not a public sharing service, a replacement for mature desktop explorers, or a commitment to using HTTP for every connection.

## Use Files Locally and on a Server

- On a phone, browse and manage local files without an account, internet connection or paired server. Android is the primary audience: provide a capable everyday explorer with useful operations such as opening media and basic cleanup. Include the iOS experience in the plan and distinguish what its platform permits.
- On the web, browse and manage folders the owner has explicitly exposed on a server: open, copy, upload, download, create and delete where permitted. On Linux, reach shared locations in Dolphin rather than requiring a separate desktop explorer. Support relevant existing remote servers such as WebDAV, SMB, FTP and SSH-based destinations where they make sense. Ordinary local use should not depend on any remote account.
- A large upload or download should have visible progress, continue when the user leaves its screen where supported, and have a recovery path after a dropped connection. A closed file view should not silently abandon a transfer. Tell the user what finished and what still needs attention.

### Local and Server Details

- Build Fileso from scratch. Provide a self-hosted Docker server and web file browser for browsing, copy/paste, upload/download, create/delete and managing explicitly mounted folders. Choose reliable resumable transfers; HTTP is preferred for browser transfers, with WebDAV and other appropriate protocols. Support read-only and read/write shares, scoped to chosen directories. Configure server shares headlessly. Reconcile optional auth for local use with strong authorization for remote administration and sharing.
- On mobile and desktop keep a transfer running after the user closes the transfer screen; handle interruptions and resume large uploads/downloads. Let the user add server locations to their existing file browser like WebDAV in Dolphin rather than requiring a full desktop replacement.
- Android: independent, offline local file browser with no login, inspired by FX File Explorer; use screenshots from the owner if helpful, not copied code. Include cleanup, playback where relevant, and home-cloud/remote connectivity: SMB, FTP, SSH/SFTP or FISH as appropriate, WebDAV and a suitable protocol for our own server. Consider Nextcloud, OneDrive and Google Drive later; do not prioritize the other cloud providers discussed. Owl File Explorer was also mentioned as a reference. Include iOS in the product plan; verify platform limits on local file access and background operation.
- Linux: build a Dolphin plugin first; explore a shared approach for Thunar if feasible. Reuse native support such as SMB rather than duplicating it. Do not build Windows or macOS explorers; track native plugins only as future possibilities if supported.

## Access the User's Other Devices

- An owner can optionally register multiple devices, choose exactly which folders each offers and decide whether access is read-only or read/write. A headless server can expose selected folders without opening a graphical setup tool. An unshared location should not appear accessible just because a device is registered.
- Example: someone starts with a phone-only explorer, later pairs a Linux machine, exposes one writable folder, and uses the phone to send a large file to that folder. They can also expose a read-only archive; they can browse or download it but not accidentally delete anything. From the web they can see which shared devices are currently reachable. Direct peer transfers or transfer through the server are ways of delivering the result, not user-facing obligations.

### Device Details

- Optional account/server API for registering multiple devices and browsing currently available folders from approved devices via web, Android/iOS or the Linux plugin. Select the folders to share per device, including a network-sharing option for chosen Android folders. Support read-only/read-write access. Same-owner transfer is the goal, not public links or multi-user collaboration.
- Evaluate peer-to-peer on the same VPN/LAN versus server-relayed transfers (or using the most reliable path automatically). Cross-device synchronization of saved remote endpoints/credentials was floated; defer the complexity, and use E2EE if credential sync is ever added. Refine account enrollment, peer discovery and permissions at design time.

## Scope and Validation

A reliable first version needs Android, web-server browsing and a credible Linux workflow, not new Windows or macOS file explorers, public share links or cloud-provider breadth. Future cloud integrations and saved connections should be separate scope decisions. Validate a no-login offline browse, a recovering large transfer and an attempted write to a read-only share.
