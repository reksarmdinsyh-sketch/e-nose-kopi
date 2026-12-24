# Berita Acara Sesi Integrasi I2 — 17 Desember 2026

Telemetri papan sungguhan selama ≥ 30 menit. Jumlah pesan yang diterbitkan 5A dibandingkan dengan baris yang disimpan 5C, dan selisihnya dijelaskan dengan angka (Bagian 13.3 panduan).

| Butir | Isi |
|---|---|
| Tanggal, waktu (UTC) | 2026-12-17, 15:48:07–16:19:07 UTC (22:48–23:19 WIB), 31,0 menit |
| Peserta 5A | Yusuf Febri Andrian dan Mohammad Eka Jauhar Ismail (Kelompok 7, kelas 5A) — log serial papan (`hasil/i2/log_serial_i2.log` di repo 5A) |
| Peserta 5C | Reksa Putra Armediansyah, Faris Ahmad Holili (Kelompok 7, kelas 5C) |
| Versi kontrak MQTT / OTA yang berlaku | v1.0 / v1.0, dengan amandemen A1 (alamat broker `caboose.proxy.rlwy.net:13537`) |
| `device_id` yang dipakai | `g07-b01` (tenant `kel-07`), nomor boot `000567` (papan tidak restart selama sesi) |
| Firmware papan | 1.1.1, slot A, mode `replay`; SHA-256 biner tidak tersedia: 1.1.1 dipasang 5A lewat USB pada 17 Des (saat kredensial broker Railway dimasukkan), di luar server OTA 5C, dan binernya tidak diserahkan ke 5C (Laporan Gabungan Bagian 10) |
| Platform | Railway (Singapura), commit `f15bfc5`; broker Mosquitto 2.0.21 dan platform dalam satu kontainer, MySQL di layanan terpisah |
| Rekaman mentah 5C | `hasil/sesi_I2_20261217T154807Z/rekaman.jsonl` (SHA-256 `c6a3a1b2e296d3c17668bb039d57d1f9bf51d85f24eecf26789ae363208ff3f8`) + `ringkasan.md` |

## Hasil

### 1. Jendela jam 5C (pencatat di broker vs basis data), 15:48:07–16:19:07 UTC

| Topik | QoS | Terlihat di broker | msg_id unik | Ulangan msg_id | Tersimpan di DB | Ditolak | Selisih |
|---|---|---|---|---|---|---|---|
| `telemetry/inference` | 1 | 1.843 | 1.841 | 2 | 1.846 | 0 | −5 |
| `telemetry/health` | 1 | 31 | 31 | 0 | 31 | 0 | 0 |
| `telemetry/raw` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `event/alarm`, `state/online`, `ota/status`, `ota/ack` | 1 | 0 | 0 | 0 | 0 | 0 | 0 |

Satu salinan *retained* `state/online` diterima pencatat saat berlangganan (terbit sebelum jendela, tidak dihitung).

Pencocokan per msg_id (rekaman vs `telemetri_inferensi`):

- **msg_id di rekaman tetapi tidak di DB: 0.** Semua 1.841 pesan inference yang lewat broker tersimpan.
- Ulangan msg_id `g07-b01-000567-000001541` dan `…000001552` adalah kirim ulang QoS 1 oleh broker. Masing-masing tersimpan **satu kali** (UNIQUE `(device_id, msg_id)`).
- Selisih −5 = baris `…000003022`–`…000003026` (`ts_terima` 16:19:07.894–16:19:12.319). Baris ini diterima platform dalam jeda 5 s setelah rekaman ditutup, karena jendela DB skrip berakhir pada `selesai + jeda_akhir`. Jadi ini batas jendela, bukan pesan ganda atau salah hitung.
- Baris `…000001149` (`ts_terima` 15:48:07.223) diterima 0,2 s sebelum SUBACK pencatat (15:48:07.436), sehingga di luar jendela dan tidak dihitung.

