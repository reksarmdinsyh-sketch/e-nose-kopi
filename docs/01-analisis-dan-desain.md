# Dokumen Desain — Dashboard E-Nose Kopi (Bagian Kelas C)

> Tugas Besar Teknologi IoT · Dokumen ini merangkum hasil Fase 1 (Analisis) dan Fase 2 (Desain).
> Update terakhir: 2026-09-07.

---

## 1. Konteks Sistem

Sistem: **electronic nose (e-nose)** pendeteksi jenis kopi berdasarkan aroma,
menggunakan 8 sensor gas + klasifikasi AI yang berjalan di edge (ESP32).

```
[8 Sensor Gas] → [ESP32 + Model AI] → {sensor_value, prediction, confidence}
      → [MQTT Broker] → [Backend Rust] → [Database]
                              └─ WebSocket/REST ─→ [Frontend Dashboard]
                     └──────── WILAYAH KELAS C ────────┘
```

- Inference AI terjadi di **edge** (ESP32), bukan di server → dashboard hanya
  memvisualisasikan hasil yang sudah "matang".
- Kelas C bertanggung jawab atas: kontrak data, transport (MQTT),
  penyimpanan (database), dan presentasi (dashboard).

### Sensor yang digunakan dan gas targetnya

| Sensor | Sensitif terhadap |
|---|---|
| MQ-3 | Alkohol / etanol |
| MQ-6 | LPG, butana |
| MQ-7 | Karbon monoksida (CO) |
| MQ-135 | Kualitas udara (NH₃, benzena, asap) |
| TGS-2600 | Kontaminan udara (H₂, CO) |
| TGS-2602 | VOC, amonia, H₂S |
| TGS-2611 | Metana / gas alam |
| TGS-2620 | Alkohol & uap pelarut organik |

Catatan laporan: kombinasi ini masuk akal untuk aroma kopi karena kopi
melepaskan senyawa volatil (VOC), alkohol, dan gas hasil sangrai.

---

## 2. Keputusan yang Sudah Dikunci

| Aspek | Keputusan | Alasan |
|---|---|---|
| Framework frontend | **React + Vite** | Ekosistem terbesar; referensi MQTT/chart melimpah; standar industri |
| Bahasa frontend | **JavaScript (bukan TypeScript)** | Tim belum berpengalaman frontend; TS ditambahkan nanti bila perlu |
| Styling | **Tailwind CSS** | Cepat, konsisten, terlihat profesional tanpa menulis CSS panjang |
| Chart | **Recharts** | Deklaratif, cukup untuk data ~1 Hz (alternatif: ECharts bila butuh lebih) |
| State | React state/hooks, tanpa Redux | Skala kecil; Redux overkill |
| Backend | **Rust (ketentuan dosen)** | Detail framework diputuskan di Fase 6 (kandidat: Axum + rumqttc + sqlx) |
| Pola komunikasi | **Pola B: Frontend ↔ Backend (WS + REST)** | Backend Rust wajib ada; kredensial broker tidak terekspos ke browser |
| Fitur wajib dosen | **Menu Riwayat + Download CSV** | Bukan fitur opsional — masuk desain inti |
| Perangkat | 1 ESP32, 8 sensor | Single-page dashboard, tanpa UI multi-device |
| Demo | **Online** | Butuh hosting + WebSocket aman (WSS) di Fase 9 |

### Mengapa bukan dashboard Python (Streamlit)?

Dosen membolehkan, namun: (1) Streamlit bekerja dengan model "rerun seluruh
skrip", tidak natural untuk push data real-time per detik; (2) integrasi
WebSocket + backend Rust jauh lebih mulus dari ekosistem JavaScript;
(3) tampilan "monitoring control room" sulit dicapai. Diputuskan memakai
React, sambil tetap dicatat sebagai alternatif yang dipertimbangkan.

---

## 3. Kontrak Data v1 (untuk disepakati dengan Kelas A)

