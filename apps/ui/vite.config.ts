import { defineConfig } from "vite";
export default defineConfig({
  build: {
    chunkSizeWarningLimit: 850,
    assetsInlineLimit: 1_000_000,
    modulePreload: false,
    target: "es2022",
  },
});
