-- Devices the owner registered. What they share is configured on the device and never stored here.
CREATE TABLE devices (
  created_at timestamptz NOT NULL,
  -- When it last connected or disconnected.
  seen_at    timestamptz,
  id         uuid        PRIMARY KEY,
  name       text        NOT NULL,
  kind       text        NOT NULL,
  -- SHA-256 of the secret the device connects with.
  key_digest bytea       NOT NULL UNIQUE,
  CONSTRAINT devices_kind_check CHECK (kind IN ('desktop', 'laptop', 'phone', 'server')),
  CONSTRAINT devices_key_digest_check CHECK (octet_length(key_digest) = 32)
);
