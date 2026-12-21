# ADR-009: Transfer Routes and iOS

## Status

Accepted

## Context

Devices of one owner need to reach each other's chosen folders ([#12](https://github.com/host39/fileso/issues/12)). A transfer can go straight from device to device or through the owner's server. The choice decides how much networking code Fileso carries. iOS limits both what an app may read and what it may do in the background, which decides what can be promised there. Platform facts below were checked in December 2026 and need another look when the work on that platform starts.

### What a Direct Connection Needs

- An address. Phones and home machines sit behind address translation. A [measurement of 4.4 million attempts](https://arxiv.org/abs/2510.27500) from more than 85,000 networks saw hole punching succeed in about 70% of the cases, and only after a relay had introduced both sides. A relay is needed either way.
- An identity. A browser accepts only certificates for a name, which a phone on a home network does not have. The web app can therefore never connect to a device directly.
- A listener. [Android 17 puts local network access behind a permission](https://developer.android.com/privacy-and-security/local-network-permission), and iOS suspends listening apps.

### What iOS Permits

| Need | On iOS |
| --- | --- |
| Browse all files of the phone | Not possible. An app sees its own folder, and folders or files that the person picks in the system's file dialog |
| Offer a folder to other devices all the time | Not possible. A suspended app runs no code, and Apple tells apps to [close listening sockets in the background](https://developer.apple.com/library/archive/technotes/tn2277/_index.html) |
| Upload after leaving the app | Possible through a background `URLSession` that uploads from a file. [Force-quitting the app cancels it](https://developer.apple.com/forums/thread/686711) |
| Resume an upload | The system resumes by [the IETF draft](https://developer.apple.com/documentation/foundation/pausing-and-resuming-uploads), not by tus. An app can send a tus upload in pieces, each a background task of its own |
| Show the server in the Files app | Possible with a File Provider extension |

## Decision

### One Route: Through the Server

A device keeps an outgoing connection to the owner's server, and requests for its folders travel back through that connection. This works for every client, from the browser to the phone, without open ports, address discovery or certificates on devices. Nobody has to choose a route or understand one.

The route becomes direct in the sense that matters when the server is close: a server at home, reached over the home network or a VPN such as WireGuard or Tailscale, carries the data over that network and not over the internet. Fileso builds no VPN and no hole punching of its own.

### When a Direct Route Would Be Added

Only when a measured transfer between two devices on one network is held back by the server and not by the disks or the wireless link. It would then be an optimization behind the same requests: try the address that the device reported, prove its identity by a key pinned at registration, give up after two seconds and go through the server. The server stays the route that always works.

### What the Server Sees

Data passes through the owner's own server in readable form, protected by TLS on both connections. End-to-end encryption between devices is not part of this version, because the server holds the owner's files anyway and the web app has to show them.

### iOS

Feasible as a client, not as a device that offers folders:

1. Browse and manage the server's shares and other devices' folders.
2. Upload what the person picks, continuing in the background, and download into the app's folder, which the Files app shows.
3. No general file explorer for the phone, and no folders offered to others.

The work itself is [#10](https://github.com/host39/fileso/issues/10).

### Saved Connections and Credentials

They stay on the device that saved them and are not synchronized. If this changes, credentials are encrypted end to end before they leave a device, and the server never holds a key.

## Consequences

### Positive

- One path to build, test and secure. A device exposes no port.
- Losing the direct route can never break a transfer, because there is none.

### Negative

- The server's connection limits transfers between two devices, and each byte crosses it twice.
- No server, no access to other devices. The phone's own explorer and its connections to other storage do not need one.

### Neutral

- A machine that should be fast on the home network can run its own Fileso server, or offer the folder by SMB or SFTP.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Peer-to-peer library with hole punching and a fallback relay | Needs the relay anyway, does not serve the browser, and adds a second identity system |
| Direct connections on the local network only | Certificates and discovery for a gain that a home server already gives |
| WebRTC data channels | The one way for a browser to connect directly, but it needs signalling and a relay, and mobile systems end it in the background |
| Choose the route by hand | The requirements ask for a result, not for a networking decision by the person |

## References

- [ADR-006: Product and Protocol Boundaries](./006-product-and-protocol-boundaries.md)
- [ADR-008: Resumable Uploads](./008-resumable-uploads.md)
