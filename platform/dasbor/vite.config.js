import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'

// Konfigurasi Vite:
// - react()        : dukungan JSX/React
// - tailwindcss()  : Tailwind v4 langsung sebagai plugin Vite (tanpa file config terpisah)
// - server.host    : agar bisa diakses dari jaringan lokal / preview (berguna saat demo)
// - server.proxy   : (B6) semua permintaan /api/* dari browser DITERUSKAN ke
//   backend Rust di :8080. Frontend cukup fetch("/api/...") tanpa peduli
//   backend ada di port berapa — dan tanpa drama CORS saat develop.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    host: true,
    allowedHosts: true,
    proxy: {
      "/api": {
        target: "http://localhost:8080",
        changeOrigin: true,
      },
    },
  },
})
