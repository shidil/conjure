import { defineConfig } from "vite";

// frontendDist in app-tauri/tauri.conf.json points at ../ui/dist
export default defineConfig({
  root: ".",
  build: {
    outDir: "dist",
    emptyOutDir: true,
    target: "es2022",
    sourcemap: false,
    // Two entry points: the overlay (index.html, default window) and the
    // first-run onboarding dialog (onboarding.html, the `onboarding` window).
    // Paths are relative to `root`; no node:path needed (UI has no @types/node).
    rollupOptions: {
      input: {
        main: "index.html",
        onboarding: "onboarding.html",
        settings: "settings.html",
      },
    },
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
});