Satu pesan MQTT mengandung seluruh snapshot:

```json
{
  "device_id": "esp32-enose-01",
  "ts": "2026-09-07T10:30:15+07:00",
  "sensors": {
    "mq3": 512, "mq6": 480, "mq7": 300, "mq135": 620,
    "tgs2600": 410, "tgs2602": 395, "tgs2611": 288, "tgs2620": 350
  },
  "prediction": "arabika",
  "confidence": 0.92,
  "probabilities": { "arabika": 0.92, "robusta": 0.06, "liberika": 0.02 }
}
```

- `probabilities` = **OPSIONAL tapi sangat diinginkan** (untuk panel Top-3).
- Usulan topic MQTT: `enose/esp32-enose-01/data`.

### Pertanyaan terbuka untuk Kelas A

1. Satuan nilai sensor: ADC mentah (0–4095), ppm, atau rasio Rs/R₀?
2. Frekuensi pengiriman data (1 Hz? tiap 5 detik?)
3. Ada berapa kelas kopi dan apa label persisnya? Apakah ada kelas
   "tidak ada kopi / udara ambient"?
4. Bisakah payload menyertakan probabilitas semua kelas (untuk grafik Top-3)?
5. Format timestamp: ISO 8601 atau epoch ms? Zona waktu?
6. Apakah `prediction` dikirim di setiap pesan atau hanya saat berubah?
7. Topik MQTT final yang akan dipakai?

---

## 4. Desain UI (Fase 2)

Prinsip: pengguna harus bisa menjawab 3 hal dalam 5 detik —
**(1) kopi apa yang terdeteksi, (2) seberapa yakin, (3) apakah sistem sehat.**

### Wireframe

```
┌──────────────────────────────────────────────────────────────────┐
│ ☕ AROMA E-NOSE      ● Backend: Terhubung   ● ESP32: Online      │
│                      Terakhir update: 2 dtk lalu      🕐 10:30   │
├──────────────────────────────────────────────────────────────────┤
│ HASIL DETEKSI (hero)                                             │
│   KOPI TERDETEKSI:   ARABIKA      Confidence: 92% (gauge)        │
│   Top-3: Arabika ▓▓▓▓ 92%   Robusta ▓ 6%   Liberika ▓ 2%         │
│   (saat offline → "Menunggu data dari perangkat…")               │
├──────────────────────────────────────────────────────────────────┤
│ SENSOR GRID 4×2 — nama, gas target, nilai terkini, sparkline     │
│   [MQ-3]      [MQ-6]     [MQ-7]     [MQ-135]                     │
│   [TGS-2600]  [TGS-2602] [TGS-2611] [TGS-2620]                   │
├─────────────────────────────────┬────────────────────────────────┤
│ GRAFIK GARIS interaktif         │ RADAR "SIDIK JARI AROMA"       │
│ (pilih sensor, rentang 1/5/15m) │ (snapshot 8 sensor saat ini)   │
├─────────────────────────────────┴────────────────────────────────┤
│ 📋 RIWAYAT PEMBACAAN  [filter tanggal]  [⬇ Download CSV] (WAJIB) │
│   tabel: Waktu | Jenis Kopi | Confidence | ringkasan sensor      │
└──────────────────────────────────────────────────────────────────┘
```

### Hierarki informasi

- **Tier 1** (hero): jenis kopi terdeteksi + confidence, status koneksi
  backend & ESP32, waktu update terakhir.
- **Tier 2**: nilai real-time 8 sensor + tren mini (sparkline).
- **Tier 3**: grafik histori, radar sidik jari aroma, tabel riwayat + unduh CSV.

### Perilaku state penting

- Belum ada data / koneksi putus → hero menampilkan "Menunggu data…",
  status badge menjadi abu-abu/merah. Jangan tampilkan angka basi
  (stale) seolah-olah real-time.
