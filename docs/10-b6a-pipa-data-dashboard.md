# 10 — B6a: Pipa Data Live ke Dashboard (React ⇄ REST ⇄ MySQL)

> Status: **kode siap 2026-09-27** · menunggu uji jalan di laptop.
> Keputusan bersama sebelum kode ditulis: auto-refresh **poll tiap 10 dtk +
> tombol refresh manual**; detail rekaman lewat **panel modal + grafik**.

---

## 1. Apa yang berubah (delta, bukan dashboard baru)

Dashboard mock (Tailwind + Recharts) DIPERTAHANKAN desainnya. B6a hanya
"menyambung pipa": halaman **Data Library** yang dulu membaca
`mockSessions.js` kini membaca **MySQL sungguhan** lewat REST backend.

```
Browser (React)                Backend Rust :8080             MySQL
 LibraryPage ── usePoll ──►  /api/measurements ──────────►  tabel v2.1
 MeasurementTable (tabel)   /api/measurements/{n}/samples   (BARU: JSON)
 MeasurementModal (modal)   /api/predictions
 unduhan langsung           /api/measurements/{n}.csv · …/report.pdf
```

Halaman **Dashboard** (deteksi, kartu sensor) MASIH dummy — itu B6b/B6c;
satu halaman live dulu, terbukti, baru halaman lain menyusul.

## 2. Mengikuti fiksasi: halaman Sampling DICABUT

Pengumpulan data latih = wilayah alat Kelas A; dashboard Kelas C tidak
menyediakan halaman Sampling. Dihapus: `pages/SamplingPage.jsx`,
`components/sampling/*`, `SessionTable.jsx`, `mockSessions.js` — navigasi
kini: Dashboard + Data Library saja.

## 3. File baru/berubah

| File | Peran |
|---|---|
| `backend/src/api.rs` | + `GET /api/measurements/{n}/samples` (JSON) — kembaran varian `.csv`, khusus bahan grafik |
| `backend/src/db.rs` | `SampleCsvRow` kini `Serialize` (bisa jadi JSON) |
| `dashboard/vite.config.js` | + proxy `/api` → `http://localhost:8080` (frontend cukup `fetch("/api/…")`, bebas drama CORS; di produksi path relatif yang sama tetap benar) |
| `dashboard/src/data/api.js` | **BARU** — satu pintu `api.*` + hook `usePoll(fetch, ms)`: fetch saat tampil, ulang tiap interval, `refresh()` manual, `lastFetch` untuk cap waktu. Komponen tidak pernah fetch langsung (mudah dirawat) |
| `dashboard/src/pages/LibraryPage.jsx` | ditulis ulang → LIVE: poll measurements + predictions tiap 10 dtk, subtitle menampilkan jam update, banner error tidak mengosongkan data lama |
| `dashboard/src/components/library/MeasurementTable.jsx` | **BARU** — tabel rekaman asli: status (active berdenyut), **badge Kualitas OK/DEGRADED** (dari bendera `warmed_up`/`features_in_range` kontrak v2.1), tombol Detail/CSV/PDF |
| `dashboard/src/components/library/MeasurementModal.jsx` | **BARU** — modal detail: grid metadata, **grafik 8 kanal (volt)** dari endpoint samples, tabel prediksi dengan tanda DEGRADED, unduhan CSV §17.4 & PDF dari backend |
| `SensorLineChart.jsx` | + prop `yDomain`/`unit` (mock lama skala ADC 0–4095; data asli **volt** → modal kirim `yDomain=[0,"auto"]`) |
| `App.jsx`, `Sidebar.jsx` | cabut halaman Sampling |

Prinsip yang dijaga: **server yang menulis data, server pula yang menerbitkan
dokumen** — unduhan CSV/PDF tidak lagi dirangkai di browser, melainkan link
langsung ke endpoint backend (satu sumber kebenaran format).

## 4. Menjalankan (laptop)

Prasyarat menyala: Mosquitto, MySQL, backend (`cd backend; cargo run`),
publisher (`cd simulator; node publisher.js` — biarkan mode kontinu).

```powershell
cd C:\Users\Lenovo\e-nose-kopi\dashboard
npm install       # sekali (atau: npm ci)
npm run dev       # Vite dev server → buka alamat yang tercetak (biasanya http://localhost:5173)
```

Buka menu **Data Library**.

## 5. Bukti lulus B6a (cek berurutan)

1. Tabel terisi rekaman ASLI dari MySQL (`DAQ03_B27_C08_…`, status `done`),
   subtitle berdetak tiap 10 dtk ("diperbarui HH:MM:SS").
2. Jalankan publisher sesi baru → **baris muncul sendiri** tanpa refresh
   halaman (bukti polling bekerja); status `active` berdenyut selama rekam.
3. Klik **Detail** → modal: metadata lengkap, grafik kurva volt (pilih chip
   sensor), prediksi + `OK`/`DEGRADED`.
4. Tombol **CSV mentah (§17.4)** → header 21 kolom persis; **Laporan PDF** →
   sama dengan yang diuji B4b/B5.
5. Sesi ke-3 publisher (yang sengaja degraded) → badge **DEGRADED** merah di
   tabel & modal.
6. Matikan backend sesaat → subtitle menampilkan error tapi data lama tetap
   tampil (dashboard tidak "pingsan kosong"); nyalakan lagi → pulih sendiri.
7. Buka `http://localhost:5173/api/health` di browser → JSON `{"status":"ok"}`
   (membuktikan proxy Vite bekerja; ini sudut yang paling sering salah).

## 6. Verifikasi yang sudah dilakukan di sandbox

- `cargo test` → 5/5 hijau (endpoint baru ikut terkompilasi).
- `npm run build` → sukses (2443 modul; output 573 kB — wajar React+Recharts).
- `oxlint` → 0 error.

## 7. Belum dikerjakan (B6b/B6c, sadar ditunda)

- Halaman **Dashboard**: panel deteksi & kartu sensor masih mock → disambung
  ke `/api/predictions` + `/api/devices` (status armada online/LWT).
- Indikator koneksi backend di Header (dari `/api/health`).
- Auto-scroll/animasi halus; code-splitting bundle (peringatan 573 kB di
  atas). Belum perlu — YAGNI.
