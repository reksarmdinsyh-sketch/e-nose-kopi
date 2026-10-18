# 04 — Kontrak Data (MQTT ⇄ Backend ⇄ MySQL ⇄ REST)

> "Kontrak" = perjanjian bentuk pesan & tabel yang diikuti SEMUA pihak:
> tooling sampling Kelas A, firmware ESP32, broker Mosquitto, backend Rust,
> MySQL, dan dashboard. Dibuat sebelum ada baris kode backend — sesuai pola
> mentoring: kunci bahasanya dulu, baru implementasi.
> Status: **ACC 2026-09-20** (checklist bagian 7 disetujui tanpa veto).
> **NOTE 2026-09-22:** setelah handbook resmi Kelas A terbit, skema detail
> (penamaan `DAQnn_Bnn_Cnn_Ann_Mnn`, 1 Hz, ADS1115, DHT22, topic `inference`)
> direvisi — **versi terbaru ada di `05-analisis-handbook-kelas-a.md`
> (Kontrak v2)**. Konsep arsitektur dokumen 04 ini tetap berlaku.

---

## 1. Prinsip yang terkunci

- **Prefix topic**: `enose/{device_id}/…` dengan `device_id` ∈ `ENose_1..ENose_5`.
- **Urutan kanal sensor DITETAPKAN** (tidak boleh ditukar):
  `s[0..7] = [MQ3, MQ6, MQ7, MQ135, TGS2600, TGS2602, TGS2611, TGS2620]`.
- **Nilai mentah** (ADC 0–4095, int). Normalisasi/kalibrasi urusan hilir —
  firmware & tooling tidak mengolah.
- **Batching**: 4 sampel per pesan (laju 4 Hz ⇒ 1 pesan/detik/device) —
  mengurangi overhead MQTT dibanding 1 pesan per titik (keputusan Revisi v2).
- **QoS 1 untuk semua** (volume kita kecil ±20 msg/dtk; kehilangan data
  latih lebih mahal daripada sedikit overhead), **retained=true** untuk status.
- **Dua jenis data** (fiksasi 19-09): data sampling mentah + telemetri
  prediksi operasional. Metadata sesi datang **di payload** (alat Kelas A).

## 2. Aktor & arah pesan

| Aktor | Peran |
|---|---|
| Alat sampling Kelas A | publish `session/start`, `samples`, `session/stop` |
| Firmware operasional (pasca-model) | publish `telemetry` (prediksi), `status` |
| Backend Rust | subscribe `enose/#` → tulis MySQL; publish `cmd/…` (R2) |
| Backend → MySQL | semua penyimpanan lewat backend (tak ada yang nulis langsung) |

## 3. Topic MQTT

| Topic | Publisher | QoS/retain | Isi |
|---|---|---|---|
| `enose/{dev}/session/start` | alat sampling | 1 | metadata sesi baru |
| `enose/{dev}/samples` | alat sampling | 1 | batch 4 sampel mentah |
| `enose/{dev}/session/stop` | alat sampling | 1 | tutup sesi + jumlah sampel |
| `enose/{dev}/telemetry` | firmware | 1 | ringkasan sensor + prediction/confidence (operasional) |
| `enose/{dev}/status` | firmware/alat | 1, retained=true | heartbeat: versi firmware, ip, online |
| *(LWT di broker)* `enose/{dev}/status` | broker otomatis | retained | `{"online":false}` saat alat mati mendadak — deteksi offline untuk Monitoring Armada |
| `enose/{dev}/cmd/ota` | backend (R2) | 1 | perintah OTA: versi + URL + SHA-256 (dicadangkan) |

## 4. Payload JSON

### 4.1 `session/start` — membuka baris sesi
```json
{
  "session": "Kel1_A_R1_ENose_1",
  "device": "ENose_1",
  "label": "A",
  "kelompok": 1,
  "run": 1,
  "duration_s": 300,
  "sample_rate_hz": 4.0,
  "fw_version": "1.0.0",
  "ts_start": "2026-09-20T09:00:00+07:00"
}
```
`session` = nama kanonik pola dosen; field terurai (`kelompok/run/device`) ikut
dikirim agar backend bisa **memvalidasi konsistensi nama** (menangkap typo).

