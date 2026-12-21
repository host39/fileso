# ADR-008: Resumable Uploads

## Status

Accepted

## Context

A phone that uploads a video changes networks, goes to sleep and loses its connection. Starting a file of many gigabytes again is not acceptable. [ADR-006](./006-product-and-protocol-boundaries.md) chose tus 1.0 as the protocol. This record covers what the server guarantees behind it. Downloads need no state on the server, because HTTP ranges with entity tags already resume them.

## Decision

### Two Records, One Truth

The bytes go to a hidden file in the destination folder, and PostgreSQL holds how many of them count. The server first forces bytes to disk and then raises the count, every 16 MiB and when a request ends. Continuing cuts the file to the count, so bytes that a crash left behind half-written are never trusted. A file shorter than its count is lost, and the client is told to start again instead of getting a damaged file.

### The Newest Request Wins

One request at a time writes to an upload. A new one interrupts the old one, because the old one is most likely a dead connection that the server has not noticed yet.

### A Finished Transfer Is Never Thrown Away

When the last byte has arrived and the name is taken, the disk is read-only or the target changed, the upload is kept as blocked with its reason. A person picks another name or replaces the file, and nothing is sent twice. A finished upload stays on record for a day, for a client that lost the last answer.

### Refuse Early

Permission, name, folder and free space are checked before the first byte. They are checked again at the end, because all of them can change meanwhile.

## Consequences

### Positive

- Any client can resume, on another day and after a restart of the server.
- Moving the finished file into place is a rename on the same disk and takes no time.

### Negative

- Unfinished files take space in the share for up to seven days.
- Renaming the destination folder during an upload loses what arrived.

### Neutral

- The tus checksum extension is left out. TLS already protects the bytes on the way, and it would hash every byte once more.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Use the length of the file on disk as the count | After a power loss the length can include bytes that never reached the disk |
| Collect uploads in a central folder | The last step would copy the whole file when the share is on another disk |
| Keep the records in files next to the bytes | Listing uploads would need a walk of every share |
| Refuse a second request while the first is open | Clients would wait for a timeout after every change of network |

## References

- [Large transfers](../transfers.md), how a client uses it
- [tus 1.0](https://tus.io/protocols/resumable-upload)
- [ADR-007: File Server](./007-file-server.md)
