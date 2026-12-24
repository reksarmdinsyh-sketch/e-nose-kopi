# Berita Acara Sesi Integrasi I6 — 19 Desember 2026

Ketahanan sistem terhadap tiga gangguan: jaringan papan diputus, broker dihentikan lalu dihidupkan, dan papan dimatikan paksa. Untuk setiap gangguan dicatat apa yang terjadi, berapa lama pemulihannya, dan data apa yang hilang (Gambar 13.1 panduan).

| Butir | Isi |
|---|---|
| Tanggal, waktu (WIB) | 2026-12-19, 21:00:51–21:21:38 (UTC 14:00:51–14:21:38) |
| Peserta 5A | Yusuf Febri Andrian dan Mohammad Eka Jauhar Ismail (Kelompok 7, kelas 5A) |
| Peserta 5C | Reksa Putra Armediansyah, Faris Ahmad Holili (Kelompok 7, kelas 5C) |
| Versi kontrak MQTT / OTA | v1.0 / v1.0, amandemen A1 (alamat broker `caboose.proxy.rlwy.net:13537`) |
| `device_id` | `g07-b01` (tenant `kel-07`), firmware 1.1.1 slot A, mode `replay` |
| Platform | Railway (Singapura), commit `f1998e8`; broker Mosquitto dan platform dalam satu kontainer, MySQL di layanan terpisah |
| Bukti 5C | `hasil/sesi_I6_20261219T140051Z/rekaman.jsonl` (SHA-256 `787c19e86e96cc4a26fcf5b2b5522ad1c5be4397672be39928a35ec96d093dc8`) + `ringkasan.md`; `hasil/analisis_I6_20261219T1359Z.md`; `dok/tangkapan_dasbor/I6_D3_inferensi.png` |
| Bukti 5A | `hasil/5A_20261219/i6/` (log serial 20:45–21:22, `i6_per_menit.csv`, `ringkas_i6.json`; SSID dan alamat hotspot sudah dibuang) |

Jam di log serial 5A memakai jam laptop, yang konsisten ±20 s lebih awal daripada `ts_terima` server. Pencocokan memakai nomor urut msg_id, bukan jam.

## 1. Rekaman broker 21:00:51–21:15:51 WIB (gangguan 1–4)

| Topik | QoS | Terlihat di broker | msg_id unik | Ulangan msg_id | Tersimpan di DB | Ditolak | Selisih |
|---|---|---|---|---|---|---|---|
| `telemetry/inference` | 1 | 582 | 582 | 0 | 587 | 0 | −5 |
| `telemetry/health` | 1 | 11 | 11 | 0 | 11 | 0 | 0 |
| `event/alarm` | 1 | 2 | 2 | 0 | 2 | 0 | 0 |
| `state/online` | 1 | 8 | 6 | 2 | 6 | 0 | 0 |
| `ota/status` | 1 | 4 | 4 | 0 | 4 | 0 | 0 |

Selisih −5 berasal dari pesan yang tiba dalam jeda 5 s setelah rekaman ditutup, seperti pada I2. Dua ulangan `state/online` adalah pesan wasiat (LWT) bermsg_id sama yang dibuang deduplikasi (temuan 3). Restart broker tidak dapat direkam oleh pencatat, karena pencatat berjalan di kontainer yang sama; gangguan 5 dianalisis dari basis data saja.

## 2. Hasil per gangguan

Sumber platform: `analisis_gangguan.py` atas basis data, jendela 20:59:51–21:21:38 WIB, 1.010 pesan tersimpan, 0 ditolak.

| # | Gangguan | Sisi 5A (jam laptop) | Platform: pesan terakhir → pertama lagi (WIB) | Lama tanpa pesan | Data hilang (platform) | Data hilang (5A) |
|---|---|---|---|---|---|---|
| 1 | **WiFi papan diputus** (terencana) | putus 21:03:29.6, pulih 21:06:17.5 (167,9 s) | 21:03:48.605 → 21:06:38.066 | 169,5 s | **167** nomor (1332–1498), 0 dikirim ulang | 166 inferensi gagal + 1 terbit tanpa PUBACK = **167** |
| 2 | Data seluler HP mati (tak terencana) | 21:08:53.6–21:09:01.2 (7,6 s) | 21:09:01.872 → 21:09:21.649 | 19,8 s | **8** nomor (1655–1662), **7 dikirim ulang** dari antrean | (hitungan menit 21:08–21:09 hilang karena gangguan 3) |
| 3 | **Daya papan dicabut** (terencana) | cabut 21:09:29.6, USB dicolok 21:11:29.4, pulih 21:11:40.0 (130,4 s) | 21:09:48.725 (boot 569) → 21:11:54.696 (boot 570) | 126,0 s | tak terhitung dari DB: antrean RAM hilang, penghitung papan mulai dari nol | penghitung reset; pesan 21:08:46–cabut daya tidak tercatat |
| 4 | Papan restart lagi 5 s setelah menyala (tak terencana) | `rst:0x1 (POWERON)` 21:11:35.494, saat monitor serial tersambung | 21:11:54.850 (boot 570) → 21:12:00.990 (boot 571) | 6,1 s | boot 570 sempat menerbitkan 2 pesan; LWT boot 570 diterima 21:11:59.840 | – |
| 5 | **Broker di-restart** (Railway Restart, terencana) | putus 21:18:20.97, pulih 21:18:28.82 (7,9 s) | 21:18:40.343 → 21:18:49.030 | 8,7 s | **8** nomor (412–419), 0 dikirim ulang | **8** inferensi gagal |

