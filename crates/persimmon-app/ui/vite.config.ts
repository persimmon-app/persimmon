// SPDX-License-Identifier: GPL-3.0-or-later
import { defineConfig } from "vitest/config";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { bundledPackages } from "./scripts/bundled";

// Tauri serves the built files; in development it loads this dev server.
export default defineConfig(({ mode }) => ({
  // bundledPackages lists what the licence list must cover (packaging/licences.sh).
  plugins: [svelte(), bundledPackages()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  // assetsInlineLimit 0: no font or image is inlined as a data: URL, which
  // the production CSP (font-src 'self') would block.
  build: {
    target: "safari17", outDir: "dist", emptyOutDir: true, assetsInlineLimit: 0,
    // Four windows, four pages: the queue, the drop window, Settings, the wheel.
    rollupOptions: { input: { main: "index.html", drop: "drop.html", settings: "settings.html", wheel: "wheel.html" } },
  },
  // Svelte 5 components need its browser build under Vitest.
  resolve: mode === "test" ? { conditions: ["browser"] } : undefined,
  test: { environment: "jsdom", include: ["src/**/*.test.ts", "scripts/**/*.test.ts"], setupFiles: ["src/test-setup.ts"],
    // tokens.test.ts reads tokens.css as text; Vitest empties CSS it is not told to keep.
    css: { include: [/tokens\.css/] } },
}));
