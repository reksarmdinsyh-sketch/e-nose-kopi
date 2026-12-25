# Platform IoT5 — Kelas 5C (cloud, OTA, pelaporan)

Repositori Kelas 5C untuk *Panduan Penugasan Kolaboratif Teknologi IoT 5A & 5C*
(Semester Ganjil 2026/2027). Isinya: penerimaan data MQTT dengan validasi skema
dan surat mati, basis data, dasbor D1–D6, server OTA berbasis MQTT, statistik,
dan laporan PDF otomatis dengan gnuplot + LaTeX.

> Proyek sebelumnya (*E-Nose Kopi*, skema penugasan lama) dibekukan pada tag git
> `skema-lama-enose-kopi`. Cabang ini menyesuaikan seluruh sisi 5C dengan panduan
> baru. Perbedaannya dijelaskan di `dok/catatan_migrasi.md`.

**Laporan akhir**

| Laporan | Berkas |
|---|---|
| Laporan gabungan 5A–5C | [`dok/Laporan_Gabungan_IoT_7A_17C.pdf`](dok/Laporan_Gabungan_IoT_7A_17C.pdf) |
| Laporan platform 5C | [`dok/laporan.pdf`](dok/laporan.pdf) (sumber: `dok/laporan.tex`) |

---

## 1. Identitas kelompok

| Butir | Isi |
|---|---|
| Kelas / kelompok | 5C / Kelompok 7 |
| Pasangan 5A | Kelompok 7 (perwakilan kontrak: Yusuf); firmware ESP-IDF, tugas P1 (D1, 12 kelas) |
| Tenant / perangkat | `kel-07` / `g07-b01` (device 1), disepakati 5A dan dibekukan 15 Des 2026 (I1) |
| Anggota dan pembagian kerja **yang sebenarnya** | Reksa Putra Armediansyah (2042241126) — server/deploy, broker, ingestion, basis data, server OTA, integrasi dengan 5A; Faris Ahmad Holili (2042241028) — dasbor, statistik, laporan otomatis, laporan LaTeX |

## 2. Perintah tunggal

```bash
# Platform (ingestion + server OTA + REST + dasbor)
cd platform && cargo build --release && ./target/release/iot5-platform

# Dasbor (dibangun sekali, disajikan platform dari dasbor/dist)
cd platform/dasbor && npm ci && npm run build

# Rantai laporan PDF otomatis (periode = parameter)
cd laporan_otomatis && DATABASE_URL=mysql://... ./jalankan.sh 2027-01-15 2027-01-22

# Laporan RESMI (I5): dua jalan + hash (T-REP-02), hitungan manual (T-STA-02),
# salin nilai/gambar ke dok/ dan kompilasi dok/laporan.pdf
cd laporan_otomatis && DATABASE_URL=mysql://... ./laporan_resmi.sh 2026-12-16T08:00:00Z 2026-12-16T12:00:00Z

# Arsip penyerahan + pemindaian rahasia
./deploy/buat_arsip.sh M4
```

Sesi integrasi dengan papan 5A (I1–I6), satu perintah per uji: `dok/panduan_integrasi.md`.

Penyiapan pertama: lihat `dok/panduan_deploy.md` (basis data, broker + ACL + TLS,
systemd).

## 3. Daftar versi

| Komponen | Versi | Sumber |
|---|---|---|
| Rust / crate | lihat `platform/Cargo.lock` (rumqttc 0.24, sqlx 0.8, axum 0.8, jsonschema 0.65) | lock |
| Node / dasbor | lihat `platform/dasbor/package-lock.json` (React 19, Vite 8, Recharts 3) | lock |
| Python laporan | Python 3.12+, numpy, scipy, pymysql, paho-mqtt 2.x | `laporan_otomatis/requirements.txt` |
| Basis data | MySQL 9.7.4 (layanan MySQL Railway) | `SELECT VERSION()` |
| Broker | Mosquitto 2.0.21 (Debian trixie, kontainer Railway) | `mosquitto -h` |
| gnuplot | gnuplot 6.0 patchlevel 2 (dicatat otomatis di halaman metadata laporan) | `gnuplot --version` |
| Distribusi TeX | pdfTeX 1.40.26, TeX Live 2025/Debian (dicatat otomatis) | `pdflatex --version` |

## 4. Peta berkas keluaran → angka di laporan

