# Shares

A share is a folder on the server that Fileso serves under a name. The operator lists the shares in a [TOML](https://toml.io) file and sets [`SHARES_FILE`](./env.md) to its path. Nothing outside these folders is reachable, and no request can add or change a share. Restart the server after editing the file.

```toml
[[share]]
name = "media"
path = "/shares/media"

[[share]]
name = "inbox"
path = "/shares/inbox"
access = "read_write"
networks = ["192.168.1.0/24", "fd00::/8"]
```

| Key | Required | Default | Description |
| --- | --- | --- | --- |
| `name` | Yes | none | Name in the API and the apps. Up to 64 lowercase letters, digits and `-` |
| `path` | Yes | none | Absolute path of the folder |
| `access` | No | `read_only` | `read_only` or `read_write` |
| `networks` | No | none | Networks in CIDR form that use this share without an account |

An unknown key, a relative path, a repeated name or a malformed network stops the server at startup.

## Who Reaches a Share

| Caller | Reaches |
| --- | --- |
| A signed-in administrator | Every share |
| A program with an administrator's access token | Every share. The `read` scope covers reading, the `write` scope covers changes, and a token can hold both |
| Anyone on a network in `networks`, without an account | That share only, with its `access` |
| Any other account | Nothing |

A share the caller may not use answers like one that does not exist. [File managers](./file-managers.md) use an access token as their password.

### Networks

`networks` trusts every device on that network, including a guest's phone and a compromised television. Prefer read-only shares, keep the range small, and leave it out for a server that is reachable from the internet.

Traffic without TLS can be read and changed by others on the network.

Behind a reverse proxy the server needs to know the client's own address. Set [`AUTH_TRUSTED_PROXIES`](./env.md#authentication). A request that came through a proxy the server does not know counts as no network at all.

In Docker with the default bridge network, connections can appear to come from the bridge's gateway instead of the client. Check the address in the server's view before listing a network, and never list the bridge's own range. Host networking or a trusted proxy keeps the client's address.

### Host Names

A page on the internet can point its own host name at a private address and read the answers in the visitor's browser. Requests without an account must therefore address the server by IP address, as `localhost`, or by a name in [`PUBLIC_HOSTS`](./env.md). Signed-in requests work with any name.

## Search and Free Space

`GET /api/shares/{share}/search?text=trip` finds files and folders by a part of their name, below `path` when it is given. It stops after 500 results or 10 seconds, and `complete` is then `false`.

`GET /api/disks` lists the disks behind the shares a caller may use, with their size and free space. Shares on the same disk are listed together.

## Links and Special Files

- A symbolic link works when it leads to a place inside the same share. One that leads out is listed with the kind `other` and cannot be opened.
- Deleting or moving a link affects the link, not its target.
- Sockets, pipes and devices are listed as `other` and never opened.
- Copying a folder leaves out links and special files and says how many in `skipped`. Between two devices the same holds, and moving a folder there leaves its links behind.
- A listing marks a link with `isLink`.

## Changes Are Complete or Absent

An upload or copy is written to a hidden file beside its destination, flushed to disk and then renamed. A dropped connection or a full disk leaves the old file as it was. Names that begin with `.fileso-part-` are reserved for this: they are not listed and cannot be used. [Large transfers](./transfers.md) keep theirs until they are finished or expire. After a crash during a copy or a simple upload, the leftover file can be deleted by hand while the server is stopped.
