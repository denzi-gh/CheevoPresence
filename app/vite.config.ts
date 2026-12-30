import { defineConfig } from "vitest/config";

export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    target: ["chrome111", "safari16.4"],
    // The CSP blocks data: URLs.
    assetsInlineLimit: 0,
    rolldownOptions: { input: ["index.html", "overlay.html"] },
  },
  test: {
    environment: "jsdom",
    include: ["tests/**/*.test.ts"],
  },
});