| Tabel/gambar di laporan | Berkas sumber |
|---|---|
| Kesehatan penerimaan, laju penolakan | `laporan_otomatis/query/01–03*.sql` → `dat/kueri_*.tsv` → `hasil/stat.json` → `nilai.tex` |
| Ketersediaan perangkat | `query/04_kejadian_online.sql` → `dat/ketersediaan.dat` |
| Sebaran hasil inferensi | `query/05–06*.sql` → `dat/sebaran_*.dat` |
| Kelatenan (median, p95, maks, CDF) | `query/07_latensi.sql` → `dat/latensi_cdf.dat` |
| Kampanye OTA + diagram waktu | `query/08–09*.sql` → `dat/ota_timeline.dat` |
| Uji pembandingan antarperangkat | `hasil/stat.json` → kunci `pembandingan.uji` |
| Bukti deduplikasi (T-MQTT-04) | `hasil/bukti_dedup.log` |
| Contoh surat mati (T-ING-01..05) | `hasil/surat_mati_contoh.csv`, `hasil/uji_penolakan.log` |
| Registri firmware dan riwayat kampanye | `hasil/registri_firmware.csv` |

Setiap gambar menyebut berkas `.dat` dan `.gp`-nya di keterangan gambar.
Hash kueri dicatat di `dat/kueri_manifes.json`.

## 5. Butir yang belum selesai (status terbuka)

Selesai:
- [x] Kontrak MQTT/OTA **v1.0 dibekukan 15 Des 2026** bersama 5A (berita acara I1). Pembekuan terlambat dari
      urutan M2 karena panduan diterima ketika implementasi platform sudah berjalan (catatan §14.3, laporan Bab 4).
- [x] Platform di VM Azure (port 8081, layanan `iot5-platform`) sejak 8 Des 2026; bukti uji server `hasil/server_20261208/`, `hasil/server_20261215/`.
- [x] Papan 5A `g07-b01` tersambung, muatan `synthetic: false` tersimpan (1.372 pesan yang sempat ditolak karena pola `label` diproses ulang).
- [x] I3 (OTA 0.1.0 → 1.1.0) dan I4 (1.2.0-failtest → rollback ke 1.1.0) LULUS 15 Des — berita acara I3, I4.
- [x] T-DB-01, T-DB-03, T-OTS-01..03 LULUS.
- [x] TLS: disepakati dengan 5A **tidak dipakai di v1.0** (keterbatasan, kontrak OTA §9).

Terbuka (tenggat 18 Des 2026):
- [x] **VM Azure mati sejak 17 Des** (langganan *Azure for Students* dinonaktifkan, kredit habis). Platform dipindah ke
      **Railway**: dasbor https://e-nose-kopi-production.up.railway.app, broker `caboose.proxy.rlwy.net:13537`
      (`dok/panduan_railway.md`, `deploy/railway/`). Cadangan tanpa Railway: laptop WSL (`dok/panduan_wsl.md`). Bukti I3/I4 asli tertahan
      di disk VM; transkrip: `hasil/server_20261215/transkrip_I3_I4.txt`. Amandemen alamat broker A1 menunggu persetujuan 5A.
- [x] **Unduh laporan dari dasbor** (25 Des): tab **Laporan** membangkitkan PDF laporan otomatis untuk periode pilihan
      lewat `GET /api/laporan.pdf?awal=<UTC>&akhir=<UTC>` (rantai `laporan_otomatis/jalankan.sh` yang sama, di direktori
      sementara; terbuka tanpa token karena hanya membaca; satu laporan per waktu, maks. 31 hari). Dasbor memilih per hari (WIB); tersedia tombol
      unduh untuk tiap hari uji OTA. Kode: `platform/src/laporan.rs`, `platform/dasbor/src/pages/LaporanPage.jsx`.
- [x] **I2** LULUS 17 Des (1.860/1.860 inference, 31/31 health, 0 msg_id hilang) — `kontrak/berita_acara_integrasi_I2_20261217.md`.
- [x] **I5** LULUS 17 Des dan final 19 Des (periode 17 Des 15:00 – 19 Des 16:00 UTC; T-REP-02 identik `e1c15bb7…`, T-STA-02 28/28).
- [x] **I6** LULUS 19 Des — `kontrak/berita_acara_integrasi_I6_20261219.md`.
- [x] **T-OTA-02/03/05/06/07** LULUS 19 Des — `kontrak/berita_acara_uji_ota_20261219.md`; amandemen A2 kontrak OTA.
- [x] Tangkapan dasbor D1–D6 (`dok/tangkapan_dasbor/`, 17 Des selama I2) — T-DSH-02 LULUS, T-DSH-01/03 sebagian.
- [x] Bukti server Railway dikumpulkan ke repo (17 dan 19 Des): registri, penghitung, kampanye OTA, log OTA, rekaman I2/I6, laporan resmi, uji ACL.
- [x] Nama anggota dan pembagian kerja. [ ] Tanda tangan basah/digital di laporan dan berita acara.
- [x] Sandi MQTT `g07-b01` diganti 17 Des saat pindah ke Railway (sandi lama sempat terlihat di tangkapan layar terminal 15 Des, tidak masuk repo).
- [ ] Konfirmasi 5A: token ThingsBoard di repo lama mereka sudah dicabut.

