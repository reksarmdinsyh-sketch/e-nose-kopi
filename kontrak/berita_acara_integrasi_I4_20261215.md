# Berita Acara Sesi Integrasi I4 — 15 Desember 2026

Kampanye OTA gagal yang disengaja, diikuti rollback otomatis, pada papan sungguhan (T-OTA-04).

| Butir | Isi |
|---|---|
| Tanggal, waktu (UTC) | 2026-12-15, ±16:41–16:44 UTC (23:41–23:44 WIB) |
| Peserta 5A | Yusuf (Kelompok 7, kelas 5A) — perekaman log serial papan sampai ±16:53 UTC — [ISI anggota lain] |
| Peserta 5C | [ISI nama anggota Kelompok 7, kelas 5C] |
| Versi kontrak MQTT / OTA yang berlaku | v1.0 / v1.0 |
| `device_id` yang dipakai | `g07-b01` (tenant `kel-07`) |
| Kampanye | `ota-20261215-04`, **kanal `uji`** (varian `-failtest` tidak boleh lewat kanal rilis, Bagian 10.4) |
| Firmware sasaran | `simpul-p1-1.2.0-failtest.bin`, `fw_version` 1.2.0-failtest (kode 10200), **1.218.096 byte**, SHA-256 `43ab56a45e79b71994c783ea19ddb7178516ce6f7ed78fd916db9fc0ba0f45e8`, CRC32 `c275e853` (dicocokkan 5A dan 5C) |
| Firmware awal → akhir | 1.1.0 (slot B) → **1.1.0 (slot B)**: papan kembali ke versi lama; dasbor D2 tetap 1.1.0 karena diambil dari telemetri, bukan registri |
| Versi platform | `iot5-platform` 1.0.0, kontrak 1.0, `OTA_LAJU_CHUNK_PER_S=6` |
| Potongan | **595/595 diakui; terkirim 595 kali dalam 1 putaran** (setelah laju diturunkan, temuan 2 I3), unduhan ±104 s |
| Riwayat `ota/status` | IDLE → OFFERED → DOWNLOADING → VERIFYING → READY_TO_BOOT → REBOOTING → SELF_TEST → **ROLLED_BACK (`self_test_gagal`)** → **CONFIRMED (`rollback_selesai`)** |
| Keadaan papan setelahnya | `online` sejak 16:43:25 UTC (alasan `boot`), firmware 1.1.0, slot B, mode `replay` |
| Rekaman | `hasil/ota_status_I4-T-OTA-04.log`, `hasil/registri_firmware.csv`; log serial papan disimpan 5A |

## Temuan

| # | Temuan | Penanggung jawab | Status |
|---|---|---|---|
| 1 | Penurunan laju kirim ke 6 potongan/s terbukti: pengiriman ulang turun dari 1.116 kiriman / 3 putaran (I3) menjadi 595 kiriman / 1 putaran | 5C | selesai |
| 2 | Deskriptor app ESP-IDF di biner masih `dd1f612-dirty` dengan waktu build yang sama dengan biner 1.1.0 (12 Des 01:13:56); versi yang menentukan tetap `fw_version` di muatan MQTT, yang benar (`1.2.0-failtest`) | 5A | catatan, tidak memengaruhi uji |

## Butir belum selesai

- Pencocokan dengan log serial 5A.
- Nama peserta, tanda tangan, dan tangkapan dasbor Perangkat (1.1.0 setelah rollback).

## Tanda tangan

| Perwakilan 5A | Perwakilan 5C |
|---|---|
| Yusuf | [ISI] |
