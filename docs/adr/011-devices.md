# ADR-011: Devices

## Status

Accepted

## Context

An owner wants chosen folders of one device on the others ([#12](https://github.com/host39/fileso/issues/12)). [ADR-009](./009-transfer-routes-and-ios.md) decided the route: the device keeps a connection to the server, and requests travel back through it. This record covers how.

## Decision

### The Device Serves the Same API

The routes for shares, uploads and WebDAV are a crate of their own (`packages/routes`), mounted by the server for its folders and by a device for its own. A client that can use the server can use a device by changing the start of the path. Resuming, revisions and complete-or-absent writes come with it.

### HTTP/2 in Reverse

The device sends an HTTP/1.1 request with `Upgrade: fileso-device`. After the server's `101` the connection carries HTTP/2 with the roles swapped: the server sends requests, the device answers. HTTP/2 brings parallel requests, flow control for each of them, cancellation, and pings that notice a dead connection. Fileso adds no protocol of its own.

### The Device Decides

- The shares are in a file on the device. The server does not store them and has no request that changes them.
- The device itself enforces read-only and refuses paths that leave a share, with the code the server uses.
- The server passes on only listed headers. A device never sees the owner's session, and its answers cannot set cookies or change the security headers of the server's origin.

### A Key for Each Device

Registering returns a random 256-bit key. The server stores its SHA-256 digest, which is enough for a secret that cannot be guessed. The key opens one thing, the connection of this device, so a stolen key gives no access to files. An RSAuth access token would have opened all of them. Accounts, sessions and sign-in stay with RSAuth ([ADR-005](./005-authentication-with-rsauth.md)).

### Online Is a Fact, Not a Record

A device is online while its connection is open in the server's memory. The database keeps only when it was last seen. This needs a single server process, which is how Fileso is deployed.

## Consequences

### Positive

- No open port, address or certificate on a device.
- New file routes work on devices without extra code.

### Negative

- The owner has to trust the server: whoever controls it can use the shares of connected devices. They cannot reach other folders or write to a read-only share.
- Whoever holds a stolen key can pose as that device and receive what the owner uploads to it, until the owner removes it.
- Copying between two devices goes through the client, which downloads and uploads.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| WebSocket with messages of our own | Would need its own streams, flow control and cancellation |
| HTTP/2 inside WebSocket | Passes proxies that know only WebSocket, for another layer around every byte. Can be added when someone needs it |
| SSH reverse tunnels | A second server, accounts and keys to manage |
| The device polls the server for work | Slow to react, and awkward for large transfers |

## References

- [Devices](../devices.md)
- [ADR-008: Resumable Uploads](./008-resumable-uploads.md)