## 6. Pernyataan bertanda [PERLU VERIFIKASI]

| Pernyataan | Mengapa belum dapat diverifikasi |
|---|---|
| Rollback ketika firmware baru gagal boot (T-OTA-05) bekerja di papan 5A | TERVERIFIKASI 19 Des (`ota-20261219-06`, `boot_gagal_watchdog`) |
| Kinerja kueri pada volume data nyata jangka panjang | T-DB-03 diuji dengan 200.000 baris sintetis; data nyata baru beberapa ribu baris |

Sudah terverifikasi (dulu bertanda): potongan 2048 B muat di penyangga MQTT papan (I3: 595/595 potongan);
ACL `%u` berlaku di server (`deploy/mosquitto/uji_acl.sh`, 4/4); laju OTA diturunkan ke 6 potongan/s setelah
I3 karena papan mengakui ±7–8/s (I4: 595 kiriman, 1 putaran).

## 7. Pernyataan kredensial

Arsip ini tidak memuat kata sandi, token, maupun kunci privat. Konfigurasi rahasia
dibaca dari variabel lingkungan; contohnya ada di `platform/.env.contoh` dengan
nilai kosong.

**Kejadian yang wajib dicatat (Bagian 17.1):** repositori ini publik, dan riwayat
git proyek lama memuat:

| Temuan | Status |
|---|---|
| Kata sandi basis data contoh di `backend/.env.example` (akun `enose`) | Kata sandi MySQL `enose` dan MQTT `enose` di VM **diganti 8 Des 2026** (dua kali; nilai baru hanya tersimpan di `.env` VM berizin 600) |
| Token perangkat ThingsBoard (`esp32-ota-poc`, thingsboard.cloud) di `ota-poc/esp32_ota_poc/esp32_ota_poc.ino` | Pemilik repo tidak memakai ThingsBoard; sedang dikonfirmasi ke 5A apakah device itu milik akun mereka. Bila ya, device dihapus/kredensial diganti |
| Nilai `WIFI_PASSWORD` di berkas yang sama | Hanya teks contoh (`PASSWORD_WIFI`), bukan rahasia — tidak perlu tindakan |

---

## Struktur repositori

```
kontrak/                 kontrak_mqtt_v1.0.md, kontrak_ota_v1.0.md (DRAF), berita acara
platform/
  src/                   titik masuk, konfigurasi, REST API
  ingestion/             langganan, validasi skema, surat mati, deduplikasi
  ota_server/            registri, pembangkit manifes, pemotong biner, pemantau mandek
  skema/muatan_v1.0.json skema validasi muatan (sumber kebenaran platform)
  basisdata/             skema.sql, migrasi/, contoh_perangkat.sql
  dasbor/                React (D1–D6)
  alat_uji/              pelanggan pencatat, penerbit tiruan, uji penolakan/dedup/OTA,
                         sesi_integrasi.py (I1/I2/I6), kampanye_ota.py (I3/I4, T-OTA-*),
                         cek_perangkat.py (diagnosis papan), uji_volume.py (T-DB-03),
                         proses_ulang_surat_mati.py
laporan_otomatis/        query/*.sql, tools/*.py, gnuplot/*.gp, templat/, jalankan.sh, laporan_resmi.sh
hasil/                   bukti pengujian (contoh_sandbox/ = data sintetis)
dok/                     laporan akhir, matriks pengujian, panduan deploy, catatan migrasi
deploy/                  konfigurasi Mosquitto (ACL), unit systemd, buat_arsip.sh, perbarui_platform.sh,
                         kumpulkan_bukti.sh (bukti VM → hasil/ + .tgz)
```

## Pengujian cepat (lingkungan lokal)

```bash
cd platform && cargo test                          # 22 uji unit: validasi V0–V8, manifes, potongan, mandek
cd platform/alat_uji
python3 uji_penolakan.py                           # T-ING-01..05, T-SEC-01/02
DATABASE_URL=... python3 uji_dedup.py              # T-MQTT-04
ADMIN_TOKEN=... python3 uji_ota_simulasi.py        # skenario server OTA dengan simulator klien
python3 penerbit_tiruan.py --perangkat t07-b01 t07-b02 --durasi 300
```