- Sparkline + grafik garis menampung buffer N detik/menit terakhir.

### Struktur folder frontend (rencana Fase 3)

```
dashboard/
├─ index.html
├─ package.json
└─ src/
   ├─ main.jsx            # entry point React
   ├─ App.jsx             # susunan halaman dashboard
   ├─ index.css           # Tailwind + token warna
   ├─ lib/
   │  ├─ constants.js     # definisi 8 sensor (id, nama, gas target, warna)
   │  ├─ format.js        # format angka, persen, tanggal
   │  └─ csv.js           # util export CSV (tanggal → string kolom, dll.)
   ├─ data/
   │  ├─ contract.js      # dokumentasi bentuk payload (kontrak data)
   │  ├─ simulator.js     # ⭐ sumber data dummy (Fase 5); nanti diganti stream.js (WebSocket)
   │  └─ mockHistory.js   # data riwayat dummy untuk tabel & uji CSV
   ├─ hooks/
   │  └─ useSensorStream.js   # SATU PINTU data → komponen tak peduli sumbernya
   └─ components/
      ├─ layout/     Header.jsx, ConnectionStatus.jsx
      ├─ detection/  DetectionPanel.jsx, ConfidenceGauge.jsx, TopClasses.jsx
      ├─ sensors/    SensorGrid.jsx, SensorCard.jsx, Sparkline.jsx
      ├─ charts/     SensorLineChart.jsx, AromaRadar.jsx
      └─ history/    HistoryTable.jsx, ExportCsvButton.jsx
```

Konsep kunci — **pemisahan sumber data dari UI** ("stopkontak"):
komponen hanya berbicara dengan `useSensorStream()`. Hari ini isinya
simulator; minggu depan WebSocket. UI tidak berubah sama sekali.

### Unduh CSV / JSON (teknis)

- **CSV** untuk analisis manusia di Excel (tabel datar); **JSON** untuk
  konsumsi program/API (struktur bersarang + amplop `meta`).
- Fase dummy: tombol mengekspor data yang ada di memori browser.
- Fase final: tombol memanggil backend Rust — `GET /api/riwayat.csv?from=…&to=…`
  dan `GET /api/riwayat.json?from=…&to=…` — karena histori lengkap hanya ada
  di database, bukan di browser.

---

## 5. Roadmap Pengerjaan

| Fase | Milestone (definition of done) | Status |
|---|---|---|
| 1. Pemahaman | Kontrak payload + keputusan arsitektur (dokumen ini) | ✅ |
| 2. Desain | Wireframe + struktur komponen disetujui | ✅ (dokumen ini) |
| 3. Setup | Project Vite jalan, Tailwind aktif, kerangka halaman tampil | ✅ (laptop OK) |
| 4. UI statis | Semua komponen tampil dengan data hardcoded | ✅ (termasuk revisi v2: sidebar 3 halaman) |
| 5. Simulasi real-time | Data bergerak tiap ~1 dtk via simulator; chart & status ikut update | ⬜ checkpoint demo internal |
| 6. Backend Rust | WS live + REST `/api/riwayat` berfungsi, FE tersambung | ⬜ |
| 7. MQTT | Data asli ESP32 masuk dashboard | ⬜ checkpoint dgn Kelas A |
| 8. Database | Histori persisten + filter tanggal + unduh CSV dari DB | ⬜ |
| 9. Deployment online | FE + backend + broker bisa diakses publik (WSS) | ⬜ kandidat: VM/Azure |
| 10. Finalisasi | Handling koneksi putus, testing, dokumentasi, slide presentasi | ⬜ |

---

## 6. Gambaran Integrasi (referensi: MQTT / ThingsBoard / OTA / Azure)

- **MQTT** = protokol pub/sub; broker (Mosquitto/EMQX) di tengah; ESP32
  publish, backend subscribe. Topic usulan: `enose/<device_id>/data`.