### 4.2 `samples` — satu pesan ≈ satu detik (4 sampel)
```json
{
  "session": "Kel1_A_R1_ENose_1",
  "device": "ENose_1",
  "seq": 42,
  "t0_ms": 41500,
  "dt_ms": 250,
  "rows": [
    {"t": 0,   "s": [512, 388, 220, 900, 154, 201, 178, 332]},
    {"t": 250, "s": [514, 390, 221, 901, 155, 200, 179, 333]},
    {"t": 500, "s": [510, 389, 219, 899, 156, 202, 177, 331]},
    {"t": 750, "s": [515, 391, 222, 902, 154, 201, 178, 332]}
  ]
}
```
- `seq` = nomor urut batch (kehilangan batch langsung ketahuan).
- `t0_ms` = waktu batch pertama relatif terhadap mulai sesi; waktu tiap baris =
  `t0_ms + t`. Backend TIDAK percaya jam device — relatif-ke-sesi lebih aman.
- `s` = 8 kanal mentah dengan urutan terkunci (bagian 1).

### 4.3 `session/stop`
```json
{"session": "Kel1_A_R1_ENose_1", "device": "ENose_1",
 "ts_end": "2026-09-20T09:05:00+07:00", "sample_count": 1200}
```
`sample_count` = angka menurut pengirim; backend mencocokkan dengan hitungan
di tabel → lapor ketimpangan di status sesi (`done`/`aborted`).

### 4.4 `telemetry` (operasional, mis. tiap 5 dtk per jendela)
```json
{
  "device": "ENose_1",
  "ts": "2026-09-20T10:15:30+07:00",
  "fw_version": "1.4.2",
  "model_version": "coffee-clf-v3",
  "sensors": [512, 388, 220, 900, 154, 201, 178, 332],
  "prediction": "arabika",
  "confidence": 0.87
}
```
`prediction/confidence` = `null` selama mode sampling (keputusan Revisi v2).

### 4.5 `status` (retained, tiap 30–60 dtk) & LWT
```json
{"device": "ENose_1", "online": true, "fw_version": "1.0.0",
 "ip": "172.18.219.199", "uptime_s": 3600, "ts": "…"}
```
LWT (diatur saat alat connect): `{"device": "ENose_1", "online": false}` —
broker menerbitkannya otomatis kalau koneksi putus tanpa disconnect sopan.

## 5. Skema MySQL (DDL menyusul di tahap B1)

| Tabel | Kolom kunci | Catatan |
|---|---|---|
| `devices` | `id` (PK, `ENose_1`), `fw_version`, `is_online`, `last_seen`, `created_at` | diregistrasi otomatis dari pesan status pertama |
| `sessions` | `id` PK, `name` UNIQUE (`Kel1_A_R1_ENose_1`), `device_id` FK, `label`, `kelompok`, `run_no`, `started_at`, `ended_at`, `duration_s`, `rate_hz`, `expected_count`, `actual_count`, `status` (`active/done/aborted`), `fw_version` | 1 baris per sesi; total ±180 |
| `samples` | `id` BIGINT PK, `session_id` FK, `t_ms` INT, `mq3, mq6, mq7, mq135, tgs2600, tgs2602, tgs2611, tgs2620` (kolom eksplisit — memudahkan export & chart) | indeks `(session_id, t_ms)`; total ±216 rb baris |
| `predictions` | `id` PK, `device_id`, `session_id` NULL, `ts`, `fw_version`, `model_version`, `prediction`, `confidence` | bahan evaluasi: gabung `sessions.label` vs `prediction` |
| *(R2)* `fw_history` | `device_id`, `from_ver`, `to_ver`, `ts`, `result` | jejak audit OTA 1.0.0→1.0.1 untuk laporan |

Volume kecil menurut standar MySQL; yang menentukan sehat/tidak: indeks di
atas + pagination di REST.

