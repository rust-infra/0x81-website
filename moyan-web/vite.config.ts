import path from "path"
const __dirname = import.meta.dirname
import react from "@vitejs/plugin-react"
import { defineConfig } from "vite"

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  server: {
    port: 5000,
    proxy: {
      "/api/v1": {
        target: process.env.VITE_MICRO_PROXY || "http://127.0.0.1:8080",
        changeOrigin: true,
      },
      "/api/auth": {
        target: process.env.VITE_AUTH_PROXY || "http://127.0.0.1:4329",
        changeOrigin: true,
      },
    },
  },
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  build: {
    outDir: path.resolve(__dirname, "dist"),
    emptyOutDir: true,
  },
});
