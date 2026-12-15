# Catatan untuk 5A Kelompok 7 — menyambungkan firmware ke platform 5C

Dari: 5C Kelompok 7 · Untuk: 5A Kelompok 7 (repo `Coffee-Enose-IoT-Project`)
Dasar: Panduan Penugasan IoT 5A & 5C, Bagian 9–10 dan Lampiran A–B.
Kontrak lengkap: `kontrak/kontrak_mqtt_v1.0.md` dan `kontrak/kontrak_ota_v1.0.md`
(masih **draf** — mohon dibaca dan dikoreksi sebelum kita bekukan di M2).

**Tenggat laporan: 18 Desember 2026.**

---

## 1. Ringkasan: apa yang perlu diubah di firmware

Firmware kalian (Rust no_std, esp-hal + embassy, rust-mqtt, esp-hal-ota) sudah
sesuai jalur yang diminta panduan. Yang berubah hanya **tujuan dan format pesan**:

| Bagian | Sekarang (ThingsBoard) | Menjadi (kontrak v1.0) |
|---|---|---|
| Broker | `thingsboard.cloud` | `85.211.192.117:1883` (TLS 8883 menyusul) |
| Login MQTT | token ThingsBoard | username **`g07-b01`** + kata sandi (dikirim 5C secara pribadi, **bukan** di grup/repo) |
| Topik telemetri | `v1/devices/me/telemetry` | `iot5/kel-07/g07-b01/telemetry/{raw,health,inference}` |
| Isi pesan | nilai sensor saja | + 9 medan wajib (lihat §3) |
| QoS | 0 | `raw` 0; `inference`, `health`, `alarm`, `ota/*`, `state/online` 1 |
| Daring/luring | — | `state/online` retained + **pesan wasiat (LWT)** |
| OTA | `v2/fw/request/...` + CRC32 | `ota/offer` + `ota/chunk` + `ota/ack` + `ota/status`, SHA-256, 10 keadaan |
| Rollback | belum | uji mandiri → `ota_mark_app_valid()` / `ota_mark_app_invalid_rollback()` |

## 2. Prioritas (supaya ada yang bisa dibuktikan sebelum 18 Des)

1. **Telemetri + state/online** (perkiraan 1–2 hari) → membuka uji I2 (30 menit telemetri), dasbor tiga keadaan, bukti dedup.
2. **OTA protokol baru + rollback** → T-OTA-01..07, uji I3/I4. Logika tulis flash kalian bisa dipakai ulang.
3. **Inferensi** (model dari dataset UCI, mode *replay*) → bila sempat. Bila belum, laporkan jujur sebagai butir terbuka.

## 3. Medan wajib di setiap pesan

```json
"schema_version": "1.0",
"device_id": "g07-b01",
"msg_id": "g07-b01-<boot_count>-<penghitung>",
"ts": "2026-12-10T08:30:00Z",
"ts_sync": true,
"uptime_ms": 123456,
"fw_version": "1.0.0",
"mode": "live",
"synthetic": false
```

- `msg_id` harus unik per perangkat **termasuk setelah reboot** → simpan `boot_count` di NVS dan naikkan tiap boot.
- `ts` UTC berakhiran `Z`. Kalau jam belum sinkron (belum SNTP), kirim `"ts": "1970-01-01T00:00:00Z"` dan **`"ts_sync": false`**. Platform akan memakai waktu terima. Jangan mengirim waktu palsu.
- `ota/status` dan `ota/ack` boleh tanpa `fw_version` dan `mode`.

## 4. Contoh pesan untuk `g07-b01`

### `iot5/kel-07/g07-b01/telemetry/raw` (QoS 0, ≤ 10/detik; sekarang tiap 5 detik sudah cukup)

```json
{"schema_version":"1.0","device_id":"g07-b01","msg_id":"g07-b01-12-0000451","ts":"1970-01-01T00:00:00Z","ts_sync":false,"uptime_ms":61000,"fw_version":"1.0.0","mode":"live","synthetic":false,
 "kanal":["s00","s01","s02","s03","s04","s05","s06","s07"],
 "nilai_adc":[11873,10422,9981,12210,8740,9312,10055,9500],
 "nilai_satuan":"LSB",
 "resistansi_kohm":null,
 "suhu_c":27.4,"kelembapan_rh":64.0}
```

