# Berita Acara Sesi Integrasi I1 — 15 Desember 2026

Kontrak diperiksa silang dan dibekukan; muatan contoh dari papan diurai platform.

| Butir | Isi |
|---|---|
| Tanggal, waktu (UTC) | 2026-12-15, 15:00–16:00 UTC (22:00–23:00 WIB); pembekuan lewat pesan tertulis 5A pukul ±15:59 UTC |
| Peserta 5A | Yusuf Febri Andrian dan Mohammad Eka Jauhar Ismail (Kelompok 7, kelas 5A) |
| Peserta 5C | Reksa Putra Armediansyah, Faris Ahmad Holili (Kelompok 7, kelas 5C) |
| Versi kontrak MQTT / OTA yang berlaku | **v1.0 / v1.0**, dibekukan 15 Des 2026 (`kontrak_mqtt_v1.0.md` §11, `kontrak_ota_v1.0.md` §11) |
| `device_id` yang dipakai | `g07-b01` (tenant `kel-07`), alamat 5A 112.215.243.101 |
| SHA-256 biner firmware yang berjalan | `e3cc86b2ee36cdb96b83938231e3f5a3cfa5b9015e3907af68b25b796eb2b1b0` (0.1.0, dari `biner_ota.json` 5A); `fw_version` dilaporkan `0.1.0`, slot A, `model_id` `P1-v1`, `model_sha256` `ad1ffc0936ba2772c8742241a01a2eb41d5af000482888acb10bdaee6dfdff4f` |
| Versi platform (`/api/health`) | `iot5-platform` 1.0.0, kontrak 1.0 (commit `2a870fb` dipasang 15:49 UTC) |
| Jumlah pesan terbit menurut 5A (per topik) | — (I1 hanya memeriksa muatan; penghitungan pesan dilakukan pada I2) |
| Jumlah baris tersimpan menurut 5C (per tabel) | `telemetry/inference` diurai dan tersimpan; 1.372 pesan inferensi yang sebelumnya ditolak (pola `label`) diproses ulang: 1.372 diterima, 0 tetap ditolak |
| Selisih dan penjelasannya **dengan angka** | Tidak dihitung pada I1 (lihat I2) |
| Rekaman mentah | Muatan contoh: surat mati #15–#17 (11 Des) dan langganan pencatat 15 Des 15:28 UTC |

## Pemeriksaan silang

| Butir kontrak | Sisi 5A | Sisi 5C | Hasil |
|---|---|---|---|
| Topik | `iot5/kel-07/g07-b01/telemetry/inference` | pola §1, ACL `%u` | cocok — terlihat di broker |
| Sembilan medan wajib | terkirim | divalidasi `muatan_v1.0.json` | cocok |
| `label` | nama kelas D1 dengan titik (`ace-0.1-eth-0.3`) | pola awal `^[a-z0-9_-]` menolak | **diubah** → `^[a-z0-9._-]{1,32}$` (temuan 1) |
| Tugas model | P1 klasifikasi 12 kelas, `skor` 12 elemen | skema klasifikasi | cocok |
| Kanal raw | `s01`–`s16`; mode `replay` tanpa raw | pola `^s[0-9]{2}$`, ≤ 32 kanal | cocok |
| OTA: potongan, ack, ukuran | 2048 B base64, offset `seq × 2048`, 1 ack/potongan, ≤ 4 MiB | server: sama; batas registri 8 MiB | **diselaraskan** → 4.194.304 B (temuan 3) |
| Waktu OTA | unduh 300 s, self-test 90 s | sama | cocok |
| Keamanan | akun `g07-b01`, tanpa TLS | ACL per perangkat, tanpa TLS v1.0 | cocok (keterbatasan tercatat) |

## Temuan

| # | Temuan | Penanggung jawab | Status |
|---|---|---|---|
| 1 | 1.372 pesan inferensi ditolak `nilai_tidak_diizinkan` karena titik di `label`. Pola dilonggarkan, pesan diproses ulang dari surat mati dengan waktu terima asli; penghitung penerimaan sengaja tidak diubah | 5C | selesai 15 Des |
| 2 | Sandi MQTT `g07-b01` tidak cocok (papan dan laptop 5A ditolak `not authorised`); dibuat ulang, dikirim lewat DM, dicocokkan dengan sidik jari SHA-256 | 5C + 5A | selesai 15 Des |
| 3 | Batas registri firmware 5C (8 MiB) lebih besar dari slot OTA papan (4 MiB) | 5C | selesai — `BATAS_FIRMWARE_BYTE` 4.194.304 |
| 4 | Muatan 11 Des bertanda `"synthetic": true` dengan `sumber_cuplikan` `D1:sintetis:…`, padahal ketetapan I1 menyatakan papan selalu `false` | 5A | selesai — 15 Des: 2.495 baris inferensi `g07-b01` semuanya `synthetic = false`; tiga baris `true` hanya uji coba 11 Des |
| 5 | Skrip uji 5A melaporkan "sukses" walau broker menolak (kode CONNACK tidak dicek) | 5A | disarankan: cek `reason_code == 0` |

## Butir belum selesai

- SHA-256 biner firmware yang berjalan (dari 5A).
- Nama peserta dan tanda tangan.

## Tanda tangan

| Perwakilan 5A | Perwakilan 5C |
|---|---|
| Yusuf Febri Andrian | Reksa Putra Armediansyah |
