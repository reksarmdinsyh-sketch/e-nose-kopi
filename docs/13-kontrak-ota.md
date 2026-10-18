# Bab 13 — Kontrak OTA (Over-The-Air) versi enose

> Pemilik: **Kelas C (cloud)** · Konsumen: firmware ESP32-S3 milik **Kelas A**
> Keputusan desain (disepakati 1 Okt 2026): protokol MQTT/REST sederhana
> domain enose — BUKAN meniru protokol ThingsBoard. Firmware Kelas A cukup
> menyesuaikan sekitar 80 baris (fungsi unduh mengganti chunk-MQTT dengan HTTP
> GET; pengecekan versi & dual-partisi esp-hal-ota TETAP dipakai apa adanya).

---

## 1. Gambaran alur (5 aktor, satu skenario)

```
Admin (dashboard)                Cloud Azure (Kelas C)                  Alat ESP32-S3 (Kelas A)
      │  unggah .bin + assign           │                                     │
      ├──── POST /api/ota/packages ─────┤                                     │
      ├──── POST /api/ota/assign ───────┤                                     │
      │                                 ├─(retained) publish────────────────► │ enose/<id>/ota/assigned
      │                                 │                                     │ bandingkan versi
      │                                 │        HTTP GET .bin ◄──────────────┤ (kalau beda)
      │                                 │   binary firmware ────────────────► │ tulis ke partisi pasif
      │                                 │ ◄──────── ota/state (progress) ─────┤ (0..100%)
      │                                 │                                     │ CRC32 cocok? → reboot
      │                                 │ ◄──────── ota/state success ────────┤ boot dari partisi baru
```

**Prinsip keamanan warisan PDF:** firmware selalu ditulis ke partisi YANG TIDAK
AKTIF (ota_0/ota_1 gaya esp-hal-ota). Gagal unduh di tengah = alat tetap hidup.
Kontrak ini tidak mengubah sedikit pun logika partisi Kelas A.

## 2. Topik MQTT (di bawah payung kontrak v2.1, schema "2.1")

### 2.1 `enose/<device_id>/ota/assigned` — dari CLOUD, RETAINED
Papan pengumuman tertempel: alat yang baru nyala langsung melihatnya.

```json
{
  "schema": "2.1",
  "fw_title": "coffee-enose",
  "fw_version": "2.2.0",
  "size": 619520,
  "crc32": "571b2cae",
  "url": "http://85.211.192.117:8080/ota/pkg/3.bin",
  "assigned_ts": "2026-10-02T09:00:00"
}
```

- `crc32`: hex huruf kecil, 8 digit (CRC32/IEEE dari SELURUH byte .bin).
- `url`: unduhan HTTP polos satu stream (bukan chunk MQTT). Boleh diunduh
  berulang; idempotent.

### 2.2 `enose/<device_id>/ota/state` — dari ALAT (QoS 1)
Laporan kemajuan + hasil akhir. Cloud menyimpannya ke kolom status assignment.

```json
{ "schema": "2.1", "state": "checking" }
{ "schema": "2.1", "state": "downloading", "progress_pct": 42, "bytes": 258048 }
{ "schema": "2.1", "state": "verifying" }
{ "schema": "2.1", "state": "rebooting" }
{ "schema": "2.1", "state": "success", "fw_version": "2.2.0" }
{ "schema": "2.1", "state": "skipped", "fw_version": "2.2.0", "reason": "already_running" }
{ "schema": "2.1", "state": "failed", "error": "crc32_mismatch" }
```

Mesin status (state machine) yang diakui backend:

| state | arti | aksi backend |
|---|---|---|
| checking/downloading/verifying/rebooting | proses berjalan | update progress di dashboard |
| skipped | versi sudah sama — tidak diunduh (guard versi) | status assignment → `skipped` |
| success | reboot ke firmware baru berhasil | assignment → `success`, devices.fw_version diperbarui |
| failed | gagal (alasan di `error`) | assignment → `failed`, terlihat di dashboard |

> Alat juga melaporkan versi berjalan lewat payload `status` (`fw_version`),
> seperti kontrak lama — tidak berubah.

## 3. REST API (admin — dashboard memakainya; device HANYA GET .bin)

| Method & path | fungsi |
|---|---|
| `POST /api/ota/packages` (multipart: `file`, `fw_title`, `fw_version`, `notes?`) | unggah .bin; server menghitung size, CRC32, SHA256, menyimpan berkas ke `OTA_DIR` |
| `GET /api/ota/packages` | daftar paket (terbaru dulu) |
| `POST /api/ota/assign` `{device_id, package_id}` | tetapkan paket ke alat → server me-(re)publish topik assigned (retained) |
| `GET /api/ota/status` | status tiap alat: fw berjalan, paket ditugaskan, state, progress, updated_at |
| `GET /ota/pkg/<id>.bin` | **unduhan untuk ALAT** (HTTP satu stream) |

## 4. Aturan versi & kebiasaan baik

1. `fw_version` **semantik**: `MAJOR.MINOR.PATCH` (string dibandingkan sama-persis,
   bukan angka). Skip jika sama — meneruskan guard versi dari laporan ETS.
2. `fw_title` tetap: `coffee-enose` (memilah kalau kelak ada produk lain).
3. Unggah paket DULU, assign BELAKANGAN. Paket tidak bisa diubah; salah upload →
   unggah versi baru.
4. Assign dipersonalisasi per device_id (boleh DAQ01 stabil di v2.1.2, DAQ05 diuji v2.2.0).
5. CRC32 dihitung INDEPENDEN oleh backend saat upload dan oleh alat setelah
   download; SHA256 disimpan sebagai bonus (validasi forensik).
6. **Hukum kabel emas:** OTA tidak pernah menghapus paket yang sedang di-assign
   ke alat mana pun (tombol hapus, kalau ada nanti, menolak kondisi ini).

## 5. Panduan adaptasi firmware Kelas A (±80 baris)

1. Subscribe (selain topik lama): `enose/<id>/ota/assigned`.
2. Parse JSON → `fw_version` ≠ versi berjalan? unduh:
   - HTTP GET `url` (satu `esp_http_client` satu stream) → tulis berturut ke
     handle `esp-hal-ota` partisi pasif; laporkan progress tiap ±64 KB.
   - Selesai: CRC32[IEEE] seluruh byte vs `crc32` payload → publish state
     (`verifying` → `rebooting`) → flush → set boot partisi → restart.
   - Gagal: publish `failed` + alasan; firmware aktif tak tersentuh.
3. Setelah reboot sukses konek ulang: publish `success` + `fw_version` baru,
   dan `status.online` seperti biasa (kolom devices.fw_version ikut terbarui).
4. Jangan pernah unduh kalau versi sama: publish `skipped` (guard versi ETS).

## 6. Cakupan & batas kelas (jujur apa adanya)

- HTTP polos di port 8080 (tanpa TLS) — cukup untuk kelas; produksi sebaiknya
  HTTPS + token unduhan. Dicatat sebagai pekerjaan lanjutan.
- Satu assignment aktif per alat (penugasan massal = assign per alat berulang
  dari dashboard; API sendiri mendukung loop).
- Rollback otomatis (saran PDF poin 6.2) tetap tanggung jawab firmware.
