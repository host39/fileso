<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<img src="docs/brand/logo/svg/fileso-icon.svg" width="88" height="88" alt="" />

# Fileso

[![CI](https://github.com/host39/fileso/actions/workflows/code-quality.yml/badge.svg)](https://github.com/host39/fileso/actions/workflows/code-quality.yml)
[![License: PolyForm Noncommercial](https://img.shields.io/badge/license-PolyForm%20Noncommercial-2350A8)](LICENSE)

</div>

Fileso makes local and home-lab files easy to reach, without losing large transfers halfway through. A self-hosted server exposes the folders you choose, read-only or read-write, and nothing else.

It is started from [Rust Initialization](https://github.com/atb00ker/template-rust-init), and the first feature work is tracked in the [open issues](https://github.com/host39/fileso/issues). Today it has the file server, the web file manager, the program that offers folders of a Linux computer, and the [Android app](./apps/apk/README.md).

---

## Prerequisites

- Rust stable (see `rust-toolchain.toml`; rustup installs it on first build)
- Node.js 22 (see `.nvmrc`) and pnpm 10
- Docker (for the local Postgres database)
- Make (optional, recommended)
- Optional: [`watchexec`](https://github.com/watchexec/watchexec) (`cargo install --locked watchexec-cli`) to restart the API on change

---

## Quick Start

```bash
make setup          # install, copy .env.local files, start Postgres, migrate + seed
make dev            # Postgres, API on :3000 + web on :4000
```

The API applies pending PostgreSQL migrations before listening. For manual deployment, see [migration settings](./docs/deployment-container.md#migrations).

To share folders, write a [shares file](./docs/shares.md) and set `SHARES_FILE` in `apps/api/.env.local`.

Open <http://localhost:4000> and create the first account with the setup token the API logs. The dev server passes `/api` on to port 3000, or to `API_PROXY_TARGET`. In `local`, the OpenAPI document is at <http://localhost:3000/doc> and Swagger UI at <http://localhost:3000/ui>.

For a single app:

```bash
make dev-api        # starts Postgres, API only on :3000
make dev-web        # web only on :4000
```

---

## Make Commands

| Command | Description |
| --- | --- |
| `make install` | Install pnpm and Cargo dependencies |
| `make update` | Update dependencies within semver ranges |
| `make update-latest` | Update pnpm dependencies to latest stable; bump Cargo versions in `Cargo.toml` by hand |
| `make setup` | Install, copy env, start DB, migrate, seed |
| `make dev` | Start Postgres, then run API + web in parallel |
| `make dev-api` | Start Postgres, then run the API only |
| `make dev-web` | Run the web dev server only |
| `make migrate` | Apply migrations and optional readonly grants |
| `make seed` | Apply local SQL seed files |
| `make migrations` | Scaffold a migration pair (`name=create_widgets`) |
| `make contracts` | Regenerate TypeScript bindings from the Rust contracts |
| `pnpm db:stop` / `pnpm db:reset` | Stop or reset the Postgres container |
| `make test` | Rust and TypeScript unit tests |
| `make check` | Format, lint, type-check, run unit tests, and check dependency boundaries |
| `make audit` | Dependency advisories, licenses, and sources by `deny.toml`, plus `pnpm audit --prod` (needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and the network; the Security workflow runs the same) |
| `make build` | Release binaries + production web bundle |
| `make clean` | Wipe build output, dependencies, and the database volume |

Use `make help` to list targets available in this checkout, including optional native builds when present. The individual app READMEs cover their build prerequisites.

After `make update` or `make update-latest`, run `make check` to catch breaking changes. New versions do not wait before `1.0.0`; [dependency updates](./docs/dependency-updates.md) says how the wait comes back.

See [local checks](CLAUDE.md#local-checks) for Postgres and Bruno integration tests.

---

## Package Map

| Path | Package | Responsibility |
| --- | --- | --- |
| `apps/api` | `fileso-api` | axum HTTP server, composition root, OpenAPI routes and manual migration command |
| `apps/web` | `@fileso/web` | The web file manager, an Rsbuild and React SPA that the API serves ([ADR-012](./docs/adr/012-web-file-manager.md)) |
| `apps/device` | `fileso-device` | Program for a computer that offers folders to its owner's other devices |
| `apps/apk` | `fileso-apk` | [Android app](./apps/apk/README.md): the web app in a Tauri 2 shell |
| `packages/core` | `fileso-core` | Domain entities, services, ports, shared errors and types. `FileService` decides who may read and change what |
| `packages/storage` | `fileso-storage` | Files on the server's disk, confined to the shares |
| `packages/routes` | `fileso-routes` | HTTP routes for files (JSON, tus, WebDAV), served by the API and by devices |
| `packages/phone` | `fileso-phone` | Runs in the Android app: serves the files of the phone and of its connections to the page, copies in the background, shares folders ([ADR-014](./docs/adr/014-android-connections.md)) |
| `packages/remote` | `fileso-remote` | Files on SMB, SFTP, FTP and WebDAV servers |
| `packages/tunnel` | `fileso-tunnel` | The connection between a device and the server, both ends |
| `packages/database` | `fileso-database` | Postgres pool, env, migrations, seed, sqlx repositories |
| `packages/middleware` | `fileso-middleware` | CORS, the rsauth adapter ([ADR-005](./docs/adr/005-authentication-with-rsauth.md)), error handler, request id, request logger |
| `packages/logger` | `fileso-logger` | tracing subscriber (readable locally, JSON elsewhere) |
| `packages/contracts` | `fileso-contracts` + `@fileso/contracts` | Shared DTOs: OpenAPI schemas, TypeScript bindings, Zod schemas |

---

## Environment Variables

See [docs/env.md](./docs/env.md) for the full reference. `make setup` copies `apps/api/.env.sample` to `apps/api/.env.local`.

---

## Documentation

- **Architecture**: [docs/adr/001-domain-driven-design.md](./docs/adr/001-domain-driven-design.md) (layering, dependency rules, adding a domain end to end)
- **Rust backend stack**: [docs/adr/003-rust-backend-stack.md](./docs/adr/003-rust-backend-stack.md)
- **Contracts shared with the web app**: [docs/adr/004-contracts-and-type-sharing.md](./docs/adr/004-contracts-and-type-sharing.md)
- **Migrations and seed**: [docs/adr/002-database-migrations-and-seed.md](./docs/adr/002-database-migrations-and-seed.md)
- **Authentication**: [docs/adr/005-authentication-with-rsauth.md](./docs/adr/005-authentication-with-rsauth.md) (use rsauth, never hand-rolled auth)
- **File server**: [docs/adr/007-file-server.md](./docs/adr/007-file-server.md)
- **Shares**: [docs/shares.md](./docs/shares.md) (which folders, read-only or read-write, for whom)
- **Large transfers**: [docs/transfers.md](./docs/transfers.md) (how a client uploads, resumes and handles problems)
- **Dolphin and Thunar**: [docs/file-managers.md](./docs/file-managers.md) (open the shares in a desktop file manager)
- **Devices**: [docs/devices.md](./docs/devices.md) (offer folders of a computer behind a router)
- **Environment variables**: [docs/env.md](./docs/env.md)
- **Data on the server**: [docs/server-data.md](./docs/server-data.md) (every stored field, and who reads it)
- **OpenAPI / Swagger**: [docs/openapi.md](./docs/openapi.md)
- [Deploy the API container](./docs/deployment-container.md) with PostgreSQL and a reverse proxy for TLS
- **Brand**: [logo, icons and colors](./docs/brand/README.md)
- **Product**: [idea](./docs/product/idea.md), [requirements](./docs/product/requirements.md), [coverage](./docs/product/coverage.md)
- **Shared conventions** (what flows from this template to other repos, and how): [docs/template/README.md](https://github.com/atb00ker/template-rust-init/blob/main/docs/template/README.md)
- [Agent instructions](./CLAUDE.md) for local commands, hooks, path rules and the shared DotMCP working agreement

---

## License

[PolyForm Noncommercial License 1.0.0](./LICENSE). Noncommercial use, changes, and redistribution are allowed as long as the license terms and the `Required Notice` line travel with the code. Commercial use needs a separate license from the copyright holder.

The Fileso™ name and logo are trademarks of this project and are not covered by the license. See [TRADEMARKS.md](TRADEMARKS.md) before using them anywhere else.
