# Berita Acara Sesi Integrasi I3 — 15 Desember 2026

Kampanye OTA berhasil pada papan sungguhan (T-OTA-01).

| Butir | Isi |
|---|---|
| Tanggal, waktu (UTC) | 2026-12-15, ±16:32–16:35 UTC (23:32–23:35 WIB) |
| Peserta 5A | Yusuf (Kelompok 7, kelas 5A) — perekaman log serial papan — [ISI anggota lain] |
| Peserta 5C | [ISI nama anggota Kelompok 7, kelas 5C] |
| Versi kontrak MQTT / OTA yang berlaku | v1.0 / v1.0 (dibekukan 15 Des 2026) |
| `device_id` yang dipakai | `g07-b01` (tenant `kel-07`) |
| Kampanye | `ota-20261215-03`, kanal `rilis`, tanpa skenario uji |
| Firmware sasaran | `simpul-p1-1.1.0.bin`, `fw_version` 1.1.0, **1.218.416 byte**, SHA-256 `6475badfacced04cfada1e90e3146df5bff90feb91969de2c5e148dd6dc55439` (dicocokkan 5A dan 5C sebelum kampanye) |
| Firmware awal → akhir | 0.1.0 (slot A) → **1.1.0 (slot B)**, dilaporkan papan lewat telemetri (D2) |
| Versi platform (`/api/health`) | `iot5-platform` 1.0.0, kontrak 1.0 (commit `9e4aeb8`) |
| Potongan | 595 potongan × 2048 B base64; **595/595 diakui**; terkirim 1.116 kali dalam 3 putaran (lihat temuan 2) |
| Riwayat `ota/status` | IDLE → OFFERED → DOWNLOADING → VERIFYING → READY_TO_BOOT → REBOOTING → SELF_TEST → CONFIRMED (tanpa celah keadaan) |
| Keadaan papan setelahnya | `online` sejak 16:34:27 UTC (alasan `boot`), slot B, mode `replay` |
| Rekaman | `hasil/ota_status_I3-T-OTA-01.log`, `hasil/registri_firmware.csv`; log serial papan disimpan 5A (direkam sampai ±16:53 UTC) |
| Konfirmasi 5A | Unduhan 595/595 ±86 s, CONFIRMED pada detik ke-98; dasbor 5C menampilkan `g07-b01` daring dengan 1.1.0, slot B, inferensi tetap terkirim |

## Temuan

| # | Temuan | Penanggung jawab | Status |
|---|---|---|---|
| 1 | Percobaan pertama (`ota-20261215-02`) mengirim biner **tiruan** 1.1.0 dari uji simulator 8 Des (60.000 B, 30 potongan) karena nomor versinya bentrok di registri. Papan **menolak dengan benar** (`FAILED`, `tulis_flash_gagal`; slot aktif 0.1.0 utuh). Perbaikan 5C: entri tiruan dipindah ke `<versi>-tiruan`, dan `kampanye_ota.py` kini menolak berjalan bila SHA-256 berkas berbeda dengan registri. Log: `hasil/ota_status_I3-percobaan-biner-tiruan.log` | 5C | selesai 15 Des |
| 2 | Laju kirim server 20 potongan/s melebihi laju ack papan (±7–8/s), sehingga potongan yang masih antre dianggap hilang dan dikirim ulang: 1.116 kiriman untuk 595 potongan, memakai 3 dari 3 putaran. Tidak merusak (papan menulis ke offset), tetapi tanpa cadangan. Laju diturunkan menjadi 6 potongan/s (`OTA_LAJU_CHUNK_PER_S`) sebelum I4 | 5C | selesai 15 Des 16:37 UTC (`OTA_LAJU_CHUNK_PER_S=6`, platform di-restart) |
| 3 | Deskriptor app ESP-IDF di biner berisi versi git `dd1f612-dirty` (dibangun dari kode yang belum di-commit) | 5A | selesai — kode disimpan di commit 5A `06ab8c1` (15 Des) |

## Butir belum selesai

- Nama peserta dan tanda tangan.
- Tangkapan dasbor OTA (D4) dan Perangkat 0.1.0 → 1.1.0 (D2) di `dok/tangkapan_dasbor/`.

## Tanda tangan

| Perwakilan 5A | Perwakilan 5C |
|---|---|
| Yusuf | [ISI] |
