import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";
import { pluginPwa } from "#pwa";

export default defineConfig({
  plugins: [pluginReact(), pluginPwa({ serverPaths: ["/api", "/health", "/.well-known", "/dav"] })],
  html: {
    title: "Fileso",
    meta: {
      "theme-color-light": {
        name: "theme-color",
        content: "#f6f8fc",
        media: "(prefers-color-scheme: light)",
      },
      "theme-color-dark": {
        name: "theme-color",
        content: "#131417",
        media: "(prefers-color-scheme: dark)",
      },
    },
    tags: [{ tag: "link", attrs: { rel: "manifest", href: "/manifest.webmanifest" } }],
    favicon: "./src/assets/images/favicon.svg",
    appIcon: {
      icons: [{ src: "./src/assets/images/apple-touch-icon-180.png", size: 180 }],
    },
  },
  output: {
    // The server's content security policy takes fonts only as files.
    dataUriLimit: { font: 0 },
  },
  server: {
    port: 4000,
    proxy: {
      "/api": process.env.API_PROXY_TARGET || "http://localhost:3000",
    },
  },
  resolve: {
    alias: {
      "@web": path.join(import.meta.dirname, "src"),
      "@contracts": path.join(import.meta.dirname, "../../packages/contracts/ts"),
    },
  },
});