## 6. REST API (backend Rust; basis: axum)

| Endpoint | Fungsi |
|---|---|
| `GET /api/health` | cek hidup |
| `GET /api/devices` | status armada (online, fw, last_seen) — Monitoring Armada |
| `GET /api/sessions?label=&device=&kelompok=&page=` | daftar sesi terfilter + paginasi |
| `GET /api/sessions/{id}` | detail meta 1 sesi |
| `GET /api/sessions/{id}/samples?page=` | sampel per sesi (pratinjau grafik) |
| `GET /api/sessions/{id}/samples.csv` · `.json` | **unduhan penuh per sesi** — format jembatan Edge Impulse |
| `GET /api/predictions?device=&from=&to=` | riwayat prediksi (evaluasi) |
| `GET /api/report/riwayat.csv` · `.json` | **unduhan report Kelas C** (sesi + ringkasan) |
| `GET /api/stats/summary` | hitung per label/device/kelompok, kelengkapan run (n/10) |
| `GET /api/stats/evaluation` | akurasi + confusion matrix (label vs prediction) |
| *(R2)* `GET/POST /api/firmware…` | unggah .bin + deploy OTA |

Dashboard dev tetap di Vite(:5173) dengan proxy `/api` → backend(:3000);
produksi: axum menyajikan build statis (`dist/`) langsung.

## 7. Checklist review (boleh kamu veto)
1. Penamaan topic `enose/{dev}/{kanal}` — cukup jelas untuk Kelas A?
2. Batch 4 sampel ≈ 1 pesan/detik — setuju? (alternatif: 1 pesan/titik demi
   kesederhanaan; harga: trafik 4×)
3. Hanya `predictions` yang disimpan untuk telemetri operasional; stream
   mentah operasional TIDAK disimpan (YAGNI). Evaluasi cukup dari
   label-sesi vs prediction.
4. Format jam: ISO 8601 dengan offset `+07:00` (WIB) di payload meta; waktu
   sampel relatif milidetik-ke-sesi.
5. QoS 1 seragam; status retained + LWT untuk online/offline.
6. Kolom sensor dieja eksplisit di DB (bukan array JSON) — export CSV
   langsung ber-header nama sensor.

## 8. Tahapan implementasi (setelah kontrak di-ACC konseptual)

| Tahap | Isi | Alat |
|---|---|---|
| B1 ✅ | pasang MySQL + buat skema (file `schema.sql`) — **LULUS 2026-09-20**: 5 tabel + user `enose` terverifikasi (MySQL 8.0) | MySQL Installer/Workbench |
| B2 | Mosquitto lokal jalan + uji pub-sub pakai MQTTX (=P1) | Mosquitto, MQTTX |
| B3 ✅ | kerangka backend: config, ingest MQTT → insert DB — **LULUS 2026-09-20** (bukti: sesi dummy end-to-end MQTTX(lokal)→broker→backend→MySQL; reject nama sesi duplikat via UNIQUE bekerja sesuai desain) | cargo, rumqttc, sqlx |
| B4 | REST + export CSV/JSON | axum; uji dengan Postman |
| B5 | publisher dummy (suntik sesi palsu pola `samples`) → uji ujung-ke-ujung | MQTTX/skrip kecil |
| B6 | dashboard ganti dummy → REST asli; lepas halaman Sampling (fiksasi) | Vite |

Modul backend (kecil-kecil, bukan satu file raksasa): `main.rs` (wiring),
`config.rs` (env), `mqtt_ingest.rs` (subscribe+parse), `db.rs` (pool+query),
`models.rs` (struct), `routes/*.rs` (handler REST), `export.rs` (CSV/JSON).
Masing-masing akan dijelaskan saat dibuat.

> Catatan lapangan (2026-09-20): Mosquitto lokal sesekali melepas koneksi
> sesaat (WinError 10053, penyebab belum teridentifikasi — dugaan konflik
> software jaringan). Pola retry di `mqtt_ingest.rs` menanggulanginya
> otomatis; jika kambuh, jalankan `mosquitto.exe -v` untuk melihat log broker.