- **ThingsBoard** = platform IoT jadi (broker + storage + rule engine +
  dashboard bawaan + manajemen OTA). Keputusan v2: **dipakai KHUSUS untuk OTA**
  (jatah tugas terpisah) — jalur data tetap custom (MQTT → Rust → MySQL →
  dashboard) agar porsi Kelas C utuh. Lihat `docs/02-panduan-ota.md`.
- **OTA (Over-The-Air)** = update firmware ESP32 lewat jaringan tanpa kabel
  USB. Relevan untuk device terpasang di lapangan; biasanya wilayah Kelas A,
  ThingsBoard menyediakan manajemennya bila dipakai.
- **Azure** = cloud Microsoft (VM untuk hosting, Azure IoT Hub sebagai
  alternatif ThingsBoard, database terkelola). Untuk proyek ini: opsi
  tempat deploy di Fase 9, bukan komponen inti.

---

## 7. Revisi v2 — kebutuhan sampling & Edge Impulse (2026-09-07)

Evaluasi terhadap dashboard lama milik tim ("E-Nose Bridge Control", tema pink)
yang merupakan **alat sampling via serial COM** — dan info baru dari dosen
(Edge Impulse, 18 pasangan kelompok, pengujian aroma biji kopi).

### Keputusan baru

1. **Dashboard punya dua mode**: monitoring/deteksi DAN sampling
   (pengumpulan data latih: isi nama + label → Start → Stop → Save).
2. **Sistem per pasangan**: 1 kelompok C + 1 kelompok A = 1 ESP32,
   1 backend, 1 dashboard. Tetap desain single-device.
3. **Cloud menyimpan deret mentah per sesi** (data pengujian beans kopi,
   ±4 Hz — dashboard lama: 6.675 titik / 1.668,5 dtk). Inilah bahan latih
   untuk Edge Impulse. Rencana tabel MySQL: `sessions` (nama, label, mulai,
   durasi, laju) + `samples` (session_id, ts, nilai 8 sensor).
4. **Label = jenis kopi umum** (arabika / robusta / liberika, placeholder).
5. **Database: MySQL** (ketentuan tim; memadai untuk skala ini).
6. **Edge Impulse** = alat pelatihan model (wilayah Kelas A). Jembatan dari
   sisi Kelas C: Data Library mengekspor sesi sebagai **CSV/JSON** untuk
   di-upload ke Edge Impulse Studio.

### IA baru (meniru yang terbukti dari dashboard lama)

Sidebar: **Dashboard** (monitoring + deteksi + riwayat klasifikasi) ·
**Sampling** (koneksi, kontrol sesi, statistik, grafik 8-channel real-time) ·
**Data Library** (daftar sesi + pratinjau grafik + unduh CSV/JSON per sesi).
Halaman Statistics ditunda sampai ada kebutuhan nyata; komponen radar
(AromaRadar) diparkir (file tetap ada).

### Dampak pada kontrak data (v2 — finalisasi tetap bersama Kelas A)

- Pada laju 4 Hz, pertimbangkan pesan MQTT berisi **batch** (mis. 4 sampel
  per detik dalam satu pesan) alih-alih 1 pesan per titik.
- Field `prediction`/`confidence` bernilai `null` selama mode sampling.
- Rencana REST backend: `GET/POST /api/sessions`,
  `GET /api/sessions/:id.csv` / `.json`, `GET /api/riwayat.csv` / `.json`.
- Start/Stop cukup menandai jendela waktu di backend (ESP32 streaming
  kontinu); perintah ke ESP32 (topic `…/cmd`) opsional.

## 8. Revisi v3 — arsitektur lengkap hasil briefing 2 (2026-09-09)

Info baru dari dosen + gambar diagram: topologi 5 perangkat, sistem batch,
Azure sebagai cloud final, dan loop ML→OTA yang berkesinambungan.

