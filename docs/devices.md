# Devices

A computer or an Android phone can offer chosen folders to its owner's other devices, through the owner's server. It works from behind a home router and in a mobile network, because the device opens the connection. Nothing on the device listens for connections.

Registering a device shares nothing by itself. On a computer the folders are listed in a file, on a phone they are chosen in the app. The device refuses everything else, and the server cannot add to the list.

## Set Up a Linux Computer

1. In the web app, open Devices and choose Add Device. It shows the device's key once. Without the web app, send `POST /api/devices` with `{"name":"Laptop","kind":"laptop"}` and an access token that holds `write`.
2. Build the program with `cargo build --release -p fileso-device` and copy `target/release/fileso-device` to `/usr/local/bin/`.
3. Store the key in `/etc/fileso-device/key`, readable by the user that runs the program and nobody else.
4. List the folders in `/etc/fileso-device/shares.toml`. The format is that of the server's [shares file](./shares.md), without `networks`: only the signed-in owner reaches a device.

   ```toml
   [[share]]
   name = "inbox"
   path = "/home/jo/Inbox"
   access = "read_write"

   [[share]]
   name = "photos"
   path = "/home/jo/Pictures"
   ```

5. Run it as the user that owns the folders, for example with systemd in `/etc/systemd/system/fileso-device.service`:

   ```ini
   [Unit]
   Description=Fileso device
   After=network-online.target
   Wants=network-online.target

   [Service]
   User=jo
   StateDirectory=fileso-device
   Environment=FILESO_SERVER=https://files.example.com
   Environment=DEVICE_KEY_FILE=/etc/fileso-device/key
   Environment=SHARES_FILE=/etc/fileso-device/shares.toml
   Environment=STATE_DIR=/var/lib/fileso-device
   ExecStart=/usr/local/bin/fileso-device
   Restart=on-failure
   NoNewPrivileges=true

   [Install]
   WantedBy=multi-user.target
   ```

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `FILESO_SERVER` | Yes | none | Address of the server, such as `https://files.example.com` |
| `DEVICE_KEY_FILE` | Yes | none | File with the device's key |
| `SHARES_FILE` | Yes | none | The folders to offer. A mistake in the file stops the program |
| `STATE_DIR` | Yes | none | Folder that remembers unfinished uploads. Created when missing |
| `ALLOW_HTTP` | No | `false` | `true` permits an `http://` server. The key and all files then cross the network in readable form |
| `LOG_LEVEL` | No | `info` | `debug`, `info`, `warn` or `error` |

The program trusts the certificate authorities of the system, so a server with a certificate of your own authority works once the system trusts it. Restart the program after editing the shares file.

## Share From an Android Phone

1. In the [app](../apps/apk/README.md), add a connection to the Fileso server and sign in.
2. Open Share From This Phone, turn it on and choose the folders. Each is read only until you change that.

The app registers the phone as a device by itself. Folders stay reachable while the app runs in the background, which Android shows with a notification. After the app was swiped away or the phone restarted, open the app once.

## Use a Device

`GET /api/devices` lists the devices with `online` and the time each was last seen. A device that lost its connection without saying so shows as online for up to 35 seconds.

Everything under `/api/devices/{id}/` works like the server's own files:

| Server | Device |
| --- | --- |
| `/api/shares/...` | `/api/devices/{id}/shares/...` |
| `/api/entries/...` | `/api/devices/{id}/entries/...` |
| `/api/disks` | `/api/devices/{id}/disks` |
| `/api/uploads/...` | `/api/devices/{id}/uploads/...` |
| `/dav/...` in [Dolphin and Thunar](./file-managers.md) | `/api/devices/{id}/dav/...` |

While the device is not connected, these answer `503` with `DEVICE_OFFLINE`. An [upload that was interrupted](./transfers.md) continues when the device is back, also after it restarted.

## Remove a Device

`DELETE /api/devices/{id}` disconnects it at once and refuses its key from then on. Do this when a computer is lost. Files on the device stay. To replace a key, remove the device and register it again.

## Behind a Reverse Proxy

The proxy must let the device change the protocol of its connection, as it does for WebSocket. Caddy and Traefik do this by default. For nginx:

```nginx
map $http_upgrade $connection_upgrade {
  default upgrade;
  ""      "";
}

location / {
  proxy_http_version 1.1;
  proxy_set_header Upgrade $http_upgrade;
  proxy_set_header Connection $connection_upgrade;
  # and the settings in deployment-container.md
}
```

A proxy that only passes WebSocket upgrades does not work for devices. The device logs `tunnel.agent.connect.refused 426` when the proxy removed the request to upgrade.
