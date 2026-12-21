-- Uploads that are unfinished or finished recently. The bytes are in the shares: `received` counts
-- those that are safely on disk.
CREATE TABLE uploads (
  created_at      timestamptz NOT NULL DEFAULT now(),
  expires_at      timestamptz NOT NULL,
  size            bigint      NOT NULL,
  received        bigint      NOT NULL,
  id              uuid        PRIMARY KEY,
  overwrite       boolean     NOT NULL,
  finished        boolean     NOT NULL,
  -- The network address that started it, or NULL for the owner.
  address         text,
  part_share      text        NOT NULL,
  part_folder     text        NOT NULL,
  share           text        NOT NULL,
  path            text        NOT NULL,
  -- With `overwrite`: replace the file only while it has this revision.
  revision        text,
  -- Why a complete upload could not be stored.
  problem_code    text,
  problem_message text,
  CONSTRAINT uploads_received_check CHECK (received BETWEEN 0 AND size),
  CONSTRAINT uploads_problem_check CHECK ((problem_code IS NULL) = (problem_message IS NULL))
);

CREATE INDEX uploads_expires_at_idx ON uploads (expires_at);
