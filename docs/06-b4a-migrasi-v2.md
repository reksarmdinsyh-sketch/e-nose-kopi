# 06 — B4a: Migrasi ke Kontrak v2 (panduan menjalankan di laptop)

> ✅ **B4a LULUS 2026-09-23.** Bukti log backend: `rekaman dibuka:
> DAQ03_B02_C07_A04_M04` → `samples +4 baris` → `inferensi DAQ03: Arabica
> (94.3%)` → `rekaman ditutup` → kiriman samples ulang → `+0 baris`
> (proteksi duplikat hidup). Insiden perjalanan: zip lama tertukar di
> Downloads (2×), eksekusi `schema.sql` v1 alih-alih `schema_v2.sql`
> (1146 table doesn't exist — backend tetap hidup).

Tujuan tahap ini: database + backend mengikuti **format resmi handbook Kelas A**
(docs/05). Setelah lulus uji di sini, backend resmi "siap menerima" sebelum
Kelas A mulai akuisisi pertengahan Oktober.

Yang berubah (ringkas):
- tabel `sessions` → **`measurements`** (nama `DAQnn_Bnn_Cnn_Ann_Mnn` + metadata §17.3)
- kanal prediksi pindah: `telemetry` → **`enose/{daq}/inference`**
- samples: ADS1115 **signed** + kolom **volt** (dihitung backend bila alat tidak
  mengirim) + **DHT22** (`temp_c, rh_pct, dht_age_s`)
- samples kini **tahan-duplikat**: paket kirim ulang tidak menghasilkan baris ganda
- `devices` bertambah kolom `last_ip`
- bug lama `main.rs` (logger sebelum `.env`) **sudah diperbaiki** — `$env:RUST_LOG`
  tidak diperlukan lagi

File yang diganti total (ambil dari zip): `backend/schema_v2.sql`,
`backend/src/models.rs`, `backend/src/db.rs`, `backend/src/mqtt_ingest.rs`.
File lain (`main.rs` versi fix, `config.rs`, `Cargo.toml`, `.env`) tidak berubah isi.

---

## Langkah 1 — Migrasi database (≈ 1 menit)

1. Hentikan backend dulu (di terminal VSCode tekan **Ctrl+C**).
2. MySQL Workbench → **File → Open SQL Script…** → pilih
   `backend/schema_v2.sql` → klik **⚡ Execute**.
   > File ini MENGHAPUS tabel v1 beserta data uji B3 — itu memang disengaja
   > (semua hanya data dummy).
3. Klik kanan panel **SCHEMAS → Refresh All**. Harus muncul tabel:
   `devices, fw_history, measurements, predictions, samples, telemetry`.

Cek cepat (query baru):
```sql
SELECT name FROM measurements;   -- kosong dulu, normal
```

## Langkah 2 — Jalankan backend versi v2

VSCode folder `backend` → Ctrl+\` → `cargo run`. Tunggu 3 baris sakti:
```
backend E-Nose Kopi menyala — broker 127.0.0.1:1883
MySQL tersambung ✔
subscribe enose/# ✔ — menunggu pesan…
```
(Perhatikan: kali ini log info muncul TANPA perlu `$env:RUST_LOG` — bukti bug fixed.)
Biarkan terminal ini hidup.

## Langkah 3 — Uji lewat MQTTX (empat pesan v2)

Koneksi `lokal@127.0.0.1:1883`. Kirim **berurutan** (ingat: tiap pesan cek
topic DAN kotak payload bersamaan):

**① Topic** `enose/DAQ03/measurement/start`
```json
{"measurement_id":"DAQ03_B02_C07_A04_M04","daq_id":"DAQ03","batch_id":"B02","group_no":7,"coffee_id":"C07","aliquot_id":"A04","species":"Arabica","bean_state":"ground","mass_g":10.0,"room_t_c":29.5,"room_rh_pct":66.0,"warmup_min":10,"heating_s":300,"duration_s":500,"fs_hz":1.0,"pga_fsr_v":"±4.096","divider_ratio":"1/2","protocol_ver":"1.0","operator":"Kel7","qc_flag":"OK","notes":"uji B4a","fw_version":"1.4.2","ts_start":"2026-09-23T09:00:00+07:00"}
```

**② Topic** `enose/DAQ03/samples`
```json
{"measurement_id":"DAQ03_B02_C07_A04_M04","daq_id":"DAQ03","seq":1,"t0_s":0,"dt_s":1,
 "env":{"temp_c":29.6,"rh_pct":66.1,"dht_age_s":0.5},
 "rows":[
  {"t":0,"s":[120,33,-5,2048,1877,2999,65,11]},
  {"t":1,"s":[121,33,-4,2050,1878,2998,66,11]},
  {"t":2,"s":[123,34,-4,2051,1879,2998,66,12]},
  {"t":3,"s":[124,35,-3,2053,1880,2997,67,12]}]}
```

**③ Topic** `enose/DAQ03/inference`
```json
{"device_id":"DAQ03","coffee_id":"C07","prediction":"Arabica","confidence":0.943,
 "temperature":31.8,"humidity":67.1,"inference_time_ms":84,"batch_id":"B02",
 "aliquot_id":"A04","measurement_id":"DAQ03_B02_C07_A04_M04",
 "model_version":"MLP-v3","fw_version":"1.4.2","seq":101,
 "timestamp":"2026-09-23T09:04:58+07:00"}
```

**④ Topic** `enose/DAQ03/measurement/stop`
```json
{"measurement_id":"DAQ03_B02_C07_A04_M04","daq_id":"DAQ03","ts_end":"2026-09-23T09:05:00+07:00","sample_count":4}
```

Log backend yang diharapkan:
```
rekaman dibuka: DAQ03_B02_C07_A04_M04 (kopi Some("C07"), device DAQ03)
samples rekaman DAQ03_B02_C07_A04_M04: +4 baris
inferensi DAQ03: Arabica (94.3%)
rekaman ditutup: DAQ03_B02_C07_A04_M04
```

### Uji ketangguhan bonus (buktikan fitur baru) — kirim pesan ② SEKALI LAGI
Yang diharapkan: log mencatat `samples rekaman …: +0 baris` (bukan +4) dan
tabel **tetap 4 baris** — INSERT IGNORE menolak duplikat secara diam-diam.
Ini bukti proteksi duplikat (modal uji T-16/T-17 nanti).

## Langkah 4 — Verifikasi di Workbench

```sql
SELECT name, daq_id, coffee_id, species, qc_flag, status,
       expected_count, actual_count
FROM enose_kopi.measurements;
-- target: DAQ03_B02_C07_A04_M04 | DAQ03 | C07 | Arabica | OK | done | 4 | 4
```
```sql
SELECT t_s, mq3_raw, mq3_v, temp_c, rh_pct
FROM enose_kopi.samples ORDER BY t_s;
-- target: 4 baris; mq3_v ± 0.0300 (120 × 4.096/32768 × 2);
--         temp_c 29.6, rh_pct 66.1 di semua baris
```
```sql
SELECT prediction, confidence, measurement_name, inference_time_ms
FROM enose_kopi.predictions;
-- target: Arabica | 0.943 | DAQ03_B02_C07_A04_M04 | 84
```
```sql
SELECT id, is_online, last_ip FROM enose_kopi.devices;
-- target: DAQ03 ada (is_online 1 karena pernah kirim pesan)
```

## Kriteria lulus B4a
- [ ] Keempat pesan tertelan; 4 log di atas muncul
- [ ] `measurements`: status `done`, expected 4, actual 4
- [ ] samples: 4 baris, volt terisi (≈0.0300 untuk mq3_v)
- [ ] Kirim ulang pesan ② → log `+0 baris`, tabel tetap 4 baris
- [ ] `predictions` berisi 1 baris inferensi

Setelah semua centang → screenshot, dan kita lanjut **B4b: REST API + export
CSV format §17 (header 22 kolom + measurement_metadata.csv)**.