### 2. Jendela uptime 5A (log serial papan vs basis data), uptime 1.152–3.031 s

Log serial papan mencatat hitungan kumulatif per menit menurut `uptime_s`, bukan jam UTC, dan tidak mencetak msg_id. Karena setiap baris DB menyimpan `uptime_ms` dari muatan, 5C menghitung baris DB untuk jendela uptime yang sama persis (`uptime_ms` > 1.152.000 dan ≤ 3.031.000, nomor boot `000567`). Jendela ini setara dengan `ts_terima` 15:48:23.654–16:19:41.484 UTC.

| Topik | Diterbitkan 5A | PUBACK broker (5A) | Gagal (5A) | Tersimpan 5C | msg_id pertama – terakhir (5C) | Selisih |
|---|---|---|---|---|---|---|
| `telemetry/inference` | 1.860 | 1.860 | 0 | **1.860** | `g07-b01-000567-000001165` – `…000003055` | **0** |
| `telemetry/health` | 31 | 31 | 0 | **31** | `g07-b01-000567-000001182` – `…000003012` | **0** |
| `telemetry/raw` | 0 | 0 | 0 | 0 | – | 0 |
| `event/alarm`, `state/online`, `ota/status` | 0 | 0 | 0 | 0 | – | 0 |

Nomor urut msg_id gabungan inference + health di jendela ini: **1.165–3.055 = 1.891 nomor = 1.860 + 31 baris, tanpa nomor bolong.** Penghitung urutan papan dipakai bersama oleh kedua topik, sehingga tidak ada pesan yang diterbitkan papan tetapi hilang sebelum disimpan platform.

Angka 1.920 di laporan 5A berasal dari seluruh rekaman serial mereka (32,3 menit). Angka 1.860 di atas adalah untuk jendela 31 menit yang sama dengan 5C.

## Kesimpulan

I2 **LULUS** (juga menutup T-MQTT-06: sesi kontinu ≥ 30 menit tanpa putus). Selama ±31 menit, 1.860 pesan inference dan 31 pesan health diterbitkan papan, diakui broker, dan tersimpan di basis data, dengan selisih 0 per topik dan 0 msg_id hilang. Dua kiriman ulang QoS 1 terdeduplikasi dengan benar, dan tidak ada pesan yang ditolak ke surat mati.

## Temuan

| # | Temuan | Penanggung jawab | Status |
|---|---|---|---|
| 1 | Jendela DB `sesi_integrasi.py` diperpanjang sebesar jeda akhir (5 s), sehingga pesan yang terbit setelah rekaman ditutup ikut terhitung dan muncul sebagai selisih negatif (−5 di sini). Dijelaskan per msg_id di atas. Perbaikan alat: batasi jendela DB pada waktu tutup rekaman, dan pakai jeda hanya sebagai waktu tunggu | 5C | dicatat; tidak mengubah hasil I2 |
| 2 | Log serial papan tidak mencetak msg_id dan memakai uptime, bukan UTC. Pencocokan tetap tepat lewat kolom `uptime_ms` di DB | 5A | dicatat |
| 3 | Sesi berjalan dalam mode `replay` (dataset D1). Syarat I2 di Gambar 13.1 panduan hanya "papan nyata menerbitkan ≥ 30 menit telemetri kontinu", jadi replay sah. Mode `live` adalah syarat terpisah 5A (A8, M7, T-LIV-01) | 5A | di luar I2 |

## Butir belum selesai

- Nama peserta dan tanda tangan.
- Rekaman `hasil/sesi_I2_20261217T154807Z/` masih di volume Railway; diunduh lewat `deploy/kumpulkan_bukti.sh` lalu dimasukkan ke repo.
- Tangkapan dasbor D3 (inferensi) dan D5 (penerimaan) selama sesi di `dok/tangkapan_dasbor/`.

## Tanda tangan

| Perwakilan 5A | Perwakilan 5C |
|---|---|
| Yusuf Febri Andrian | Reksa Putra Armediansyah |
