# 08 — Review Modul IoT Technology vs Proyek E-Nose Kopi (2026-09-23)

Sumber: `main.pdf` — Teaching Module **IoT Technology** (Dept. Teknik
Instrumentasi, Fakultas Vokasi, ITS, 2026–2027, v1.0 Sep 2026, 128 hal,
20 bab, Bahasa Inggris). Modul ini teman resmi handbook CBP — handbok proyek
(Instruksi CBP) meminjam banyak polanya (matriks uji T-xx, aturan dashboard,
payload §27) dari kerangka modul ini.

Prinsip review: modul = acuan utama; hal dari luar modul diberi label
**(interpretasi tambahan)**.

---

## A. Gambaran Singkat Modul

Modul pengantar IoT tingkat menengah-lanjut untuk mahasiswa teknik. Gaya
mengajarnya **bukan demo alat, melainkan penalaran rekayasa**: setiap klaim
teknis wajib punya sumber terverifikasi (nilai dari datasheet/vendor, bukan
blog), setiap desain dipertanyakan harganya (akurasi/latensi/energi/
keandalan), dan setiap laporan wajib menulis keterbatasan. Disiplin khasnya:
tanda `[REQUIRES VERIFICATION]` di mana pun angka harus dicek ke datasheet.

Bab dipetakan: I fondasi (1–4) · II sistem & jaringan (5–9) · III perangkat
(10–14) · IV desain sistem (15–18) · V integrasi tematik & proyek (19–20).

## B. Materi Modul yang Relevan dengan Proyek

| Bab | Konsep utama | Relevansi dengan proyek kita |
|---|---|---|
| 1.5 | Tangga sistem: Instrumentasi→Digital→Telemetry→M2M→IoT→**Intelligent IoT** | Kita ada di anak tangga teratas: "yang dikirim bukan deret mentah, tapi kesimpulan" |
| 7 | Rantai infrastruktur **Sensor→Edge→Gateway→Cloud→Application**; MQTT (QoS, persistent session, LWT); aturan topic; payload Listing 7.1 | **Inti kontrak data kita** |
| 10 | Sensor & efek beban (Eq 10.2 divider) | Dasar rangkaian DAQ (wilayah Kelas A) |
| 12 | ESP32-S3, **ADC eksternal 16-bit ADS1115**, daftar LPWAN, **embedded Rust** | Trek firmware R1 kita |
| 13 | UART/SPI/I2C/RS-485/CAN | Peralatan berpikir; I2C dipakai ADS1115 |
| 15 | Alur desain; **Kebutuhan-yang-bisa-diuji**; **matriks uji T-01…T-08** | Pola checklist kita & T-checklist handbook |
| 16 | Pipeline data; **7 item metadata minimum**; tabel penempatan edge/fog/cloud; aturan simpan RAW | **Skema DB & arsitektur backend kita** |
| 17 | Edge AI diagram; TinyML; **budget MAC/memori**; **parity testing** | Trek model Kelas A + FFI kita |
| 18 | Mode gagal; keamanan (auth/enkripsi/kunci); skalabilitas berhitung; **4 pertanyaan fail-safe**; studi kasus banjir-NTP | PR keandalan kita |
| **19** | **Smart Coffee E-Nose sebagai integrator seluruh modul** | Referensi utama proyek |
| 20 | 7 proyek + aturan laporan | **Project 5 ≈ peran Kelas C; Project 7 ≈ peran Kelas A** |

## C. Arsitektur IoT Menurut Modul

Rantai logis (bukan fisik): **Sensor → Edge → Gateway → Cloud → Application**.
Peran per fungsi (Bab 7.1):
- **Sensor node**: transduksi + akuisisi. Metrik: akurasi, daya, stabilitas.
- **Edge device**: preprocessing + **inferensi**. Metrik: latensi, jejak memori.
- **Gateway**: terjemahan protokol + **buffer** saat putus. Metrik: ketersediaan, kapasitas buffer.
- **Broker**: memisahkan publisher dari subscriber (pub/sub). Metrik: laju pesan, jumlah koneksi.
- **Database**: time-series + **metadata**. Metrik: laju tulis, kueri rentang waktu.

Modul menegaskan: fungsi boleh berbagi satu papan (edge+gateway) atau satu
fungsi tersebar di banyak perangkat — **yang wajib jelas adalah tanggung
jawabnya, bukan jumlah kotaknya**.

