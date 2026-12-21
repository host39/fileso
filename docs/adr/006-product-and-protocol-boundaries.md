# ADR-006: Product and Protocol Boundaries

## Status

Accepted

## Context

The [requirements](../product/requirements.md) ask for three things that pull in different directions: a phone explorer that needs no account or network, a self-hosted server that exposes chosen folders to the owner's own devices, and large transfers that survive a dropped connection. The product name suggests HTTP, and "file sharing" suggests public links. Neither is a requirement. This record fixes what Fileso is, which protocol serves which job, and who may reach what, so the later issues build on one set of rules.

## Decision

### Three Parts That Work Alone

| Part | Works without | Issue |
| --- | --- | --- |
| Local explorer on the phone | Network, account, server | [#7](https://github.com/host39/fileso/issues/7) |
| File server for chosen folders, with the web file browser | Any phone or desktop app | [#4](https://github.com/host39/fileso/issues/4), [#6](https://github.com/host39/fileso/issues/6) |
| Access to the owner's registered devices | Nothing: it needs the server | [#12](https://github.com/host39/fileso/issues/12) |

A part never requires one below it. The phone explorer opens to local files and never asks for a server. The file server is complete with no device registered.

### One Owner

Fileso serves one owner and that owner's devices. There are no public links, no guest accounts and no sharing between people. An account that is not an administrator of the server reaches no files. Family members who need their own files run on their own server or use a product built for collaboration.

### Nothing Is Exposed by Default

- A share is a named folder that the operator lists in a configuration file. A server without that file starts and serves no files. The API cannot add, widen or remove a share, so a stolen session cannot expose a new folder.
- Each share is `read_only` or `read_write`, and `read_only` is the default. The server enforces it for every protocol in one place.
- A path is always relative to its share. `..`, absolute paths and symbolic links that lead out of the share are refused by the operating system calls that open the file, not by comparing strings.

### Authorization

- Remote access needs an [RSAuth](./005-authentication-with-rsauth.md) sign-in, or an access token for programs that cannot sign in.
- Sign-in is optional only where the operator says so: a share can name the networks that may use it without an account. No share does by default. Such a caller reaches those shares and nothing else: no administration, no other shares, no transfers of other callers.

### Protocols

| Job | Protocol | Why |
| --- | --- | --- |
| Browse and change files from the web and the apps | JSON over HTTP | One typed API for every client, described by OpenAPI |
| Download | HTTP with range requests and entity tags | Every client can resume, and a changed file is noticed instead of joined to the old half |
| Resumable upload | [tus 1.0](https://tus.io/protocols/resumable-upload) over HTTP | A published protocol with maintained clients for browsers, Android and iOS |
| Open a share in a desktop file manager | WebDAV over HTTP | Built into Dolphin and Thunar, so Fileso needs no desktop explorer ([#11](https://github.com/host39/fileso/issues/11)) |
| Reach other storage from the phone | SMB, FTP, SFTP and WebDAV as a client | The phone connects to servers that already exist ([#8](https://github.com/host39/fileso/issues/8)) |

The server does not speak SMB, FTP or SFTP. Every system Fileso runs on already has a mature server for each, and a folder can be offered through both at once. HTTP is the choice for these jobs, not a rule: direct transfer between devices is decided in [#9](https://github.com/host39/fileso/issues/9).

### Out of Scope

- Public links and multi-user collaboration.
- File explorers for Windows, macOS or the Linux desktop.
- Synchronizing folders, versions and trash across devices.
- Synchronizing saved endpoints or credentials. If it is ever added, credentials are end-to-end encrypted.
- Cloud providers, until [#13](https://github.com/host39/fileso/issues/13) puts them in order.

## Consequences

### Positive

- The first version is small: each part is useful before the next one exists.
- One permission check covers the API, WebDAV and device access.

### Negative

- Changing shares means editing a file on the server and restarting it. A settings screen cannot do it.
- A household with several people cannot give each person their own shares on one server.

### Neutral

- WebDAV clients cannot resume an upload. Large uploads from a desktop file manager start again after a dropped connection, while the web and the apps resume.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Manage shares through the API | Turns a stolen session into access to the whole disk of the server |
| Serve SMB, FTP and SFTP too | Repeats servers that every system already has, each with its own permission model to keep aligned |
| Our own chunked upload protocol | Every client would need a new library, and tus covers offsets, checksums and expiry |
| Resumable uploads through the IETF HTTP draft | Fewer client libraries than tus. The server keeps offsets in a way that would allow adding it |
| Per-user permissions on shares | Multi-user collaboration is outside the product |

## References

- [Requirements](../product/requirements.md) and their [coverage](../product/coverage.md)
- [ADR-005: Authentication With rsauth](./005-authentication-with-rsauth.md)
