# Bukti uji lingkungan lokal (DATA SINTETIS)

Seluruh berkas di folder ini dibangkitkan pada **8 Desember 2026** di lingkungan uji
lokal (MariaDB 10.11, Mosquitto tanpa TLS, platform `iot5-platform` 1.0.0), dengan
**penerbit tiruan dan simulator klien OTA**. Semua muatan bertanda
`"synthetic": true`, dan semua perangkat yang dipakai berjenis `tiruan`.

Berkas ini membuktikan bahwa **kode platform 5C berperilaku sesuai kontrak**.
Berkas ini **bukan** bukti akhir matriks pengujian, karena bukti akhir harus diambil
ulang di server yang dipakai bersama 5A dengan papan ESP32-S3 sungguhan
(Bagian 13 dan Lampiran C panduan).

| Berkas | Isi | Hasil |
|---|---|---|
| `uji_penolakan.log` | T-ING-01..05, T-SEC-01/02, dan 4 kasus tambahan | 12/12 LULUS |
| `surat_mati_contoh.csv` | baris surat mati dari uji penolakan (muatan utuh + alasan) | — |
| `bukti_dedup.log` | T-MQTT-04: 300 pesan unik + 40 duplikat + 1 pemutusan paksa | 300 baris tersimpan = 300 pesan unik |
| `sim_ota_*.log`, `sim_ota_ringkasan.log` | 8 kampanye: normal, hash salah, unduhan terputus, gagal uji mandiri, gagal boot, turun versi, potongan ganda/acak, deteksi mandek | 8/8 LULUS |
| `registri_firmware.csv` | riwayat registri termasuk kampanye gagal | — |
| `penghitung_penerimaan.csv` | empat penghitung per jam per perangkat | — |
| `laporan/` | satu jalan penuh `jalankan.sh --sertakan-sintetis`: PDF, `stat.json` + hash, `nilai.tex`, `dat/`, `gbr/`, log | PDF diberi tanda "DATA SINTETIS" |

Uji reproduktibilitas (T-REP-02) di lingkungan yang sama: dua kali menjalankan
`jalankan.sh` atas periode `2026-12-08T07:00:00Z .. 07:30:00Z` menghasilkan
`stat.json` yang identik byte demi byte (SHA-256 `d2873fd9…`). Hash PDF berbeda
karena PDF memuat waktu pembangkitan.
