# 05 — Analisis Handbook Kelas A & Kontrak v2 (2026-09-22)

Sumber: `Instruksi_CBP_Smart_Coffee_ENose_IoT5A.pdf` — Project Handbook resmi
Kelas 5A (Dosen: Ahmad Radhy, Teknik Instrumentasi ITS, v1.0 Sep 2026).
Dokumen ini MEMPERBARUI detail yang selama ini kita pegang dari info lisan
(nama sesi, durasi, laju) — kalau bertentangan, **handbook menang**.

---

## 1. Yang SUDAH searah (validasi arsitektur kita)

| Keputusan kita | Handbook |
|---|---|
| Firmware **Rust** di ESP32-S3 (esp-rs/ESP-IDF) | §8/§26: "Firmware: Embedded Rust" ✔ (R0 kita = fondasi persis) |
| ESP32-**S3** N8R2 | Platform: DAQ ESP32-S3 + 2× ADS1115 ✔ |
| MQTT sebagai transport, QoS 1, **retained status + LWT** offline | §27.3: telemetri+status retained+LWT; QoS 1 untuk inferensi ✔ (kita QoS 1 seragam — lebih ketat, tak masalah) |
| Prefix topic `enose/{device_id}/…` | §27.3 persis sama ✔ |
| Dashboard multi-device (armada) | §28.3: wajib menampilkan ≥2 perangkat; M12: data dari ≥2 perangkat ✔ |
| Integrasi model: FFI komponen C/C++ (bukan Arduino) | §26.2 opsi A/B — persis rekomendasi kita ✔ |
| Cloud menyimpan telemetri+prediksi; REST export | §27 + struktur dataset ✔ |
| `seq` di payload batch (deteksi paket hilang) | §27.1/§27.4: "seq untuk mendeteksi paket hilang"; T-16 ≥100 paket ≥99% ✔ |

Artinya: yang kita bangun selama tiga minggu ini **tidak ada yang salah arah** —
tinggal presisi detailnya dinaikkan ke standar handbook.

## 2. Perbedaan yang HARUS diubah (dari info lisan → handbook)

| Aspek | Info lisan (kemarin) | Handbook (benar) |
|---|---|---|
| Identitas perangkat | `ENose_1..5` | **`DAQ1..DAQ5`** (`DAQnn`, dua digit) |
| Sampel kopi | 5 jenis × kelompok | **18 sampel berbeda**, `C01–C18` + referensi **`R00`** |
| Massa sampel | 100 g | **aliquot 10 g** (bulk 100 g milik kelompok) |
| Pemanasan | — | **300 s (5 menit)**, lalu rekam |
| Durasi rekam | 300 s | **500 detik** |
| Laju sampling | ±4 Hz | **1 Hz** (jitter 1000 ms ±50 ms; ±500 baris/rekaman) |
| ADC | internal (0–4095) | **ADS1115 16-bit I2C** (raw signed + konversi volt) |
| Sensor tambahan | 8 gas saja | 8 gas **+ DHT22** (temp_c, rh_pct, dht_age_s) |
| Penamaan sesi | `Kel1_A_R1_ENose_1` | **`DAQnn_Bnn_Cnn_Ann_Mnn`** (mis. `DAQ03_B02_C07_A04_M04`) |
| Batch | (sebutan umum) | **B1–B4**, sampel selalu berputar antar DAQ (matriks §16.4) |
| Topic prediksi | `…/telemetry` | **`enose/{dev}/inference`** (telemetry = T/RH/status sensor) |
| Broker | anonymous (sementara) | **MINIMAL user/pass** (§27.3), TLS bila didukung |
| Waktu | belum dibahas | **NTP sync saat boot**, ISO 8601 + zona |
| Offline | reconnect loop | **antrian lokal** (simpan saat putus, kirim ulang) |

## 3. Standar data Kelas A yang HARus kita hormati (§17)

