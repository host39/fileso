#!/usr/bin/env node
// Writes a gzip and a Brotli copy next to every compressible file of the web bundle. The server
// sends them as they are (`apps/api/src/routes/web.rs`). The image build runs this.
//
//   node scripts/compress-web.mjs apps/web/dist

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { extname, join } from "node:path";
import { brotliCompressSync, gzipSync } from "node:zlib";

const COMPRESSIBLE = new Set([".css", ".html", ".js", ".json", ".svg", ".webmanifest"]);
const MIN_BYTES = 1024;

const folder = process.argv[2];
if (!folder) {
  console.error("usage: node scripts/compress-web.mjs <folder>");
  process.exit(2);
}

for (const entry of readdirSync(folder, { recursive: true, withFileTypes: true })) {
  if (!entry.isFile() || !COMPRESSIBLE.has(extname(entry.name))) continue;
  const path = join(entry.parentPath, entry.name);
  const bytes = readFileSync(path);
  if (bytes.length < MIN_BYTES) continue;
  writeFileSync(`${path}.gz`, gzipSync(bytes, { level: 9 }));
  writeFileSync(`${path}.br`, brotliCompressSync(bytes));
}
