# 07 — B4b: REST API + Export CSV (§17) + Laporan PDF (panduan menjalankan)

Backend sekarang punya **dua pintu**:
- **Pintu masuk** (sudah teruji B3/B4a): MQTT → MySQL
- **Pintu keluar** (BARU): REST API → JSON / CSV / PDF untuk dashboard,
  Kelas A, dan Edge Impulse mereka

> Istilah: **REST API** = "meja layanan" backend yang bisa dipanggil lewat URL
> biasa di browser. Kamu ketik alamat, backend menjawab data (JSON = format
> teks terstruktur; CSV = tabel; PDF = laporan siap unduh).

Status kode: **sudah di-compile & 4 unit test LULUS di sandbox** (header CSV
dijaga persis 21 kolom §17.4; PDF diuji valid). Ingat koreksi kecil: header
§17.4 itu **21 kolom**, bukan 22 (dok 05 sudah direvisi).

## File yang berubah/baru (salin dari zip → folder `backend`)
- `Cargo.toml` — 3 dependensi baru: axum (web server), tower-http (CORS),
  printpdf (membuat PDF tanpa program luar)
- `src/api.rs` (BARU), `src/report.rs` (BARU)
- `src/main.rs`, `src/config.rs`, `src/db.rs` (diperbarui)
- `.env.example` (tambah `API_ADDR`; **.env-mu tidak perlu diubah** — default
  `127.0.0.1:8080` otomatis dipakai)

Salin mudahnya (PowerShell):
```powershell
cd "C:\Users\Lenovo\Downloads\e-nose-kopi (NOMOR)\e-nose-kopi\backend"
copy .\Cargo.toml,.\.env.example "C:\Users\Lenovo\e-nose-kopi\backend\"
copy .\src\*.rs "C:\Users\Lenovo\e-nose-kopi\backend\src\"
```

## Langkah 1 — nyalakan backend
VSCode folder `C:\Users\Lenovo\e-nose-kopi\backend` → `cargo run`.
> Kompilasi pertama akan unduh & membangun banyak pustaka baru (axum, printpdf…)
> — bisa 2–5 menit, NORMAL. Berikutnya cepat lagi.

Log sukses sekarang **empat baris**:
```
backend E-Nose Kopi menyala — broker 127.0.0.1:1883
MySQL tersambung ✔
REST API mendengarkan di http://127.0.0.1:8080 ✔   ← BARU
subscribe enose/# ✔ — menunggu pesan…
```
Biarkan terminal hidup. Backend lama Ctrl+C dulu bila masih menyala.

## Langkah 2 — uji lewat BROWSER (tidak butuh alat tambahan)
Buka tab baru satu per satu (data uji B4a kemarin sudah menunggu):

| Alamat | Yang diharapkan |
|---|---|
| `http://127.0.0.1:8080/api/health` | `{"status":"ok", …}` |
| `http://127.0.0.1:8080/api/devices` | JSON berisi `DAQ03` |
| `http://127.0.0.1:8080/api/measurements` | JSON daftar 1 rekaman |
| `http://127.0.0.1:8080/api/measurements/DAQ03_B02_C07_A04_M04` | JSON detail (metadata lengkap) |
| `http://127.0.0.1:8080/api/measurements/DAQ03_B02_C07_A04_M04.csv` | **mengunduh CSV** — buka di Notepad/Excel: baris pertama HARUS persis `t_s,timestamp,mq3_raw,…,dht_age_s` (21 kolom), 4 baris data, kolom `mq3_v` ≈ `0.0300` |
| `http://127.0.0.1:8080/api/report/metadata.csv` | mengunduh **`measurement_metadata.csv`** — metadata induk §17.3 |
| `http://127.0.0.1:8080/api/measurements/DAQ03_B02_C07_A04_M04/report.pdf` | **mengunduh PDF laporan** — buka: metadata + statistik sensor + tabel prediksi |
| `http://127.0.0.1:8080/api/predictions` | JSON 1 prediksi Arabica 0.943 |
| `http://127.0.0.1:8080/api/measurements/GAIB_X.csv` | 404 sopan (uji penanganan salah nama) |

## Kriteria lulus B4b
- [ ] Log `REST API mendengarkan …` muncul
- [ ] `/api/health` → ok
- [ ] CSV rekaman: terunduh, header 21 kolom benar, 4 baris data benar
- [ ] `metadata.csv`: 1 baris `DAQ03_B02_C07_A04_M04`
- [ ] PDF: terbuka, tiga bagian terlihat (metadata, statistik, prediksi)
- [ ] Nama gaib → 404 (bukan crash)
- [ ] MQTT tetap hidup: kirim ulang pesan samples via MQTTX → log `+0 baris`

Setelah lulus → **B5** (publisher dummy: banjir data palsu multi-DAQ untuk
menguji dashboard & reliabilitas T-16) → **B6** (dashboard sambung REST) →
lalu **B7: deploy ke Azure** (broker user/pass + TLS, backend sebagai layanan).
Export CSV/PDF inilah yang akan dipakai Kelas A untuk paket dataset &
Edge Impulse (proyek EI dibuat oleh mereka; kita cukup menyediakan format yang
persis).
