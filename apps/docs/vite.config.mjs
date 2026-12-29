import { existsSync, readFileSync } from "node:fs";
import { reactRouter } from "@react-router/dev/vite";
import { responsiveImage } from "@responsive-image/vite-plugin";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import devtoolsJson from "vite-plugin-devtools-json";
import env from "vite-plugin-env-compatible";
import pageReload from "vite-plugin-page-reload";
import { homepageReactCompiler } from "./vite-react-compiler.mjs";

// Synced before deployment; bake the exact same-origin catalog into the server build.
const manifest = new URL(
  "./public/playground-bundles/versions.json",
  import.meta.url,
);
const deployedPlaygroundVersions = existsSync(manifest)
  ? readFileSync(manifest, "utf8")
  : "[]";

const excludedFiles = ["lib/**", "**/*.res", "**/*.resi"];

export default defineConfig({
  envDir: "../..",
  // Some older browser-targeted dependencies, notably docson, still reference
  // Node's `global` identifier. Rewrite it to the standards-based browser global.
  define: {
    global: "globalThis",
    __PLAYGROUND_VERSIONS__: deployedPlaygroundVersions,
  },
  plugins: [
    responsiveImage(),
    tailwindcss(),
    reactRouter(),
    react({
      include: ["**/*.mjs"],
      exclude: excludedFiles,
    }),
    homepageReactCompiler(),
    // this is to make it so babel doesn't break when trying to acess process.env in the client
    env({ prefix: "PUBLIC_" }),
    // adds dev scripts for browser devtools
    devtoolsJson(),
    // This plugin enables hot-reloading for server-side rendered pages
    // this is needed to allow for reloads when MDX files are changed
    pageReload(["./markdown-pages/**/*.mdx"]),
  ],
  server: {
    watch: {
      ignored: excludedFiles,
    },
  },
  build: {
    // Having these on helps with local development
    sourcemap: process.env.NODE_ENV !== "production",
  },
  css: {
    transformer: "lightningcss",
  },
  optimizeDeps: {
    exclude: ["node_modules/.vite/deps/*.js"],
  },
  assetsInclude: ["**/resources.json"],
  legacy: {
    inconsistentCjsInterop: true,
  },
});
