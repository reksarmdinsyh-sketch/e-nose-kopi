# Panduan OTA ESP32 via ThingsBoard (Jatah Tugas OTA)

> **STATUS: DITUTUP (2026-09-15).** Dosen melarang Arduino — seluruh kode
> wajib Rust (berlaku Kelas A & C). Demo Arduino/ThingsBoard dihentikan dan
> file ini dipertahankan sebagai arsip + bukti latihan mencoba cloud
> (connect ke ThingsBoard sempat berhasil). OTA versi final dibangun custom:
> firmware Rust (esp-rs) + backend Rust sendiri — lihat
> `01-analisis-dan-desain.md` Revisi v4 dan `03-panduan-firmware-rust.md`.

> Tugas Besar Teknologi IoT · Jalur kerja PARALEL di luar roadmap frontend.
> Tujuan: membuktikan ESP32 dapat memperbarui firmware dari ThingsBoard
> tanpa kabel USB (setelah flash pertama). Sketch pendamping:
> `ota-poc/esp32_ota_poc.ino`.
>
> **Catatan (2026-09-09):** ThingsBoard di panduan ini = **sarana latihan**
> (jatah tugas dosen) — TIDAK masuk arsitektur final. OTA versi proyek akan
> dibangun custom di backend Rust (lihat Revisi v3 di `01-analisis-dan-desain.md`).
> Yang dipelajari di sini — konsep versi, chunk, reboot/rollback — berlaku
> sama persis di OTA custom nanti.

---

## 1. Keputusan arsitektur (Opsi A)

ThingsBoard dipakai **khusus untuk OTA** (gudang + distributor firmware).
Jalur data tugas besar TIDAK berubah:

```
JALUR DATA : ESP32 ─MQTT► Broker ─► Backend Rust ─► MySQL ─► Dashboard kita
JALUR OTA  : ESP32 ─MQTT► ThingsBoard (firmware v1.0.1 di-"assign" ke device)
```

Keuntungan: porsi backend/frontend Kelas C utuh; OTA terisolasi dan bisa
demokan mandiri. Nanti saat online, ThingsBoard di-hosting di VM (mis. Azure)
— data tetap lewat pipeline sendiri.

## 2. Prasyarat

- ESP32 + **kabel USB DATA** (banyak kabel HP itu "charge-only" — tidak bisa
  mem-flash! Ciri: port COM tidak muncul sama sekali).
- Driver USB-to-Serial terpasang (chip **CP2102** atau **CH340** — unduh
  drivernya kalau port COM tidak muncul).
- Arduino IDE 2.x + board package **esp32 by Espressif** (Boards Manager).
- Library **ThingsBoard** (by thingsboard) via Library Manager
  (dependency `ArduinoHttpClient` ikut terpasang otomatis).

### Pengaturan board di Arduino IDE

| Pengaturan | ESP32 klasik (PoC meja dulu) | ESP32-S3 N8R2 (board proyek) |
|---|---|---|
| Board | `ESP32 Dev Module` | `ESP32S3 Dev Module` |
| Flash Size | 4MB (default) | **8MB (64Mb)** |
| USB CDC On Boot | — (tidak ada) | **Enabled** (wajib, kalau tidak Serial Monitor kosong) |
| PSRAM | — | QSPI PSRAM (untuk Edge Impulse nanti; PoC boleh Disabled) |
| Upload gagal | Tahan BOOT → tekan RST → lepas | Sama; port COM bisa berganti saat masuk mode download |

Sketch OTA **identik** di kedua board (framework Arduino yang sama); yang
berubah hanya pengaturan di atas. Hasil *Export compiled Binary* akan ada di
`…/build/esp32.esp32.esp32/` (klasik) atau `…/build/esp32.esp32.esp32s3/` (S3).

## 3. Jalur cepat (±10 menit, tanpa install server)

Untuk membuktikan alurnya dulu sebelum menyalakan server sendiri:

1. Daftar gratis di **demo.thingsboard.io**.
2. Login → **Devices** → ➕ Add device → nama `esp32-ota-poc`.
3. Buka device → **Credentials** → salin **Access token**.
4. Isi sketch: `WIFI_SSID/PASSWORD` (WiFi **2.4 GHz** — hotspot HP bisa),
   `THINGSBOARD_SERVER = "demo.thingsboard.io"`, `TOKEN`.
5. Flash via kabel (ini satu-satunya yang pakai kabel).
6. Buka Serial Monitor 115200 → harus muncul
   `FIRMWARE VERSI 1.0.0` → WiFi OK → ThingsBoard terhubung →
   `Menunggu penugasan firmware`.
