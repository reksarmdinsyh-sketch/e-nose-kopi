# 09 — B5: Kontrak Data v2.1 + Publisher Dummy v2

> Status: **siap uji 2026-09-27**.
> Dua deliverable dalam satu tahap (keputusan bersama, 27-Sep):
> 1. **Kontrak v2.1** — payload `samples` & `inference` membawa `schema`
>    (versi skema) dan `quality {warmed_up, features_in_range}`, mengikuti
>    Listing 7.1 modul IoT.
> 2. **Publisher dummy v2** (`simulator/`, Node.js) — pengganti sementara
>    alat DAQ Kelas A: memroduksi rekaman palsu ujung-ke-ujung terus-menerus.

---

## 1. Kenapa dua hal ini digabung?

Publisher adalah SATU-SATUNYA cara jujur menguji kontrak baru: menaikkan
skema di atas kertas tanpa ada yang mengirimkannya = angan-angan. Jadi urutan
B5: ubah kontrak → ubah backend → bikin pengirimnya → lihat datanya mengalir.

## 2. Perubahan Kontrak v2.0 → v2.1 (delta, bukan kontrak baru)

Semua aturan Kontrak v2 (docs/05 §4) tetap berlaku. Yang **ditambah**:

| Field | Di payload | Tipe | Arti |
|---|---|---|---|
| `schema` | `samples`, `inference` | string, mis. `"2.1"` | versi skema payload — penerima bisa memperingatkan kalau bertemu versi asing (uji evolusi skema, modul bab 20.5) |
| `quality.warmed_up` | `samples` (per batch), `inference` | bool | `false` = sensor belum melewati pemanasan → data/prediksi berstatus **degraded**, BUKAN disembunyikan (aturan modul: jangan tampilkan hasil sebelum stabil *apa adanya* — tampilkan DENGAN tanda) |
| `quality.features_in_range` | `samples`, `inference` | bool | `false` = fitur di luar rentang data latih model → prediksi tidak boleh dipercaya penuh → juga degraded |

Jaminan mundur: payload **v2.0 lawas (tanpa field baru) tetap diterima** —
kolom baru di DB bernilai NULL dan ditampilkan sebagai `-`. Inilah pola
evolusi skema yang aman: *hanya menambah, tidak mengubah arti yang lama*.

Contoh payload v2.1:

```json
// enose/DAQ03/samples
{"measurement_id":"DAQ03_B27_C07_A01_M01","daq_id":"DAQ03","seq":0,
 "schema":"2.1","quality":{"warmed_up":false,"features_in_range":true},
 "t0_s":0,"dt_s":1.0,
 "env":{"temp_c":29.4,"rh_pct":65.1,"dht_age_s":0.8},
 "rows":[{"t":0,"s":[118,33,-5,2038,1869,2980,64,11]}]}
```

```json
// enose/DAQ03/inference
{"device_id":"DAQ03","measurement_id":"DAQ03_B27_C07_A01_M01",
 "prediction":"Arabica","confidence":0.943,"inference_time_ms":84,
 "model_version":"dummy-clf-v2","fw_version":"sim-2.1.0","seq":15,
 "schema":"2.1","quality":{"warmed_up":true,"features_in_range":true},
 "timestamp":"2026-09-27T10:05:00+07:00"}
```

> Catatan istilah: `schema` (versi bentuk *payload*) ≠ `protocol_ver`
> (versi *prosedur ukur* handbook §16). Keduanya sengaja dipisah.

## 3. Migrasi database — ATURAN BARU PASC-INSIDEN 27-SEP

`schema_v2.sql` berisi `DROP TABLE` — **hanya untuk pemasangan pertama**.
Perubahan skema setelahnya WAJIB lewat file migrasi inkremental yang hanya
`ALTER`/menambah, tidak menghapus:

| File | Sifat | Kapan dijalankan |
|---|---|---|
| `schema_v2.sql` | DROP + CREATE (menghapus data!) | SEKALI saat setup awal. Jangan pernah lagi. |
| `migration_v21.sql` | ALTER tambah kolom/key (data aman) | SEKALI sekarang, untuk B5 |

Isi `migration_v21.sql`:
- `samples` + kolom `warmed_up`, `features_in_range` (kualitas batch berlaku
  untuk semua barisnya).
- `predictions` + kolom `schema_ver`, `warmed_up`, `features_in_range`,
  **plus `UNIQUE KEY (device_id, measurement_name, seq)`**.

Kunci unik terakhir itu menutup lubang yang kita temukan 27-Sep: pesan
inferensi yang terkirim dua kali (di MQTT QoS 1 *at-least-once*, duplikat itu
PASTI terjadi, bukan kecelakaan) kini terserap diam-diam oleh
`INSERT IGNORE` — konsumen idempoten, persis tuntunan modul.