Alur khas yang diajarkan (Bab 19.5): **hasil klasifikasi** yang menyeberang
jaringan; data mentah disimpan lokal untuk audit/retraining (Edge AI:
`Sensor → Edge → Prediction → Cloud (ringkasan saja)`).

## D. Alur Komunikasi Menurut Modul

Pipeline (Bab 16.1):
`Sensing → Acquisition → Preprocessing → Transmission → Storage → Analytics → Visualization → Decision`
Aturan turunannya: sampling menentukan langit-langit informasi; preprocessing
sebelum penyimpanan bersifat IRREVERSIBLE (simpan RAW, filter nanti); metadata
minimum 7 item (identitas device/kanal, versi skema+firmware, timestamp sumber,
parameter akuisisi, status kalibrasi, kondisi lingkungan, quality flags).

Aturan payload (Bab 7.5 + Listing 7.1): topic = identitas (jangan menyandi
nilai), payload membawa **`schema` (versi), `device_id`, `ts_source`, `seq`,
bacaan, dan `quality` flags**.

## E. Perbandingan dengan Rancangan Proyek

| Bagian | Rancangan kita (Kontrak v2) | Menurut modul | Penyesuaian? | Keterangan |
|---|---|---|---|---|
| Arsitektur | Sensor array → **ESP32-S3 = DAQ+Edge** → broker Mosquitto → backend → MySQL → REST → dashboard | Sensor→Edge→Gateway→Cloud→Application (logis) | **Sesuai** | Pemetaan fisik kita sah — modul mengizinkan fungsi bergabung; laptop/Azure kita = Gateway+Cloud |
| Protokol | MQTT QoS 1 + retained status + **LWT** | MQTT dianjurkan untuk telemetri banyak-node; QoS, persistent session, LWT disebut tiga fitur terpenting | **Sesuai** | Validasi pilihan kita |
| Penamaan topic | `enose/{daq}/{kanal}` — nilai tidak disandi di topic | Hierarki umum→khusus; topic=identitas | **Sesuai** | — |
| Payload per pesan | `device_id`/`daq_id`, `seq`, timestamp, fw_version; `protocol_ver` HANYA di measurement/start | Listing 7.1: **`schema` versi di TIAP payload** + `quality` flags | **PERLU penyesuaian kecil** | PR v2.1: tambah `schema` (atau kirim `protocol_ver`) + `quality{warmed_up, features_in_range}` di payload samples/inference (lihat §PR di bawah) |
| Penyimpanan | RAW tersimpan 1:1, volt dihitung saat ingest; tak pernah ditimpa (INSERT IGNORE) | Simpan RAW; koreksi = versi baru; indeks utama = waktu | **Sesuai** | Anti-duplikat kita selaras "ordering restored WITHOUT duplication" |
| Metadata | Tabel measurements ≈ 25 kolom (skema, fw, ts, parameter akuisisi, lingkungan, qc_flag) | 7 item minimum | **Sesuai** (satu gap kecil: `calib_age`/umur kalibrasi belum ada — opsional, nanti) | Handbook §17.3 sudah menutup sebagian besar |
| Letak komputasi | Preprocess+inferensi **di edge (ESP32)**; storage/analytics **di cloud** | Edge: preprocessing, ekstraksi fitur, inferensi ringan ✓; Cloud: training, riwayat, analitik lintas-alat ✓ | **Sesuai** | Persis tabel penempatan Bab 16.3 |
| Aliran data mentah | **RAW ikut diforward** ke cloud (kebutuhan dataset Kelas A) | Baku modul (Bab 19.5): hanya HASIL yang dipublish; RAW lokal | **BEDA — disengaja & bisa dipertahankan** | Alasan: backend kita = tulang punggung dataset kelas (export §17). Laju 1 Hz × payload kecil + batching (Bab 7.4: batching menghemat energi) membuat deviasi ini layak secara rekayasa. RAW tetap diretain lokal? (PR firmware: simpan SD/flash cadangan — opsional). Laporkan sebagai keputusan desain, jangan disembunyikan |
| Keandalan | Reconnect + antrian offline (PR); dedup UNIQUE; indikator data basi di dashboard | 4 pertanyaan fail-safe: buffer berapa lama? ordering & dedup? operator tahu mode degraded? | **Sesuai**; satu PR lahir: studi kasus **banjir menit-NTP** — saat ≥2 DAQ hidup, acak fase publish (offset deterministik dari device_id, Bab 18.1/18.4) | — |
| Keamanan | Broker user/pass (PR), kredensial per DAQ, TLS saat Azure | Device authentication = syarat; kunci dikelola siklus hidup | **Sesuai arah** | TLS = fase Azure (sudah di rencana) |
| Skalabilitas | 5 DAQ × 1 Hz = sepele (λ≈0.08 msg/s, jauh di bawah batas broker) | Hitung λ=N/Tr, W=λ·c, B=λ·Td·s | **Sesuai** | Angka kecil ini bagus ditulis di laporan (E.18.1) |
| Model/TinyML | FFI C/C++ (esp-sr/Edge Impulse export) | Kuantisasi 8-bit; **parity testing wajib**; parameter preprocessing = konstanta firmware | **PR untuk trek model** | Tambahkan 3 checklist ini ke rencana integrasi model (nanti) |
| Klaim/dashboard | confidence ≠ accuracy; panel model menampilkan CI; indikator data basi | Bab 19.5: menamai confidence sebagai "accuracy" = category error (Bab 5) | **Sesuai** | Handbook §28 mewarisi aturan ini persis |

