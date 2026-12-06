import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri owns the window; Vite only serves or bundles the dashboard assets.
// The fixed port must match `build.devUrl` in src-tauri/tauri.conf.json.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // Rust rebuilds are Tauri's job; watching target/ causes Vite churn.
      ignored: ["**/src-tauri/**"],
    },
  },
});