> **Ketetapan I1 (15 Des 2026):** kanal mengikuti dataset D1, yaitu 16 sensor
> `s01`–`s16` urut naik. Mode `replay` **tidak** menerbitkan `telemetry/raw`.
> Contoh 8 kanal ADS1115 di atas hanya ilustrasi untuk mode `live` kelak; daftar
> kanal `live` dikabarkan 5A sebelum dipakai (kontrak MQTT §11).

`nilai_adc` adalah hitungan mentah ADS1115 (bilangan bulat). Kalau kalian ingin
juga mengirim tegangan, tambahkan medan `"tegangan_v":[...]`. Medan tambahan
tidak membuat pesan ditolak.

### `iot5/kel-07/g07-b01/telemetry/health` (QoS 1, 1/menit)

```json
{...9 medan wajib..., "heap_bebas_byte":152000, "rssi_dbm":-61, "reconnect_count":0,
 "publish_gagal_count":0, "reset_reason":"POWERON", "slot_aktif":"A"}
```

`slot_aktif`: `get_currently_booted_partition()` dari esp-hal-ota, `0` → `"A"`, `1` → `"B"`.

### `iot5/kel-07/g07-b01/state/online` (QoS 1, **retained**)

- Saat tersambung: `{...9 medan..., "status":"online","alasan":"boot","slot_aktif":"A"}`
- **Pesan wasiat (LWT)** yang didaftarkan di `ClientConfig` rust-mqtt sebelum `connect`:
  `{...9 medan..., "status":"offline","alasan":"will","slot_aktif":"A"}` dengan `msg_id` baru setiap sambungan (mis. `g07-b01-12-will-3`).
- Sebelum memutus dengan sengaja: `{..., "status":"offline","alasan":"shutdown"}`.

### `iot5/kel-07/g07-b01/telemetry/inference` (QoS 1, ≤ 1/detik) — setelah model ada

Klasifikasi:
```json
{...9 medan..., "mode":"replay", "model_id":"P2-v1", "model_sha256":"<64 hex>", "tugas":"klasifikasi",
 "label":"etanol", "label_idx":0, "skor":[0.91,0.02,0.03,0.01,0.02,0.01], "nilai":null, "nilai_satuan":null,
 "latensi_inferensi_us":1830, "sumber_cuplikan":"D2:batch08:baris00012"}
```
Regresi: `"label":null, "label_idx":null, "skor":null, "nilai":{"etilena":12.5,"co":80.1}, "nilai_satuan":"ppm"`.