## F. Smart Coffee E-Nose (Bab 19 — cermin proyek kita)

Rantai sistem menurut modul:
`Coffee Sample → E-Nose Sensor Array → DAQ → ESP32-S3 → Signal Processing → TinyML → Coffee Aroma Classification → MQTT → Cloud → Dashboard`

Prinsip inti yang diambil:
1. **Array = penghasil pola, bukan alat ukur senyawa.** Sensor metal-oxide
   cross-sensitive → klaim yang sah adalah *membedakan kelas*, **bukan**
   mengukur konsentrasi senyawa. (Aturan bahasa laporan!)
2. **Variabel pengacau wajib dikendalikan**: massa/ukuran giling/suhu seragam;
   **urutan pengukuran diacak** (kalau tidak, model mencontek suhu ruangan);
   warm-up wajib & bacaan pra-stabil diberi flag; suhu/RH ruang dicatat sebagai
   kovariat. → Sebagian besar sudah diatur handbook CBP (aliquot 10 g, FSR
   seragam, R00 referensi) — **disiplin ini datangnya dari modul Bab 19.3**.
3. **Tidak publish hasil sebelum kualitas terpenuhi** (Listing 19.1): kalau
   belum warm-up / fitur out-of-range → kirim status "degraded", bukan hasil.
4. **Fitur kurva**: steady-state, slope awal, area bawah kurva, **rasio antar
   sensor** (menetralkan intensitas). → Bahan fitur Kelas A.
5. Studi kasus "100% accuracy menyesatkan": **session-level leakage** — split
   data harus per sesi/batch (handbook menyebut GroupKFold — selaras).
6. Tabel 19.1 memetakan tiap tahap rantai ke bab modul; **MP-19 & Project
   20.7** = gambar lengkap proyek kelas; **Project 20.5** (Sensor, MQTT,
   Dashboard) persis peran Kelas C: *storing subscriber, DB time-series,
   dashboard dengan indikator degraded, uji evolusi skema*.

## G. Materi yang Perlu Dikuasai untuk Proyek

**Wajib dipahami** (dipakai langsung/akan diuji di defense):
- Bab 7 (MQTT, topic, Listing 7.1) — kontrak data kita lahir dari sini.
- Bab 16 (pipeline, metadata, penempatan edge/cloud) — arsitektur backend.
- Bab 19 (E-Nose) — referensi utama + aturan klaim.
- Bab 15 §15.2/15.5 (requirement bisa-diuji + matriks T) — pola ceklist kita.
- Bab 17 §17.3/17.5 (workflow TinyML + parity testing) — fase model nanti.
- Bab 18 §18.1–18.4 (mode gagal + 4 pertanyaan fail-safe) — jawaban defense.

**Perlu dipahami** (membantu konteks):
- Bab 12 (ESP32-S3 + ADS1115 + embedded Rust) — trek firmware R1.
- Bab 20.5 & 20.7 + 20.8 (aturan laporan) — panduan penulisan rubrik.
- Bab 10 (sensor/divider) & Bab 13 (I2C) — koordinasi dengan Kelas A.
- Bab 1.5 (tangga IoT) — buat kalimat pembuka laporan/presentasi.

