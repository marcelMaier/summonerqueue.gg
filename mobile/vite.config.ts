import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    port: 5173,
    host: true,
    proxy: {
      "/ws": {
        target: "ws://127.0.0.1:7420",
        ws: true,
      },
      "/api": {
        target: "http://127.0.0.1:7420",
      },
    },
  },
});
