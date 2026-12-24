import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// --mode check แถมหน้าตัวตรวจหน้าจอ และแยกโฟลเดอร์ เกมที่ให้คนเล่นจึงไม่มีตัวตรวจปนไป
export default defineConfig(({ mode }) => ({
  // ที่อยู่แบบนับจากหน้าเว็บเอง เกมจึงอยู่ในโฟลเดอร์ย่อยของ github.io ได้ ไม่ต้องรู้ชื่อโฟลเดอร์
  base: "./",
  plugins: [react(), tailwindcss()],
  server: { port: 3900, strictPort: true, host: "127.0.0.1" },
  preview: { port: 3900, strictPort: true, host: "127.0.0.1" },
  worker: { format: "es" },
  build: {
    target: "es2023",
    chunkSizeWarningLimit: 1600,
    ...(mode === "check" && { outDir: "dist-check", rollupOptions: { input: ["index.html", "check.html"] } }),
  },
}));