**Bisa dipelajari belakangan** (belum dipakai):
- Bab 9 (mesh), Bab 11 (PLC), Bab 13 bagian RS-485/CAN, Bab 14 (studi kasus
  industri), LoRa/NB-IoT/satellite di Bab 12. Alasan: tidak ada di rantaiku;
  modul sendiri membingkainya sebagai pilihan konektivitas, bukan keharusan.

## H. Istilah Penting (bahasa sederhana, konteks proyek)

| Istilah | Arti singkat di proyek kita |
|---|---|
| Broker | "Kantor pos" MQTT (Mosquitto) — pemisah pengirim & penerima |
| Publish/Subscribe | Alat KIRIM pesan ke topic; backend LANGGANAN topic — keduanya tak perlu kenal langsung |
| QoS 1 | Pesan dijamin sampai minimal sekali (boleh dobel → itu sebabnya kita punya INSERT IGNORE) |
| LWT | "Surat wasiat" alat: broker otomatis mengabari kalau alat mati mendadak |
| Retained | Pesan terakhir disimpan broker; penonton baru langsung tahu status terakhir |
| Topic scheme | Aturan penamaan alamat pesan (`enose/DAQ03/samples`) |
| Schema version | Nomor versi format payload (`schema`/`protocol_ver`) — agar perubahan format tak merusak sistem |
| seq | Nomor urut pesan — mendeteksi paket hilang (T-16) |
| Edge (device) | SI alat (ESP32-S3) yang membersihkan data & menjalankan model di lokasi |
| Gateway/Cloud | Jembatan + otak pusat: broker, database, API, dashboard |
| TinyML | Menjalankan model ML di mikrokontroler (ESP32-S3) |
| Quantisation | Memampatkan bobot model 32-bit→8-bit (4× lebih kecil) |
| Parity testing | Membandingkan output model di laptop vs di ESP32 pada input sama — wajib sebelum percaya akurasi lapangan |
| Quality flags | Tanda "boleh percaya/belum": warmed_up, features_in_range |
| PLR | Packet Loss Rate — persen pesan hilang |
| Confounding variable | Variabel pengacau (suhu ruang, urutan ukur) yang bisa membohongi model |
| Session-level leakage | Kebocoran data latih-uji lewat sesi yang sama → akurasi palsu tinggi |
| Degraded mode | Mode "sebagian rusak" yang HARUS terlihat operator (bukan diam-diam) |
| Fail-safe | Sistem tetap aman saat komponennya gagal |
| Raw vs processed | Mentah (disimpan utuh) vs olahan (boleh dihitung ulang kapan saja) |

## I. PR yang lahir dari review (Kontrak v2.1 — usulan)

1. **Payload**: tambahkan `schema` (versi kontrak, mis. `"enose/2.1"`) pada
   payload samples & inference + `quality` object (`warmed_up`,
   `features_in_range`) di inference. Implikasi: `models.rs` + kolom DB kecil;
   parsing toleran-absen (Option) → backward compatible dengan data uji lama.
2. **Firmware (nanti R1)**: publish dengan **offset acak-deterministik** dari
   device_id (mitigasi banjir menit-NTP, kasus Bab 18.1).
3. **Checklist trek model** (saat R3 integrasi): kuantisasi 8-bit, **parity
   testing ≥50 sampel**, parameter preprocessing = konstanta firmware, split
   CV per sesi/batch (validation protocol TERTULIS).
4. **PR opsional**: kolom `calib_age_days` di metadata (item 5/7 metadata modul).
5. **Laporan**: tulis keputusan "RAW diforward ke cloud" sebagai deviasi sadar
   dari Bab 19.5 beserta perhitungan bebannya; tulis λ/W/B untuk armada kita.

## J. Kesimpulan Praktis

**Ubah**: hampir tidak ada yang struktural — hanya amandemen payload (schema +
quality flags, PR 1) dan dua kebiasaan kecil (offset publish, parity testing
checklist). **Pertahankan**: arsitektur rantai, MQTT QoS/LWT/retained, simpan
RAW tanpa timpa, dedup UNIQUE, metadata 20-an kolom, pemisahan edge/cloud,
aturan bahasa "diskriminasi kelas, bukan konsentrasi", confidence≠accuracy.
**Pahami lebih dalam**: Bab 7 + 16 + 19 (baca langsung), Bab 15 matriks uji,
Bab 18 empat pertanyaan — lima hal itu nyaris pasti ditanyakan di defense.
