# Container Deployment

The [image](../apps/api/Dockerfile) runs a static Rust server as UID and GID `10001`. The `scratch` image contains only `/server`, the web app in `/web` and a CA bundle. The server answers the API and the web app on one address. It needs PostgreSQL and an external reverse proxy for HTTPS.

## Build and Run

Build from the repository root after reviewing the embedded SQL in `packages/database/migrations/`.

```bash
docker build -f apps/api/Dockerfile -t fileso-api .
```

Create the PostgreSQL database first. Store the [API environment](./env.md) outside the repository, for example in a protected `/etc/fileso/api.env` file. Set `ENVIRONMENT=production` and supply `DB_HOST`, `DB_PORT`, `DB_NAME`, `DB_USER` and `DB_PASSWORD`. Set `AUTH_PUBLIC_URL` to the `https://` address people open. Use a database hostname reachable from the container. PostgreSQL TLS verification defaults to on in production. For a private CA, mount its certificate read-only and set `DB_SSL_ROOT_CERT` to the path inside the container.

Add the sign-in secrets to that file. The command keeps every value that is already there, so it is safe to repeat. Back the file up: without `AUTH_OPAQUE_SETUP` no password works.

```bash
docker run --rm --user 0:0 -v /etc/fileso:/etc/fileso fileso-api setup /etc/fileso/api.env
```

Describe the folders to share in `/etc/fileso/shares.toml` ([shares](./shares.md)). Paths in it are paths inside the container. Mount each folder there, with `:ro` for a read-only share so the kernel refuses writes as well.

For a reverse proxy running on the host, publish the HTTP port on loopback.

```bash
docker run -d --name fileso-api --read-only \
  --env-file /etc/fileso/api.env \
  -e SHARES_FILE=/etc/fileso/shares.toml \
  -v /etc/fileso/shares.toml:/etc/fileso/shares.toml:ro \
  -v /srv/media:/shares/media:ro \
  -v /srv/inbox:/shares/inbox \
  -p 127.0.0.1:3000:3000 fileso-api
curl --fail http://127.0.0.1:3000/health/ready
```

Run the probe once the server logs `api.server.listening`. Terminate TLS at the proxy and forward requests to `http://127.0.0.1:3000`. For a proxy in Docker, use a shared private network and forward to `http://fileso-api:3000` without publishing the port. Keep the API off the public network.

### File Permissions

The server reads and writes as UID and GID `10001`. Give that user access to the folders, or start the container with `--user` and the UID and GID that own them. New files belong to the user the server runs as. A share whose folder is missing or unreadable is logged as `api.shares.unavailable` and does not stop the server.

### First Account

While no account exists, the server logs a setup token as `rsauth.setup.token-issued`, unless `AUTH_SETUP_TOKEN` is set. The first account registers with that token and becomes the administrator, the only role that reaches files.

### Reverse Proxy

- Set `AUTH_TRUSTED_PROXIES` to the address the proxy connects from. Without it, sign-in limits count all clients as one, and shares opened to a network refuse everyone who comes through the proxy.
- Pass the original `Host` header on, and replace `X-Forwarded-For` instead of accepting the value a client sent.
- Allow request bodies of any size and turn request and response buffering off, otherwise the proxy stores each large file before passing it on. For nginx these are `client_max_body_size 0`, `proxy_request_buffering off` and `proxy_buffering off`.
- Let [devices](./devices.md#behind-a-reverse-proxy) upgrade their connection.
- Raise the proxy's read timeout. Copying a large folder answers when the copy is done.

### Limits

The server closes a connection that has not sent its request headers within 10 seconds and holds at most 1,024 connections at once (more wait to be accepted). It answers `408` with `REQUEST_TIMEOUT` when a request takes longer than 30 seconds. Uploads, downloads, copies, moves and deletions are exempt: an upload ends when it sends nothing for 60 seconds. The values are in `apps/api/src/helpers/serve.rs`, `packages/middleware/src/deadline.rs` and `packages/routes/src/files/content.rs`.

## Migrations

By default (`AUTO_MIGRATE=true`), startup applies pending [migrations](./adr/002-database-migrations-and-seed.md) under a PostgreSQL advisory lock before binding the HTTP port. The database account needs schema migration privileges. Back up persistent data before upgrading. Startup never seeds data or changes roles.

To use an API account without schema privileges, run a one-off command with separate migration credentials before starting each release.

```bash
docker run --rm --read-only --env-file /etc/fileso/migrate.env fileso-api migrate
```

This invokes `/server migrate` and exits. Supply the same database and environment settings as the API with a user allowed to apply SQL. Only set `DB_READONLY_USER` and `DB_READONLY_PASSWORD` on this command if you also want to manage the readonly role.

Set `AUTO_MIGRATE=false` in the API environment and grant the runtime user `SELECT` on `_sqlx_migrations` alongside its application permissions. This mode requires an exact match between successful migration records and the embedded versions and checksums. Missing history, a mismatch or a database failure stops startup before the server listens.

## Health Checks

Probe the server from the host or proxy. The runtime image has no shell or HTTP client.

| Probe | Path |
| --- | --- |
| Liveness | `GET /health` |
| Readiness | `GET /health/ready` returns `503` if PostgreSQL becomes unreachable after startup |

On `SIGTERM` the server stops accepting connections, gives in-flight requests 8 seconds to finish, drops the rest and closes the pool. `docker stop` kills a container after 10 seconds, so raise its `--time` together with `Limits::shutdown` in `apps/api/src/helpers/serve.rs`.

## Web App

The image serves the web app at `/`, on the address of the API. Outside the image, build it and point `WEB_DIR` at the result:

```bash
pnpm install --frozen-lockfile
pnpm --filter @fileso/web build
node scripts/compress-web.mjs apps/web/dist
```

The last step is optional and adds compressed copies, which the server prefers. Without `WEB_DIR` the server answers only its API.
