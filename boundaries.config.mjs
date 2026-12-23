// Dependency boundaries between workspace crates, checked by `pnpm boundaries`
// (scripts/boundaries.mjs). Cargo already limits a crate to what its Cargo.toml lists; these
// rules stop the wrong entries from being added there.
//
// `from` is a crate name; `to` lists crates it must not depend on directly (normal or build
// dependencies; dev-dependencies are only compiled for tests and are not checked).
// `only` lists everything a crate may depend on, so a new dependency fails until it is approved.

/** @type {{ forbidden: { name: string, severity: "error" | "warn", comment: string, from: string, to?: string[], only?: string[] }[] }} */
export default {
  forbidden: [
    {
      name: "core-approved-only",
      severity: "error",
      comment:
        "packages/core may depend on these crates only. Put IO, frameworks and SDKs behind a port in an adapter crate; only the owner approves a new one (DotMCP domain-driven-design skill)",
      from: "fileso-core",
      only: [
        "async-trait",
        "bytes",
        "futures-core",
        "getrandom",
        "ipnet",
        "serde_json",
        "sha2",
        "thiserror",
        "tokio",
        "uuid",
      ],
    },
    {
      name: "core-no-infrastructure",
      severity: "error",
      comment:
        "packages/core must not depend on database, apps, contracts, or HTTP/database/logging implementations",
      from: "fileso-core",
      to: [
        "fileso-api",
        "fileso-contracts",
        "fileso-database",
        "fileso-logger",
        "fileso-middleware",
        "fileso-storage",
        "axum",
        "cap-std",
        "hyper",
        "rsauth",
        "sqlx",
        "tower",
        "tower-http",
        "tracing-subscriber",
        "utoipa",
      ],
    },
    {
      name: "storage-no-apps",
      severity: "error",
      comment: "packages/storage only reads and writes files: no HTTP, database or accounts",
      from: "fileso-storage",
      to: [
        "fileso-api",
        "fileso-contracts",
        "fileso-database",
        "fileso-middleware",
        "axum",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "routes-no-accounts",
      severity: "error",
      comment: "packages/routes also runs on devices, which have no database and no accounts",
      from: "fileso-routes",
      to: ["fileso-api", "fileso-database", "fileso-storage", "rsauth", "sqlx"],
    },
    {
      name: "phone-no-accounts",
      severity: "error",
      comment: "packages/phone runs inside the app, which has no database and no accounts",
      from: "fileso-phone",
      to: ["fileso-api", "fileso-database", "rsauth", "sqlx"],
    },
    {
      name: "remote-no-apps",
      severity: "error",
      comment: "packages/remote only reads and writes files on other machines",
      from: "fileso-remote",
      to: [
        "fileso-api",
        "fileso-contracts",
        "fileso-database",
        "fileso-middleware",
        "fileso-storage",
        "axum",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "tunnel-no-accounts",
      severity: "error",
      comment: "packages/tunnel only connects a device and the server",
      from: "fileso-tunnel",
      to: ["fileso-api", "fileso-database", "fileso-storage", "rsauth", "sqlx"],
    },
    {
      name: "database-no-apps",
      severity: "error",
      comment: "packages/database must not depend on apps or HTTP crates",
      from: "fileso-database",
      to: ["fileso-api", "fileso-middleware", "axum", "tower-http", "utoipa"],
    },
    {
      name: "middleware-no-database",
      severity: "error",
      comment: "packages/middleware must not depend on packages/database",
      from: "fileso-middleware",
      to: ["fileso-database", "sqlx"],
    },
    {
      name: "logger-no-database",
      severity: "error",
      comment: "packages/logger must not depend on packages/database",
      from: "fileso-logger",
      to: ["fileso-database", "sqlx"],
    },
    {
      name: "contracts-no-infrastructure",
      severity: "error",
      comment: "packages/contracts must stay transport-agnostic (no database, apps, axum, or sqlx)",
      from: "fileso-contracts",
      to: ["fileso-api", "fileso-database", "axum", "sqlx"],
    },
  ],
};