### Fakta baru
- **Board proyek: ESP32-S3 N8R2** (8 MB flash, 2 MB PSRAM quad). Arduino IDE:
  "ESP32S3 Dev Module", Flash Size 8MB, **USB CDC On Boot = Enabled** (kalau
  Serial Monitor kosong), PSRAM: QSPI (nanti dibutuhkan Edge Impulse).
  Sketch OTA PoC tidak berubah; partisi default 8MB sudah punya slot OTA ganda.
- **Topologi sampling**: 5 perangkat ENose_1…ENose_5; 18 kelompok dalam
  4 batch (1–5, 6–10, 11–15, 16–18). Kelompok 1 → ENose_1 → kopi A (100 g,
  300 detik), dst; tiap kelompok **10 run**.
- **Konvensi nama sesi**: `Kel{kelompok}_{KOPI}_R{run}_ENose_{id}`
  (contoh `Kel1_A_R1_ENose_1`). Data disharing silang → tiap kelompok
  memegang 180 sesi (18 kelompok × 10 run).
- **Volume data**: 300 dtk × ±4 Hz ≈ 1.200 baris/sesi; total 180 sesi ≈
  216.000 baris untuk `samples` — ringan bagi MySQL, tetap wajib indeks
  `(session_id, ts)` + pagination di API.
- **Cloud final = Azure**, backend **Rust** + **MQTT**, dan harus "bisa online"
  (dapat diakses publik).

### Loop ML→OTA ("peer-to-peer" menurut dosen; istilah teknis: closed-loop update)
```
Kelas A sampling (ENose_1..5)
  → MQTT → Azure: broker + backend Rust + MySQL (+ dashboard sampling)
  → export CSV/JSON → Edge Impulse (satu proyek bersama Kelas A + C)
  → training → model baru → dikompilasi MENJADI firmware .bin
  → OTA (FINAL: backend Rust sendiri; latihan: ThingsBoard)
  → ESP32-S3 menjalankan model baru
  → telemetri + prediction/confidence → Azure
  → Kelas C: statistik & evaluasi → kembali ke Edge Impulse → ulang
```
Koreksi konsep penting: **yang dikirim OTA adalah firmware utuh yang berisi
model baru**, bukan file model mentah — Edge Impulse tidak mengirim OTA
sendiri. Artinya demo OTA yang sedang berjalan fondasinya identik dengan
kebutuhan final; hanya isi .bin-nya nanti firmware e-nose + model.

### Dampak desain sisi Kelas C
1. **Backend multi-device**: registry 5 device (`ENose_1`…`ENose_5`); tabel
   `sessions`, `samples`, dan telemetri semuanya membawa `device_id`.
   Topic MQTT per device, mis. `enose/ENose_1/samples`.
2. **Form Sampling** meng-generate nama sesi otomatis mengikuti pola
   `Kel{n}_{KOPI}_R{run}_{device}`; nomor run auto-increment 1–10 per
   kombinasi kelompok+kopi — anti-typo saat sharing 180 data.
3. **Export** ditambah opsi format sesuai template ingestion Edge Impulse
   (CSV/JSON) untuk upload ke proyek bersama; ingestion API EI = opsional.
4. **Halaman Statistics diaktifkan kembali** untuk report Kelas C: evaluasi
   prediction vs label (confusion matrix, akurasi) per device dan per versi
   firmware/model.
5. **Deployment Azure (keputusan: bebas layanan, syarat "di Azure & online")**:
   1 VM Linux (mis. B2s) berisi Mosquitto + backend Rust + MySQL + dashboard
   static. Kredit Azure for Students US$100 cukup untuk 1 semester pemakaian
   ringan. Alternatif Azure-native (IoT Hub, Functions, dsb.) ditunda —
   mahal & berlapis untuk skala ini.
