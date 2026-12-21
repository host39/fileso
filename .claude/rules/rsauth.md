---
paths:
  - "packages/middleware/src/auth.rs"
  - "**/*auth*"
  - "**/*session*"
  - "**/*password*"
---

# RSAuth Integration

For account features, follow [DotMCP security](https://github.com/atb00ker/dotmcp/blob/main/development/rules/SECURITY.md) and the [RSAuth integration guide](https://github.com/atb00ker/rsauth/blob/main/docs/integration.md).

[ADR-005](../../docs/adr/005-authentication-with-rsauth.md) describes the integration boundary, and [ADR-007](../../docs/adr/007-file-server.md) who reaches files. RSAuth's router serves `/api/auth` and `/api/admin`. File routes sit behind the `gate` in `packages/middleware/src/auth.rs`, the only module outside the composition root that names RSAuth. Core knows a `Caller`, never an account. Reference `auth.users (id)` for account relationships.
