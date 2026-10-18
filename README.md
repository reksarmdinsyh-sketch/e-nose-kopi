# E-Nose Kopi — Cloud Kelas C (Kelompok 7)

Sistem klasifikasi aroma kopi berbasis electronic nose — bagian **cloud** milik
Kelas C: backend Rust (MQTT ingest + REST API + pembuat laporan PDF), dashboard
React, dan simulator publisher kontrak v2.1.

## Peta repo
| Folder | Isi |
|---|---|
| `backend/` | Rust: `mqtt_ingest` (mosquitto → MySQL), `api` (axum, termasuk `/api/verify`, OTA B8, B9), `report` (PDF tema kopi), `ota`, `db`, `models`, `config`. SQL migrasi di `backend/sql/` |
| `dashboard/` | Vite + React + Tailwind v4 (tema "espresso→cream", token di `src/index.css`), polling REST dari `src/data/api.js` |
| `simulator/` | Publisher Node.js kontrak v2.1 (start/samples/inference/stop) |
| `docs/` | 13 catatan per-tahap pengerjaan (desain, kontrak data, panduan OTA, deploy Azure) |
| `demo-pdf/` | Contoh hasil laporan PDF (prefix hasil OK & DEGRADED) |
| `deploy/` | Cuplikan konfigurasi deploy (contoh `mosquitto-enose.conf`) |

## Jalan cepat
- Backend: `cd backend && cp .env.example .env && cargo run`
- Dashboard: `cd dashboard && npm install && npm run dev`
- Sim: `cd simulator && npm install && MQTT_HOST=… node publisher.js`

## Catatan keamanan
Repo ini **sengaja tidak menyimpan kredensial** — semua rahasia dibaca dari
environment (lihat `backend/.env.example`). Akun MQTT 18 kelompok disebarkan
lewat jalur privat, bukan lewat GitHub.
