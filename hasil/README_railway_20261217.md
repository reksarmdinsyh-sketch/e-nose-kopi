# Bukti dari platform Railway (17 Desember 2026)

Diunduh dari volume Railway (`/data/hasil`) lewat `GET /api/unduh/` pada 18 Des 2026. Server VM Azure (8–15 Des) tidak dapat diakses sejak 17 Des; buktinya ada di `server_20261208/` dan `server_20261215/`.

| Berkas | Isi |
|---|---|
| `sesi_I2_20261217T154807Z/rekaman.jsonl` | Rekaman mentah pencatat broker sesi I2 (15:48:07–16:19:07 UTC), SHA-256 `c6a3a1b2e296d3c17668bb039d57d1f9bf51d85f24eecf26789ae363208ff3f8` |
| `sesi_I2_20261217T154807Z/ringkasan.md` | Tabel terlihat vs tersimpan vs ditolak per topik |
| `laporan_resmi/` | Jalan resmi I5 atas 2026-12-17T15:00Z–17:00Z: PDF laporan otomatis, `stat.json` (SHA-256 `cb5a9db2…89388d69`), `reproduksi_*.txt` (T-REP-02), `periksa_manual.md` (T-STA-02, 28/28), log pembangkitan |
| `penghitung_penerimaan.csv` | Penghitung per jam per perangkat (Bab 11.5) |
| `registri_firmware.csv`, `kampanye_ota.csv` | Kosong (hanya kepala kolom): basis data Railway baru, tidak ada kampanye OTA di Railway |
| `surat_mati_contoh.csv` | Kosong: tidak ada pesan ditolak di Railway sejak 17 Des |