`label` hanya huruf kecil, angka, `_`, `-`, dan `.` (contoh sah: `ace-0.1-eth-0.3`), maksimal 32 karakter. Karakter lain (spasi, huruf besar, `\`, `{}`, `$`) membuat pesan ditolak.

## 5. OTA dengan esp-hal-ota 0.4.1

Server 5C menerbitkan **manifes** di `iot5/kel-07/g07-b01/ota/offer`, lalu,
setelah perangkat melaporkan `DOWNLOADING`, **potongan** di `.../ota/chunk`
(base64, 2048 byte mentah, 20 potongan/detik). Manifes juga membawa `fw_crc32`
supaya bisa langsung dipakai di `ota.ota_begin(fw_size_byte, fw_crc32)`.

Karena `ota_write_chunk()` menulis **berurutan**, pakai cara "terima berurutan"
(kontrak OTA §3, cara 2):

```text
saat ota/offer:  periksa versi/ukuran → kirim status OFFERED lalu DOWNLOADING
                 ota_begin(fw_size_byte, fw_crc32); seq_berikut = 0; sha = Sha256::new()
saat ota/chunk:  data = base64(chunk.data); cocok = sha256(data) == chunk.chunk_sha256
                 jika cocok && seq == seq_berikut  → ota_write_chunk(data); sha.update(data); seq_berikut += 1; ack(diterima=true)
                 jika seq < seq_berikut            → ack(diterima=true)    // duplikat, jangan ditulis ulang
                 selain itu                        → ack(diterima=false)   // server kirim ulang nanti
                 tiap ~10 %: status DOWNLOADING dengan chunk_diterima
selesai:         VERIFYING: sha.finalize() == fw_sha256 ?  tidak → FAILED(hash_tidak_cocok)
                 ota_flush(true, true)  → READY_TO_BOOT → REBOOTING → restart
setelah boot:    get_ota_image_state() == PendingVerify/New ?
                 → SELF_TEST: baca ADC + 1 vektor acuan + MQTT tersambung
                   lulus → ota_mark_app_valid(); CONFIRMED
                   gagal → ota_mark_app_invalid_rollback(); ROLLED_BACK(self_test_gagal); restart
```

Ack ke `.../ota/ack`: `{...medan inti..., "campaign_id":"…","seq":12,"diterima":true,"chunk_hash_cocok":true}`.
Status ke `.../ota/status`: lihat contoh lengkap di kontrak OTA §5. Nama keadaan **harus persis**:
`IDLE OFFERED DOWNLOADING VERIFYING READY_TO_BOOT REBOOTING SELF_TEST CONFIRMED FAILED ROLLED_BACK`.

**[PERLU VERIFIKASI 5A]** Rollback otomatis saat firmware baru gagal boot
(T-OTA-05) bergantung pada bootloader yang mendukung *app rollback*. Mohon cek
apakah bootloader yang dipasang espflash di papan kalian mengaktifkannya; kalau
tidak, T-OTA-05 dilaporkan sebagai keterbatasan, sedangkan T-OTA-04 (uji
mandiri gagal → `ota_mark_app_invalid_rollback`) tetap bisa dibuktikan.

Contoh mesin keadaan yang sudah berjalan (Python, untuk acuan logika):
`platform/alat_uji/perangkat_ota_tiruan.py` di repo 5C.

## 6. Cara mengecek sendiri

- Dasbor 5C: **http://85.211.192.117:8081** → halaman *Perangkat* (`g07-b01` berubah dari "Belum diketahui" ke "Daring") dan *Penerimaan* → **Surat mati** menampilkan pesan yang ditolak beserta alasannya, mis. `medan_hilang: msg_id`.
- Dengan `mosquitto_sub` (akun dan kata sandi dari 5C):
  `mosquitto_sub -h 85.211.192.117 -u g07-b01 -P '<sandi>' -t 'iot5/kel-07/g07-b01/#' -v`

## 7. Butir [ISI] yang disepakati di M2 (usulan 5C)

| # | Butir | Usulan |
|---|---|---|
| 1 | Broker, port | `85.211.192.117`, port **1883**, **tanpa TLS pada v1.0** (disepakati; dicatat sebagai keterbatasan). Akun per perangkat + ACL aktif |
| 1 | Kredensial | satu akun per papan: username **`g07-b01`**, kata sandi dikirim lewat DM; disimpan 5A di `wifi_config.txt` (gitignore) |
| 1 | `{tenant}` / `{device_id}` | **`kel-07`** / **`g07-b01`** (Kelompok 7, device 1) |
| 2 | Laju kirim | `telemetry/inference` ≤ 1/detik · `telemetry/raw` ≤ 10/detik · `telemetry/health` 1/menit · `event/alarm` jeda min. 10 detik per `jenis` · `ota/status` saat transisi · `ota/ack` satu per potongan |
| 2 | Ukuran JSON maks. | **4096 byte** (lebih besar → ditolak `terlalu_besar`); tidak berlaku untuk `ota/chunk` yang diterbitkan 5C |
| 3 | Nilai `jenis` alarm | `sensor_di_luar_rentang`, `ambang_gas`, `pemanasan_belum_selesai`, `heap_rendah`, `publish_gagal_beruntun`, **`inferensi_lambat`** (usulan 5A, sudah masuk skema) |
| 4 | `chunk_size_byte` | **2048 byte** (usulan 5A; ±3 KB per pesan, muat di penyangga MQTT 12288 byte) |
| 4 | Aturan `ota/ack` | QoS 1, **satu ack per potongan**, tanpa pengumpulan; `diterima:false` atau `chunk_hash_cocok:false` → server kirim ulang; maks. 3 putaran, jeda 5 detik |
| 4 | Batas waktu | `timeout_unduh_s` = **300**, `timeout_self_test_s` = **90** (usulan 5A, disetujui) |

Tambahan yang juga perlu diputuskan:

- [x] Cara penulisan potongan: **offset `seq × 2048`** pada slot OTA tidak aktif (kontrak OTA §11)
- [x] Kanal: **`s01`–`s16`** urut naik; mode `replay` tanpa `telemetry/raw` (kontrak MQTT §11)
- [x] Tugas pemodelan 5A: **P1**, klasifikasi 12 kelas D1, `model_id` `P1-v1`
- [x] `synthetic`: papan `g07-b01` selalu `false`
- [x] Perwakilan: 5A Yusuf, 5C Kelompok 7 — kontrak v1.0 **dibekukan 15 Des 2026**
