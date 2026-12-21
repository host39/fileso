# File Managers

Dolphin and Thunar open the [shares](./shares.md) like a local folder, without any Fileso software on the computer. The server offers them over WebDAV under `/dav/`, with the same permissions as everywhere else.

| File manager | Address |
| --- | --- |
| Dolphin | `webdavs://files.example.com/dav/` |
| Thunar, Files (Nautilus) | `davs://files.example.com/dav/` |

Type the address into the location bar (`Ctrl+L`). Add a share's name, as in `/dav/media`, to open that share directly. In Dolphin, drag the folder to the Places panel to keep it there. In Thunar, use Bookmarks.

Without TLS the schemes are `webdav://` and `dav://`. Use them only on a network you trust, because the password then travels in readable form.

Thunar needs GVfs with its WebDAV support. On Debian and Ubuntu, that is the package `gvfs-backends`.

## Signing In

A share that is open to your network needs no password. For the others, use an access token as the password. The user name can be anything.

1. Create an access token with an administrator's session and `POST /api/auth/tokens`. The web app has no page for this yet. The `read` scope is enough to look and copy from the server. Add `write` to change files.
2. Enter the token when the file manager asks for a password.

The account's own password does not work here, because it never leaves the browser or app that asks for it. A token can be revoked on its own when a computer is lost.

`/dav/` lists the open shares when at least one is open to your network. To reach a private share from there, open its own address, such as `/dav/private`, and the file manager asks for the password. A name that does not exist asks for a password too.

## Limits

- An interrupted copy starts again. [Large transfers](./transfers.md) that continue need a client that knows them.
- There are no locks. When two programs save the same file, the last one wins, unless a program sends the revision it knows.
- Custom properties (`PROPPATCH`) are not stored. Neither Dolphin nor Thunar needs them to manage files.
- A file is replaced only when the new content is complete.

## Behind a Reverse Proxy

The proxy must pass the methods `PROPFIND`, `MKCOL`, `COPY` and `MOVE` and the headers `Depth`, `Destination`, `Overwrite` and `Authorization`. nginx, Caddy and Traefik do this by default. For nginx, also set `client_max_body_size 0;` and `proxy_request_buffering off;` for `/dav/`.