- **CSV mentah per rekaman** (1 file per `Measurement_ID`, folder `01_raw_data/`
  READ-ONLY), header **21 kolom** PERSIS (dikoreksi 23-09: awalnya tertulis
  22, hitungan benar 2 waktu + 8 raw + 8 volt + 3 lingkungan = 21):
  `t_s,timestamp,mq3_raw,…,tgs2620_raw,mq3_v,…,tgs2620_v,temp_c,rh_pct,dht_age_s`
- **Metadata induk** `02_metadata/measurement_metadata.csv` (±25 kolom:
  Measurement/DAQ/Batch/Group/Coffee/Aliquot_ID, Species Arabica/Robusta,
  Bean_State, Mass_g, Room_T/RH, Warmup_min, Heating_s=300, Duration_s=500,
  Fs_Hz=1, PGA_FSR_V, Divider_Ratio, Protocol_Ver, Operator, QC_Flag
  OK/SUSPECT/REJECT, Notes, checksum terpisah di checksums.txt).
- Kelas model = **Species** (Arabica/Robusta; klasifikasi bertingkat L1–L3).

**Peluang emas untuk kita**: backend Kelas C dapat **menghasilkan dua file
persis format di atas** dari data yang mengalir lewat MQTT — jembatan sah dari
"cloud" ke paket dataset Kelas A (dan ke Edge Impulse). Ini menaikkan nilai
sistem kita dari "sekadar lewat" menjadi "tulang punggung dataset".

## 4. Kontrak Data v2 — delta konkret (menggantikan detail 04 yang usang)

### MQTT (topic tetap prefix `enose/`)
| Topic | Isi | QoS |
|---|---|---|
| `enose/{daq}/measurement/start` | metadata rekaman baru (nama = `DAQnn_Bnn_Cnn_Ann_Mnn` + field induk §17.3) | 1 |
| `enose/{daq}/samples` | batch mentah (1 Hz → 1 sampel/pesan boleh; batch 4 untuk efisiensi) sekarang menyertakan `v` (volt) + `temp_c`/`rh_pct`/`dht_age_s` | 1 |
| `enose/{daq}/measurement/stop` | tutup rekaman + count | 1 |
| `enose/{daq}/inference` | **prediksi model** (payload minimal §27.1) | 1 |
| `enose/{daq}/telemetry` | T/RH + kesehatan sensor periodik | 0 |
| `enose/{daq}/status` | retained + LWT (online, fw_version, ip) | 1 retained |

Payload `inference` (§27.1 + anjurkan tambahan):
```json
{"device_id":"DAQ03","coffee_id":"C07","prediction":"Arabica","confidence":0.943,
 "temperature":31.8,"humidity":67.1,"inference_time_ms":84,"batch_id":"B02",
 "aliquot_id":"A04","measurement_id":"DAQ03_B02_C07_A04_M04",
 "model_version":"MLP-v3","fw_version":"1.4.2","seq":101,
 "timestamp":"2026-10-07T13:32:25+07:00"}
```

### Skema MySQL v2 (revisi `schema.sql` — migrasi terpisah)
1. `devices`: id menjadi `DAQ03` dsb (kolom tetap).
2. `sessions` → **`measurements`**: name = Measurement_ID (UNIQUE); kolom
   bertambah mengikuti §17.3 (daq/batch/group/coffee/aliquot/species/bean_state/
   mass_g/room_t/rh/warmup/heating_s=300/duration_s=500/fs_hz=1/pga_fsr/
   divider/protocol_ver/operator/qc_flag/notes/sha256 nullable).
3. `samples`: nilai mentah **SMALLINT SIGNED** (ADS1115) + kolom volt `_v`
   (FLOAT) + `temp_c`,`rh_pct`,`dht_age_s`; indeks tetap `(measurement_id,t_ms)`.
4. `predictions`: tambah `coffee_id, batch_id, aliquot_id, measurement_id,
   inference_time_ms`; kelas = nama spesies.
5. *(opsional)* `files_log`(measurement_id, kind, sha256) — untuk checksums.txt.