Kelengkapan nomor urut per boot:

| Boot | Pesan pertama (UTC) | Pesan terakhir (UTC) | Urutan | Tersimpan | Nomor hilang |
|---|---|---|---|---|---|
| `000569` | 13:59:51.685 | 14:09:48.725 | 1092–1693 | 427 | 175 (1332–1498, 1655–1662) |
| `000570` | 14:11:54.696 | 14:11:54.850 | 8–9 | 2 | 0 |
| `000571` | 14:12:00.990 | 14:21:37.890 | 7–593 | 579 | 8 (412–419) |

Kejadian `state/online` (UTC): 14:04:04.291 offline/will (boot 569); 14:06:38.066 online/boot (uptime 1488 s); 14:09:21.755 online/boot (uptime 1652 s); 14:11:54.696 online/boot (boot 570); 14:11:59.840 offline/will (boot 570); 14:12:00.990 online/boot (boot 571); 14:18:49.030 online/boot (uptime 413 s).

Pemulihan: papan tersambung kembali sendiri setelah setiap gangguan tanpa campur tangan, dan platform (ingestion, OTA, basis data) tetap berjalan setelah restart broker. Di grafik D3 (`I6_D3_inferensi.png`), gangguan 1, 2, dan 3–4 tampak sebagai celah. Gangguan 5 terlalu singkat untuk tampak pada skala 1 jam.

## Kesimpulan

I6 **LULUS**: ketiga gangguan terencana dipulihkan sendiri oleh papan dan platform, dengan lama pemulihan 8,7 s (broker), 126 s (cabut daya 2 menit), dan 169,5 s (WiFi 2 menit). Jumlah data yang hilang **cocok persis** antara platform dan log papan: 167 = 167 untuk gangguan WiFi, dan 8 = 8 untuk restart broker. Tidak ada pesan yang ditolak, dan tidak ada duplikat yang tersimpan.

## Temuan

| # | Temuan | Penanggung jawab | Status |
|---|---|---|---|
| 1 | Papan **tidak mengantre** pesan selama offline. Pesan baru dibuang dan dihitung gagal; hanya pesan yang sudah ada di antrean MQTT sebelum putus terdeteksi yang dikirim ulang (7 pesan pada gangguan 2). Akibatnya 167 + 8 + 8 pesan hilang. Rekomendasi: antrean tunda di RAM/flash dan `clean_session=false` | 5A | terbuka |
| 2 | `state/online` saat sambung ulang selalu beralasan `boot` (uptime 1488 s, 1652 s, 413 s). Lampiran B.2 menyediakan alasan `reconnect` | 5A | terbuka |
| 3 | msg_id pesan wasiat (LWT) sama di setiap sambungan dalam satu boot (urutan 5). LWT berikutnya dibuang platform sebagai duplikat, sehingga keadaan *luring* saat daya dicabut tidak tercatat dari LWT. Rekomendasi: msg_id LWT baru di setiap sambungan | 5A | terbuka |
| 4 | Restart ganda (gangguan 4) bertepatan dengan monitor serial yang tersambung ke port USB dan me-reset papan. Ini prosedur uji, bukan galat firmware | 5A/5C | dicatat |
| 5 | Pencatat broker tidak dapat merekam restart broker karena berada di kontainer yang sama; analisis gangguan 5 sepenuhnya dari basis data | 5C | dicatat |
| 6 | Versi pertama `analisis_gangguan.py` menghitung 0 nomor hilang untuk gangguan 2, karena pesan antrean tiba lebih dulu dengan nomor yang lebih kecil. Sudah diperbaiki: batas atas diambil dari nomor terbesar yang tiba dalam 30 s setelah celah. Tabel di atas memakai hitungan yang sudah benar | 5C | selesai |

## Butir belum selesai

- Tangkapan dasbor tab Perangkat saat papan berstatus luring/hilang kontak: tidak diambil; keadaan luring tercatat di basis data (`kejadian_online`, 14:04:04 dan 14:11:59 UTC).
- Persetujuan 5A atas isi berita acara ini.

## Tanda tangan

| Perwakilan 5A | Perwakilan 5C |
|---|---|
| Yusuf Febri Andrian | Reksa Putra Armediansyah |
