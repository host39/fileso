# Fileso Architecture

## Components

The Rust API serves the browser workspace and the server's own named shares. Load immutable share roots, access ceilings and anonymous-network allowances from the operator's file at startup. The storage layer validates paths and revisions, performs directory and file work and stages writes beside their target. A protected transfer ledger records enough upload state to resume safely across server restarts.

Each Android or computer device offers only locally configured roots. It initiates an outbound connection under its own revocable credential. The tunnel carries the owner's live requests without exposing a device listener or maintaining a replica. The server groups and presents its own roots and connected roots as separate sources.

The Android client supplies offline storage browsing, media and cleanup, plus protocol adapters for Fileso, WebDAV, SMB, FTP and SFTP. Desktop clients reach the server through its WebDAV adapter using the same scope as its other interfaces. When a browser copies within one machine, that machine performs the operation. Between machines use bounded relay transfers, rechecking source revision.

## Authority and State

Enforce owner, scope, network and per-share checks together. Deny path escape and apply explicit symlink and special-file rules on every route. Anonymous network access depends on trusted addressing and configured host names. Treat an unrecognized proxy as lacking network authority. Read tickets are single-file capabilities derived from revocable access. A completed write publishes only the assembled file. A failed final placement retains the staged bytes for retry, rename or explicit replacement.

## Verification

Run the same behavioral cases against browser and API access, desktop WebDAV and registered devices. Check revocation, different network paths, offline tools, linked files, stale revisions, dropped connections, competing destinations, unsupported media and read-only rejection. Exercise documented WebDAV and Android edge gaps separately from the supported server storage guarantees.

See [Features](FEATURE.md) for precise behavior and [the companion document](IDEA.md) for its context.
