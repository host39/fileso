# Environment Variables

`make setup` copies the samples when the targets are missing:

| App | Sample | Target |
| --- | --- | --- |
| API | `apps/api/.env.sample` | `apps/api/.env.local` |

Rust binaries read the process environment only. `scripts/with-env.sh <file> <command>` loads a file first (variables already set in the shell win), which is how `make dev`, `make migrate`, `make seed`, and the [Postgres tests](../CLAUDE.md#local-checks) use `apps/api/.env.local`.

Invalid or missing variables stop the process with a dotted key and every offending name, for example `api.config.env.invalid ENVIRONMENT, PORT`.

## API (`apps/api/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `local`, `development`, `staging`, or `production` |
| `HOST` | No | `127.0.0.1` | Bind address (`0.0.0.0` in containers) |
| `PORT` | No | `3000` | HTTP port |
| `LOG_LEVEL` | No | `info` | `debug`, `info`, `warn`, or `error` |
| `SERVER_NAME` | No | `Home Server` | What the apps call this server |
| `SHARES_FILE` | No | none | Path of the [shares file](./shares.md). Without it the server shares nothing. A mistake in the file stops the server |
| `PUBLIC_HOSTS` | No | none | Comma-separated host names that callers without an account may reach the server by. IP addresses and `localhost` always work. See [host names](./shares.md#host-names) |
| `WEB_DIR` | No | none, `/web` in the image | Folder of the built web app, with its `index.html`. The server then answers every `GET` that no other route takes with the app |
| `CORS_ALLOWED_ORIGINS` | No | none | Comma-separated origins browsers may call from, each exactly as the browser sends it: scheme, host, and a port unless it is the default (`https://app.example.com`, `tauri://localhost`). No wildcards, paths, trailing slashes, or default ports (`:443` for `https`); an entry in another form stops the server at startup. `http://localhost` and `http://127.0.0.1` on any port are always allowed in `local` |
| `AUTO_MIGRATE` | No | `true` | Apply pending migrations before listening. `false` requires [manually applied migrations](./deployment-container.md#migrations) and only verifies their history |
| `DB_HOST` | Yes | none | Postgres host |
| `DB_PORT` | Yes | none | Postgres port |
| `DB_NAME` | Yes | none | Postgres database name |
| `DB_USER` | Yes | none | Postgres username |
| `DB_PASSWORD` | Yes | none | Postgres password (inject from your secret store outside `local`) |
| `DB_SSL` | No | off for `local`, on elsewhere | `true` or `false`; overrides the default |
| `DB_SSL_ROOT_CERT` | No | bundled Mozilla roots | PEM file with the CA that signed the server certificate (for example a cloud provider bundle) |
| `DB_READONLY_USER` | No | none | Set to `readonly` for `make migrate` or `server migrate` to manage the role |
| `DB_READONLY_PASSWORD` | No | none | Set together with `DB_READONLY_USER`. Omit both to skip role management |

With SSL on, connections use `verify-full`: the certificate must chain to a trusted root and match `DB_HOST`.

## Migrate and Seed Binaries

The local `migrate` binary and `server migrate` apply migrations even when `AUTO_MIGRATE=false`. Only these manual commands use the optional `DB_READONLY_*` pair. Avoid passing those credentials to the running API.

The manual commands and `seed` use the database connection settings above. Only `seed` reads `SEED_*` variables.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `seed` refuses to run in `production` |
| `LOG_LEVEL` | No | `info` | Log level |
| `SEED_DIR` | No | `packages/database/seed` | Root folder that holds seed folders |
| `SEED_SKIP_IF_POPULATED` | No | none | `1` enables `SEED_SKIP_QUERY` |
| `SEED_SKIP_QUERY` | No | none | SQL returning one boolean; `true` skips seed |

## Authentication

[rsauth](https://github.com/atb00ker/rsauth) reads its own `AUTH_*` variables from the same environment. Its [reference](https://github.com/atb00ker/rsauth/blob/main/docs/reference.md) lists all of them. Fileso builds in password sign-in and access tokens. These matter most:

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `AUTH_PUBLIC_URL` | Yes | none | The origin people open Fileso at, such as `https://files.example.com`; plain `http://` only for `localhost`. A sign-in is made for this address, so signing in at any other fails with "Invalid username or password." The address of the server in the Android app must be the same |
| `AUTH_OPAQUE_SETUP` | Yes | none | Secret behind every password record. Losing it locks every account out, so back it up |
| `AUTH_ENCRYPTION_KEY` | Yes | none | Encrypts display names in the database |
| `AUTH_SETUP_TOKEN` | No | generated and logged at startup while no account exists | Needed to register the first account, which becomes the administrator. The sample's value is refused outside `local` |
| `AUTH_TRUSTED_PROXIES` | Behind a proxy | none | Comma-separated addresses or networks of the reverse proxy, whose `X-Forwarded-For` is believed |
| `AUTH_ACCESS_TOKENS` | No | `true` | Access tokens for scripts and file managers |

`server setup <environment file>` adds `AUTH_OPAQUE_SETUP` and `AUTH_ENCRYPTION_KEY` to the file when they are missing and never changes a value that is there. It creates a missing file readable by its owner only. `make setup` runs it for `apps/api/.env.local`.

Without a session or token these routes answer: the web app, `/health`, `/health/ready`, the sign-in routes under `/api/auth`, `/api/devices/connect` for [devices](./devices.md) with their key, and [shares opened to a network](./shares.md#who-reaches-a-share). In `local`, `/doc` and `/ui` are open too. Elsewhere they do not exist ([OpenAPI](./openapi.md)).

## Web (`apps/web/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `API_PROXY_TARGET` | No | `http://localhost:3000` | Server that the development server of the web app passes `/api` on to. The built app calls the server that sent it |