6. **OTA final = custom di backend Rust** (keputusan 2026-09-09: ThingsBoard
   hanya sarana latihan/tugas OTA, TIDAK masuk arsitektur final):
   backend menyimpan paket `.bin` + metadata versi; trigger lewat MQTT
   (mis. topic `enose/cmd/ota` berisi versi + URL + SHA-256); ESP32 mengunduh
   via HTTP(S) lalu mem-flash (Update/HTTPUpdate) dan reboot. Mekanisme yang
   dipelajari di demo ThingsBoard (versi, chunk, reboot/rollback) berlaku
   sama persis. Produksi: trigger bisa ditujukan ke 5 alat sekaligus;
   demo tetap 1 device dulu.

## 9. Revisi v4 — SEMUA kode Rust; Arduino & ThingsBoard keluar (2026-09-15)

Hasil konfirmasi aturan dosen (jawaban ask_user 15-09). Revisi ini
MENGGANTIKAN trekArduino/ThingsBoard:

1. **Seluruh kode = Rust.** Larangan "jangan Arduino" berlaku juga untuk
   FIRMWARE ESP32, dan mengikat Kelas A maupun C. Framework/IDE/library
   Arduino dilarang. Firmware ditulis dengan **esp-rs** (Rust di atas
   ESP-IDF resmi Espressif, mode std) untuk ESP32-S3 N8R2. Backend sudah
   Rust — tidak berubah. Dashboard (React) bukan Arduino, tetap.
2. **Demo OTA ThingsBoard (Arduino) dihentikan.** Hasilnya (connect sukses
   + pemahaman mekanisme) disimpan sebagai bukti latihan mencoba cloud;
   ThingsBoard tidak dipakai di mana pun dalam proyek final.
   `02-panduan-ota.md` ditutup, dipertahankan sebagai arsip.
3. **OTA final = custom end-to-end**: backend Rust menyimpan `.bin` +
   metadata (versi + URL + SHA-256) → trigger via MQTT → firmware Rust
   mengunduh via HTTP(S) → `esp_ota_ops` menulis partisi OTA → reboot.
   Banner versi di Serial tetap penanda kasat mata (konsep sama dengan PoC lama).
4. **Firmware produksi (berisi model AI) rencananya dibangun Kelas C**
   (jawaban user); finalisasi pembagian tugas dikoordinasikan dengan
   Kelas A/dosen.
5. **Strategi Edge Impulse di firmware Rust** (risiko terbesar revisi ini).
   Rekomendasi utama: **aplikasi Rust + pustaka model Edge Impulse sebagai
   komponen C/C++ bawaan ESP-IDF** (vendored component — ini BUKAN Arduino;
   ESP-IDF memang campur C/C++ dan esp-rs berjalan di atasnya). Argumen ke
   dosen: kode aplikasi 100% Rust; pustaka inferensi adalah artefak keluaran
   alat training (analog libc). Alternatif: (a) inference di cloud (ESP32
   kirim mentah saja) — mengorbankan edge AI; (b) engine murni-Rust di MCU
   (tract dsb.) — belum matang, dihindari. Bawa opsi ini ke Kelas A/dosen.
6. **Fokus dekat (permintaan user)**: integrasi data → cloud duluan; report
   Kelas C wajib bisa diunduh (CSV + JSON; polanya sudah ada di dashboard
   dummy). Fitur Sampling dashboard dibiarkan; penyesuaian belakangan.

### Roadmap revisi
1. **R0 (firmware Rust)**: toolchain esp-rs di Windows → proyek
   `enose-firmware` (esp-idf-template, ESP32-S3, std) → flash banner
   "FIRMWARE VERSI 1.0.0". Detail: `03-panduan-firmware-rust.md`.
2. **Trek backend (data→cloud)**: kontrak data (topic MQTT + payload JSON +
   REST) → Mosquitto lokal → ingest → MySQL → REST sessions/samples/riwayat
   + unduh CSV/JSON → deploy 1 Azure VM (Mosquitto + Rust + MySQL +
   dashboard static). Dummy data dahulu.
