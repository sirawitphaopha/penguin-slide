import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: { port: 3900, strictPort: true, host: "127.0.0.1" },
  preview: { port: 3900, strictPort: true, host: "127.0.0.1" },
  worker: { format: "es" },
  build: { target: "es2023", chunkSizeWarningLimit: 1600 },
});
