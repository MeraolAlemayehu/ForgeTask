import { defineConfig } from "vite";

// Plain HTML/CSS/JS served from ./src; the production build lands in ./dist, which Tauri embeds.
export default defineConfig({
  root: "src",
  base: "./",
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: "127.0.0.1" },
  build: {
    outDir: "../dist",
    emptyOutDir: true,
    target: "es2021",
    sourcemap: false,
  },
});
