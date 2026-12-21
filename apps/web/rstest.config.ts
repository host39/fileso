import path from "node:path";
import { defineConfig } from "@rstest/core";

export default defineConfig({
  include: ["test/**/*.test.ts"],
  resolve: {
    alias: { "@web": path.join(import.meta.dirname, "src") },
  },
});