Jalankan: Workbench → Open SQL Script → `migration_v21.sql` → ⚡ → refresh
SCHEMAS. Kalau tak sengaja kepencet ulang, error "Duplicate column" hanya
berarti migrasi sudah pernah jalan — abaikan.

## 4. Publisher dummy v2 (`simulator/publisher.js`, Node.js)

Kenapa Node.js: pustaka `mqtt.js` paling umum; Node.js toh akan terpasang
untuk React di B6 — satu toolchain dua keperluan, sekalian pemanasan JS.

### Yang disimulasikan (per sesi)
1. `measurement/start` — metadata induk lengkap; **Measurement_ID baru**
   tiap sesi (`M`/aliquot/kopi berputar, batch mengikuti tanggal; nomor sesi
   disimpan di `simulator/.state.json` supaya restart skrip tidak menabrak
   nama lama yang UNIQUE).
2. 15× `samples` @ QoS 1 — 60 "detik" rekaman (4 baris/pesan, jeda nyata
   1 dtk/pesan). Kurva sensor meniru respon nyata: baseline + naik mendekati
   jenuh + derau; **Arabika vs Robusta punya penguat aroma beda per kanal**
   → pola yang memang bisa dibedakan (Bab 19: array = pola, bukan
   konsentrasi).
3. `telemetry` ringan (menghidupkan halaman armada).
4. `inference` — sesi normal: tebakan benar ±92%, conf 85–97%;
   **tiap sesi ke-3 sengaja `degraded`**: `warmed_up=false`, conf 55–70%,
   drift ngawur → backend menandai `[DEGRADED]` di log & PDF.
5. `measurement/stop` — `sample_count` dicocokkan backend dengan hitungan
   nyata.
6. **Tidur dengan jeda ACAK (15–45 dtk)** sebelum sesi berikutnya.

Kenapa acak? Studi kasus banjir di modul: kalau semua alat bangun dari NTP
pada menit yang sama lalu publish serentak, broker/banjir lebar kolaps.
Fase publish diacak per device = obatnya. Di sini baru satu alat, tapi
polanya ditanam sejak simulator.

`status` retained online + **LWT offline** juga dipakai — matikan skrip
paksa (`Ctrl+C` dua kali / kill) dan armada tetap benar menandai offline
(ini wasiat broker, bukan pesan sopan).

### Menjalankan
```bash
cd simulator
npm install          # sekali: memasang pustaka mqtt (membaca package.json)
node publisher.js            # terus-menerus; Ctrl+C berhenti sopan
node publisher.js --once     # tepat 1 sesi — mode untuk uji cepat
node publisher.js --sessions 3
HURRY=1 node publisher.js    # tanpa jeda nyata (Linux/Git Bash)
```
Prasyarat: Mosquitto lokal jalan, backend `cargo run` jalan, migrasi
`migration_v21.sql` sudah dieksekusi.

### Bukti lulus yang dilihat
1. Log backend tiap sesi: `rekaman dibuka` → `samples … +4 baris` ×15 →
   `inferensi DAQ03: Arabica (94.2%)` (kadang `[DEGRADED]`) → `ditutup`.
2. PDF `GET /api/measurements/{id}/report.pdf`: kolom **Kualitas** di
   bagian 3 — `OK` / `DEGRADED` / `-`.
3. Uji idempoten: publish pesan `inference` yang sama dua kali (MQTTX) →
   log kedua berbunyi `duplikat → terserap (idempoten)`, DB tidak ganda.
4. Uji evolusi skema: publish `samples` tanpa field `schema` (payload v2.0
   lama dari B4b) → tetap diterima (kolom kualitas NULL).

## 5. File yang berubah/ditambah di B5

| File | Peran |
|---|---|
| `backend/migration_v21.sql` | **baru** — migrasi v2.1 (ALTER saja) |
| `backend/src/models.rs` | + `QualityFlags`, `schema`, `quality`; konstanta `SCHEMA_VER` |
| `backend/src/db.rs` | simpan kolom baru; `record_inference` → `INSERT IGNORE` + kabar duplikat |
| `backend/src/mqtt_ingest.rs` | log `[DEGRADED]`, log duplikat inferensi, peringatan versi skema asing |
| `backend/src/report.rs` | kolom `Kualitas` pada tabel prediksi |
| `simulator/package.json` | **baru** — deklarasi pustaka (`mqtt`) |
| `simulator/publisher.js` | **baru** — simulator alat DAQ |
| `docs/09-…` (file ini) | panduan tahap |