3. **R1 (firmware Rust)**: WiFi + MQTT publish telemetri dummy ke broker.
4. **R2 (OTA custom)**: penyimpanan `.bin` di backend + trigger MQTT + unduh
   + flash + reboot; uji banner 1.0.0 → 1.0.1 (klimaks versi Rust).
5. Integrasi model (Edge Impulse → komponen C++ bawaan) setelah jalur data
   + OTA hijau.

### Klarifikasi 2026-09-19 (menutup "kesalahpahaman sampling" + alat fase backend)

1. **Dashboard Kelas C = satu dashboard, tiga wajah.** Halaman Sampling bukan
   produk Kelas A melainkan *konsol masuk data* yang dipakai saat operasi
   sampling (nama sesi otomatis `Kel{n}_{Kopi}_R{run}_{ENose_id}`, kopi A–E,
   device 1–5, durasi 300 dtk, grafik 8 kanal live). Identitas Kelas C ada di
   dua wajah lain: **Monitoring Armada** (5 alat: online, versi firmware,
   last seen → nanti papan status OTA) dan **Report & Evaluasi** (katalog 180
   sesi + filter + unduh CSV/JSON; statistik kelengkapan run; evaluasi model
   prediction-vs-label: akurasi + confusion matrix per device & versi firmware).
2. **Peralatan fase backend** = persis set praktikum user (Mosquitto, MQTTX,
   Rust, Postman, VS Code) + **MySQL Community Server** sebagai satu-satunya
   tambahan yang dipasang di laptop. Di Azure VM nanti: Mosquitto + MySQL +
   binary backend Rust + dashboard static.
3. **Kaitan praktikum**: P1 (pub-sub Mosquitto) = pola transport semua jalur
   proyek. P2 (publisher MQTT Rust) = pola crate `rumqttc` untuk ingest di
   backend DAN pola publish di firmware R1 (via `esp-idf-svc` MQTT).

### Fiksasi alur data (2026-09-19 malam — MENIMPA butir 1 klarifikasi di atas)

Hasil jawaban user (info Kelas A via temannya; sumber aturan: dosen):

1. **Data sampling Kelas A MASUK ke cloud Kelas C.** Jalur: sampling (alat/
   tooling Kelas A) → MQTT → broker → backend Rust → MySQL. Cloud kita adalah
   tulang punggung data satu-satunya; Kelas A mengambil dataset dari sistem
   kita untuk dibawa ke Edge Impulse.
2. **Cloud menyimpan DUA jenis data**: (a) data sampling mentah per sesi
   (300 dtk × 8 kanal ≈ ±4 Hz); (b) telemetri operasional pasca model
   terpasang (sensor + `prediction` + `confidence`) — bahan evaluasi Kelas C.
3. **Kendali sesi sampling = wilayah alat Kelas A** (Start/Stop, nama, label).
   Konsekuensi: metadata sesi (`nama: Kel{n}_{Kopi}_R{run}_{ENose_id}`,
   `label kopi`, `device`) WAJIB hadir di dalam payload MQTT; backend Kelas C
   hanya menyimpan apa yang datang. Ini titik koordinasi berikutnya dengan
   Kelas A: menyepakati bentuk payload (bagian dari kontrak data fase backend).
4. **Halaman Sampling DILEPAS dari dashboard Kelas C** (file diarsipkan,
   tidak dihapus; pelepasan dilakukan saat dashboard disambung ke data
   asli). Dashboard Kelas C = **Monitoring Armada** (5 alat: online, versi
   firmware/OTA status, last seen) + **Report & Evaluasi** (katalog sesi +
   unduh CSV/JSON + statistik kelengkapan & evaluasi model).
5. **MQTT lokal hanya untuk tahap pengembangan** (Mosquitto di laptop/lab);
   produksi: broker berjalan di Azure VM bersama backend + MySQL.