7. Di ThingsBoard, device → tab **Attributes** → terlihat
   `current_fw_title = enose-ota-poc`, `current_fw_version = 1.0.0`.

## 4. Jalur utama — ThingsBoard lokal via Docker

1. Pasang **Docker Desktop** (di Windows ia butuh WSL2 — ikuti pertanyaan
   instalernya).
2. Jalankan ThingsBoard CE:
   ```bash
   docker run -it -p 8080:9090 -p 1883:1883 --name tb thingsboard/tb-postgres
   ```
3. Buka `http://localhost:8080`. Login tenant bawaan:
   user `tenant@thingsboard.org` / pass `tenant`.
4. Cari IP laptop di WiFi: `ipconfig` → IPv4, mis. `192.168.1.10`.
   Isi `THINGSBOARD_SERVER` dengan IP itu. **Laptop dan ESP32 harus di
   jaringan yang sama** (hotspot HP sama-sama juga boleh).
5. Langkah device + token sama seperti jalur cepat.

## 5. Uji OTA yang sebenarnya (puncak tugas)

1. **Ubah** sketch bagian identitas: `CURRENT_FIRMWARE_VERSION = "1.0.1"`
   dan ganti pesan Serial-nya, mis. `FIRMWARE VERSI 1.0.1 — LED EDITION`.
2. Di Arduino IDE: **Sketch → Export compiled Binary** → dapat file `.bin`
   (di folder `build/…` proyek).
3. ThingsBoard → menu **OTA updates** → ➕ Add package:
   - Title: `enose-ota-poc` (HARUS sama dengan `CURRENT_FIRMWARE_TITLE`)
   - Version: `1.0.1` · Chip: `esp32` · upload file `.bin`.
4. Masih di paket itu → **Assign to device** → pilih `esp32-ota-poc`.
5. Perhatikan **Serial Monitor** tanpa menyentuh ESP32:
   - `[OTA] Ada firmware baru…` → progres unduhan per chunk
   - ESP32 reboot sendiri → banner `FIRMWARE VERSI 1.0.1` muncul.
6. Di ThingsBoard, telemetry device menunjukkan `fw_state`:
   `DOWNLOADING → DOWNLOADED → VERIFIED → UPDATING → UPDATED`.

📸 Screenshot: (a) banner v1.0.0, (b) progres chunk, (c) fw_state UPDATED
di UI, (d) banner v1.0.1 — itu bukti demo ke dosen.

## 6. Mengapa ini aman (bahan jawaban dosen)

ESP32 punya dua partisi aplikasi (OTA_0/OTA_1). Firmware baru diunduh ke
partisi yang **tidak aktif**, diverifikasi checksum-nya, baru ESP32 "pindah"
saat reboot. Gagal boot → otomatis **rollback** ke versi lama. Device tidak
pernah "mati setengah jalan" karena update.

## 7. Integrasi nanti (dengan Kelas A)

- Blok `#include` + konfigurasi + callback OTA pada sketch ini dipindah apa
  adanya ke firmware sensor Kelas A. Konsep identik walau framework beda
  (Arduino/PlatformIO/ESP-IDF); ejaan API menyesuaikan.
- Kebiasaan baik: setiap firmware WAJIB mengisi `CURRENT_FIRMWARE_TITLE` &
  `CURRENT_FIRMWARE_VERSION` — tanpa itu ThingsBoard tidak tahu device
  perlu update atau tidak.
- Partisi: pilih skema yang mendukung OTA
  (Arduino IDE → Tools → Partition Scheme → yang bertanda "OTA").

## 8. Troubleshooting klasik

| Gejala | Penyebab umum | Solusi |
|---|---|---|
| Port COM tidak muncul | Kabel charge-only / driver belum ada | Ganti kabel; pasang driver CP2102/CH340 |
| WiFi gagal terus | ESP32 hanya bisa 2,4 GHz | Pakai WiFi 2,4 GHz (hotspot HP oke) |
| Gagal connect ke TB lokal | Beda jaringan / IP salah | Samakan jaringan; cek `ipconfig` |
| Update tidak mulai | Title beda / belum assign | Samakan Title; ulangi Assign to device |
| Error saat unduh chunk | Buffer MQTT kekecilan | Naikkan `MAX_MESSAGE_SIZE` (16 KB) |
| Compile error soal OTA_* | Versi SDK beda | Samakan dengan contoh bawaan library (File → Examples → ThingsBoard) |
