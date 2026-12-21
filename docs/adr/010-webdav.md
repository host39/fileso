# ADR-010: WebDAV for File Managers

## Status

Accepted

## Context

[ADR-006](./006-product-and-protocol-boundaries.md) chose WebDAV so that Dolphin and Thunar open a share without a new desktop program. The protocol is XML over HTTP with years of client habits around it.

## Decision

### Library for the Protocol, Own Code for the Bytes

[`dav-server`](https://github.com/messense/dav-server-rs) answers `PROPFIND`, `MKCOL`, `COPY`, `MOVE` and `DELETE` on top of a file system that Fileso provides. That file system is a thin layer over `FileService`, so every permission check stays in one place. `GET` and `PUT` do not go through the library: they use the code behind the JSON API, which gives ranges, revisions and writes that are complete or absent.

### No Locks

The server announces WebDAV class 1. Locks would need state that expires and that the JSON API respects too. Dolphin and Thunar work without them.

### Access Token as the Password

File managers know only a name and a password. The password is an RSAuth access token. The account's password is not accepted, because password sign-in uses OPAQUE, which exists so that the server never sees it.

A caller without an account who opens a share that is not open to them gets `401` and not `404`, because a file manager asks for a password only then. A share that does not exist answers the same, so nothing is revealed.

### Refused Uploads Are Read to Their End

KDE sends a whole file before it looks at the answer. The server therefore reads the body of a request that it refuses with `401`, for at most 30 seconds, so the file manager can repeat the request with the password.

## Consequences

### Positive

- One permission check and one way to write files for all protocols.

### Negative

- Programs that insist on locks may open files read-only.
- A copy inside a file manager cannot resume.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Write the protocol by hand | Many details of XML and client behavior for no gain |
| Let the library read and write the disk | Its writes replace a file in place, and it knows nothing about the shares' permissions |
| A Dolphin plugin (KIO worker) | Code to build and ship for each desktop, while WebDAV is already there |

## References

- [File managers](../file-managers.md) and [shares](../shares.md)
- [ADR-007: File Server](./007-file-server.md)