### REST/Export v2 (B4 berubah sasaran)
- `GET /api/measurements…` (list/filter per daq/batch/coffee/qc_flag).
- `GET /api/measurements/{id}.csv` → CSV mentah **header persis §17.4**,
  nama file `DAQnn_Bnn_Cnn_Ann_Mnn.csv`.
- `GET /api/report/metadata.csv` → format `measurement_metadata.csv` utuh.
- `GET /api/predictions…`, `/api/stats/…` (evaluasi kelas C tetap).

## 5. Aturan dashboard baru dari handbook (§28) — masuk backlog frontend
- Panel wajib: Real-time (prediksi+confidence+T/RH+device+timestamp +
  **indikator "data basi"** bila > ambang), Historical (tren sensor, riwayat
  prediksi/confidence, filter device/waktu/kelas), System performance
  (**distribusi** latensi inferensi & komunikasi).
- **DILARANG menampilkan "accuracy" untuk satu inferensi** (§28.2, Larangan 14) —
  accuracy hanya di panel informasi model ("Model MLP-v3, Macro-F1 (GroupKFold)
  = 0,81 ± 0,07"). Confidence boleh, ditandai visual bila rendah.
- Target keandalan demo: T-18 data tampil **< 5 s** setelah publikasi;
  ≥ 2 perangkat (M12).

## 6. PR teknis yang lahir dari handbook (urutan kerja)
1. Broker Mosquitto **user+password** (file password; HAPUS anonymous) sebelum
   ada alat asli connect; kredensial di `.env`, dilarang di repo (§27.3 +
   aturan repo).
2. Firmware R1+: **NTP sync saat boot** (§27.3/T-checklist) sebelum publish
   timestamp absolut.
3. Firmware: **antrian offline sederhana** (buffer pesan saat putus, kirim
   ulang saat pulih) — T-15/reliability. Bisa bertahap (ring buffer RAM dulu).
4. `seq` pada SEMUA payload (sudah ada di samples; tambah di inference).
5. Uji penerimaan yang sudah tertulis tinggal dijalankan: T-15 reconnect 60 s,
   T-16 ≥100 paket ≥99 %, T-17 integritas kirim-vs-tersimpan, T-18 <5 s.
6. TLS broker: fase Azure saja (lokal tidak perlu).

## 7. Kalender handbook vs jadwal kita (16 minggu semester)
- Pekan 6–9: **M5 akuisisi data (Batch B1–B4)** ≈ mulai pertengahan Oktober
  2026. Backend kita HARUS siap menelan rekaman sebelum itu → target: B4–B6
  (REST + export format §17) selesai September, integrasi awal Oktober.
- Pekan 14: M12 IoT & dashboard (data ≥2 alat tampil).
- Pekan 16: M14 demonstrasi end-to-end + technical defense.
- Posisi kita 22-09: M1–M3 wilayah Kelas A; trek kita masih di depan kurva.

## 8. Dibawa ke koordinasi Kelas A (pertanyaan terbuka)
1. Jalur data sampling ke cloud kita: **streaming MQTT** (backend yang
   menghasilkan CSV §17.4 + metadata.csv untuk mereka) atau mereka menempuh
   file CSV dari alat → lalu diunggah ke sistem kita? Kusarankan opsi pertama
   bila tooling mereka mampu publish; kalau tidak, kita buat endpoint unggah
   CSV (impor) — keduanya bermuara ke tabel yang sama.
2. Siapa mengisi metadata manual (Operator, Room_T/RH, massa aktual, Notes)?
   (Usulan: form kecil saat `measurement/start` dibuat tooling mereka.)
3. Kredensial broker dibagi bagaimana (akun per DAQ1–5 + akun backend)?
4. ~~Proyek Edge Impulse: akun/organisasi bersama dibuat siapa~~ **TERJAWAB
   (2026-09-23): proyek bersama dibuat oleh pihak Kelas A** — kita tinggal minta
   akses undangan & memastikan format ekspor CSV kita cocok untuk impor mereka.
