# ADR-012: Web File Manager

## Status

Accepted

## Context

The web app has to browse shares and devices, move large files and stay within reach of a keyboard ([#6](https://github.com/host39/fileso/issues/6)). A browser limits how: it cannot attach a header when it saves a file or plays a video, it forgets chosen files when the page closes, and it runs whatever the server's origin sends it.

## Decision

### One Origin

The API server also serves the web app. There is no address to configure, no cross-origin request, and a strict content security policy that allows scripts from this origin only. Files of a share are always sent as attachments, so an uploaded HTML page cannot run here.

### Links Instead of Cookies

Saving and playing use a link the app asks for first ([Large transfers](../transfers.md)). A link opens one file for reading, for 12 hours, and ends with the session or token that asked for it. The session itself stays in a header, so other sites cannot send requests in the owner's name.

### The Server Remembers Uploads

The page keeps transfers in memory. After a reload it lists what the server still holds and asks for the file again, because a page may not keep access to it. The browser's own list shows downloads, since only the browser knows how they go.

### Copies

Within the server or within one device, the machine that holds the files copies them. Between machines the page downloads and uploads in parts, and refuses to go on when the source changed in between. Folders are copied between machines one file at a time.

### Nothing Is Lost Silently

- A name that is taken stops the transfer until a person decides, unless they turned that question off.
- A copy the server makes is not repeated by itself after a lost connection, because the server may have finished it.
- Deleting asks first, since there is no trash.

## Consequences

### Positive

- One container and one address to run.
- The same screens work for the server and for every device.

### Negative

- Copying between machines needs the page open and uses the connection twice.
- Folders cannot be downloaded in one go. WebDAV ([ADR-010](./010-webdav.md)) covers that.
- Two pages do not see each other's transfers, only what the server holds.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| A cookie for downloads and players | Would need protection against forged requests on every route |
| A service worker that adds the header | Browsers restart it at will during long downloads |
| A separate static host for the web app | A second address, cross-origin rules and a setting that can be wrong |
| Zip archives for folders | Cannot continue after a lost connection |

## References

- [ADR-008: Resumable Uploads](./008-resumable-uploads.md)
- [ADR-011: Devices](./011-devices.md)
