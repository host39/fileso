# ADR-007: File Server

## Status

Accepted

## Context

[ADR-006](./006-product-and-protocol-boundaries.md) fixes what the server offers: folders that the operator names, one owner, one permission check for every protocol. This record covers how the server keeps those promises on a real disk, where paths change while they are used, uploads stop halfway and other programs write to the same folders.

## Decision

### The Disk Is the Truth

Files are read from and written to the shared folders directly. There is no index and no copy in the database, so a file another program adds is visible at once and removing Fileso leaves ordinary folders behind. PostgreSQL holds accounts and transfer state only.

### Confinement by the Operating System

Each share is opened once as a directory handle, and every path is resolved relative to that handle with [`cap-std`](https://github.com/bytecodealliance/cap-std). On Linux this uses `openat2` with `RESOLVE_BENEATH`. A `..`, an absolute path or a link that leads out fails in the call that opens the file, so there is no moment between a check and its use in which a link can be swapped.

### Permissions in One Place

`FileService` in the core takes a caller with every operation and decides whether the share admits the caller and allows the change. HTTP routes, and later WebDAV and device access, translate their requests into those calls. A share that does not admit the caller answers as if it did not exist.

### Who the Caller Is

The API has two kinds of caller: the owner, proven by an RSAuth session or access token of an administrator, and a network address that a share lists. Two attacks shape the second kind.

- **DNS rebinding.** A web page can point its own name at the server's private address. A caller without an account must therefore use an IP address, `localhost` or a configured host name.
- **Proxies.** Behind a proxy every client has the proxy's address. A request that shows signs of a proxy the server does not trust belongs to no network.

A request that carries a wrong token is refused even from a listed network, so a client notices that its session ended.

### Complete or Absent

New content goes to a hidden file in the destination folder, is flushed to disk and then renamed over the destination. Creating without replacing uses a rename that fails when the name is taken, so two uploads of the same name cannot overwrite each other. A caller who edits a file sends the revision they saw and is refused when it changed. The revision comes from the file's identity, size and change times, because hashing large files on every listing is too slow.

### Downloads Never Render

Every download is an attachment with `nosniff` and a content policy that blocks scripts. A shared HTML or SVG file must not run with the session of the web app.

### Time Limits

Quick routes answer within the request deadline. Transfers have no total limit, because a large file over a slow link is normal. They end when the client falls silent.

## Consequences

### Positive

- Nothing to import, rebuild or repair, and other programs can keep using the folders.
- A mistake in path handling in a route cannot leave a share.

### Negative

- Searching and counting inside large trees needs a walk of the disk.
- An upload needs free space for a second copy of a file that it replaces.
- Moving between file systems copies first and deletes afterwards, so a crash between the two leaves both.

### Neutral

- Ownership and permission bits of new files come from the user the server runs as. Copies do not keep the owner of the original.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Clean the path as text and join it to the folder | Links and races defeat it, and every route must remember to do it |
| An index of all files in PostgreSQL | Drifts from the disk as soon as another program writes |
| Object storage as the backend | The requirement is to share folders that already exist |
| Write uploads in place | A dropped connection destroys the old file |
| Content hashes as revisions | Reads every byte of a folder to list it |

## References

- [Shares](../shares.md) and [environment variables](../env.md)
- [ADR-005: Authentication With rsauth](./005-authentication-with-rsauth.md)
- [ADR-006: Product and Protocol Boundaries](./006-product-and-protocol-boundaries.md)
