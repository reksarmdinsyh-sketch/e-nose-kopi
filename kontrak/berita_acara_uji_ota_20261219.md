# Berita Acara Uji OTA Lanjutan (T-OTA-02 s.d. T-OTA-07) — 19 Desember 2026

Kampanye OTA dari server 5C (Railway) ke papan `g07-b01` milik 5A. Uji ini melengkapi I3 (T-OTA-01, 15 Des) dan I4 (T-OTA-04, 15 Des).

| Butir | Isi |
|---|---|
| Tanggal, waktu (WIB) | 2026-12-19, 21:50–22:25 |
| Peserta 5A | Yusuf Febri Andrian dan Mohammad Eka Jauhar Ismail (Kelompok 7, kelas 5A) |
| Peserta 5C | Reksa Putra Armediansyah, Faris Ahmad Holili (Kelompok 7, kelas 5C) |
| Kontrak | OTA v1.0, ditambah amandemen A2 (§12) mulai kampanye `-06` |
| Papan sebelum uji | firmware 1.1.1 (kode 10101), slot A |
| Bukti 5C | `hasil/ota_status_T-OTA-0x.log`, `hasil/registri_firmware.csv`, `hasil/kampanye_ota.csv`, `hasil/urutan_kirim_T-OTA-07.csv`, `hasil/ota_hitungan_kirim_ack_04_07.png`, `dok/tangkapan_dasbor/T-OTA-*.png` |
| Bukti 5A | `hasil/5A_20261219/ota/` (`log_serial_ota_negatif.log`, `ringkas_ota_negatif.json`, `biner_ota*.json`) |

Jam di sisi papan berasal dari log laptop 5A (±20 s lebih awal dari jam server).

## Biner (SHA-256 dicocokkan 5C terhadap `biner_ota*.json` 5A sebelum diunggah)

| Versi | Kode | Kanal | Ukuran (B) | Potongan | SHA-256 | CRC32 |
|---|---|---|---|---|---|---|
| 0.1.0 | 100 | rilis | 1.218.416 | 595 | `e3cc86b2ee36cdb96b83938231e3f5a3cfa5b9015e3907af68b25b796eb2b1b0` | `e2b2b0af` |
| 1.2.0-failtest | 10200 | uji | 1.218.096 | 595 | `43ab56a45e79b71994c783ea19ddb7178516ce6f7ed78fd916db9fc0ba0f45e8` | `c275e853` |
| 1.2.1 | 10201 | rilis | 1.225.120 | 599 | `98a9eccc60bc21514415fd22c5a8f95018610d832e1a7242c33ea210cc4b611a` | `fea64f98` |
| 1.2.2-bootfail | 10202 | uji | 427.120 | 209 | `26037fff6463be51910055c8e58d8ecdef6dabff6eee01a7d32514e9c01655f5` | `5b07d557` |

## Hasil

| Uji | Kampanye | Skenario | Server (jam WIB server) | Papan (jam laptop 5A) | Hasil |
|---|---|---|---|---|---|
| **T-OTA-06** turun versi | `ota-20261219-01` | 0.1.0 ke papan 1.1.1, `allow_downgrade=false` | dibuat 21:50:54; FAILED `versi_turun` di detik 2; 0/595 potongan | 21:50:34 FAILED `versi_turun` → IDLE | **LULUS** |
| **T-OTA-02** hash salah | `ota-20261219-02` | `fw_sha256` di manifes dirusak 1 digit; hash tiap potongan tetap benar | dibuat 21:53:34; 590/595 di detik 138; 595/595 dan FAILED `hash_tidak_cocok` di detik 140 | OFFERED 21:53:14, DOWNLOADING 21:53:19, VERIFYING 21:55:32, FAILED `hash_tidak_cocok` 21:55:33 → IDLE (MQTT putus 1× saat unduh) | **LULUS** |
| **T-OTA-03** unduhan tidak lengkap | `ota-20261219-03` | `timeout_unduh_s` 60, laju 6/s (595 potongan butuh ±100 s) | dibuat 21:57:05; 351 kiriman, 1 putaran; FAILED `unduh_tidak_lengkap` di detik 66 pada 181/595 | DOWNLOADING 21:56:50 → FAILED `unduh_tidak_lengkap` 21:57:51 (61 s) → IDLE | **LULUS** (lihat temuan 1) |
| T-OTA-04 ulang | `ota-20261219-04` | 1.2.0-failtest normal | dibuat 22:00:42; 794 kiriman, 3 putaran; 584/595 di-ack; seq **400–410** tidak pernah sampai; dasbor menandai **MANDEK** | DOWNLOADING 22:00:27; MQTT putus 22:01:27–35 dan 22:02:40–48; FAILED `unduh_tidak_lengkap` 22:05:27 (timeout 300 s) → IDLE, tetap 1.1.1 | tidak selesai; T-OTA-04 **LULUS di I4** (15 Des) |
| (T-OTA-04 ulang ke-2) | `ota-20261219-05` | 1.2.0-failtest, `timeout_unduh_s` 600 | pengirim terhenti karena kontainer Railway di-deploy ulang saat variabel A2 diterapkan; ditutup lewat API `batal` (±22:18, `dibatalkan_server`) | OFFERED 22:09:22, DOWNLOADING, 400 potongan diterima, 5 kejadian *brownout*, MQTT putus 1× | dibatalkan (temuan 3) |
| **T-OTA-05** gagal boot | `ota-20261219-06` | 1.2.2-bootfail, laju 5/s, `timeout_unduh_s` 600 (A2) | 209/209 di detik ±45; REBOOTING detik 46; hasil `rollback`, alasan `boot_gagal_watchdog` di detik 54 | DOWNLOADING 22:18:52; VERIFYING → READY_TO_BOOT → REBOOTING 22:19:34; boot 1.2.2-bootfail slot B 22:19:38 (crash); boot 1.1.1 slot A 22:19:39; ROLLED_BACK `boot_gagal_watchdog` dan CONFIRMED `rollback_selesai` 22:19:44 | **LULUS** |
| **T-OTA-07** potongan ganda | `ota-20261219-07` | 1.2.1; semua 599 potongan dikirim dua kali, urutan acak deterministik (benih FNV-1a dari `campaign_id`; urutan putaran 1 di `urutan_kirim_T-OTA-07.csv`); laju 5/s (A2) | 599/599; VERIFYING detik 234; REBOOTING detik 236; CONFIRMED detik 245, hasil `berhasil`; **1.139 ack untuk 599 seq unik** (540 potongan ganda di-ack), 0 ditolak, 0 hash salah; kiriman 1.139–1.198, karena server berhenti saat papan melapor VERIFYING | DOWNLOADING 22:20:25; 599/599 22:24:14; boot 1.2.1 slot B 22:24:18; SELF_TEST → CONFIRMED → IDLE 22:24:24 | **LULUS** |
| **T-OTA-03b** pemutusan dari server | `ota-20261219-08` | 1.2.2-bootfail ke papan 1.2.1; server berhenti setelah 100 potongan di-ack (`--putus-setelah 100`), `timeout_unduh_s` 120 | dibuat 22:57:15; PUTUS di detik 24 (100/209); FAILED di detik 124; 101 kiriman | DOWNLOADING lalu FAILED `unduh_tidak_lengkap` 120,3 s setelah DOWNLOADING, tetap 1.2.1 (5A mencatat 112 potongan diterima; selisih dengan 100 belum terjelaskan) | **LULUS** |

Papan sekarang menjalankan **1.2.1** (slot B).

## Temuan

| # | Temuan | Penanggung jawab | Status |
|---|---|---|---|
| 1 | T-OTA-03 (kampanye `-03`) tidak berjalan seperti rancangan alat; pemutusan dari server kemudian teruji pada T-OTA-03b (`-08`). Pembatalan server di 200 potongan tidak pernah terpicu, karena `timeout_unduh_s` 60 sudah habis lebih dulu pada laju 6/s. Yang teruji adalah **tenggat unduh di papan**: papan sendiri menghentikan unduhan pada 181/595 dan berakhir FAILED `unduh_tidak_lengkap` tanpa memakai firmware setengah jadi. Tujuan T-OTA-03 (unduhan tidak lengkap gagal rapi) tetap terpenuhi | 5C | dicatat |
| 2 | Pada kampanye `-04`, 11 potongan berurutan (seq 400–410) tidak sampai setelah 3 putaran, karena MQTT papan dua kali putus ±8 s oleh jaringan seluler 5A. Ack yang semula tampak hilang (582) ternyata hanya terlambat; hitungan akhir 584 = 584 di papan. Deteksi **MANDEK** di dasbor bekerja dengan papan sungguhan (T-DSH-03) | 5A/5C | ditangani lewat amandemen A2 |
| 3 | Kampanye `-05` dimulai sebelum deploy ulang untuk A2 selesai, sehingga pengirimnya terhenti saat kontainer diganti dan kampanye tertinggal berstatus *berjalan*. Kampanye baru ditolak (`masih dalam kampanye`) sampai `-05` ditutup lewat API. Prosedur: jangan memulai kampanye saat deploy sedang berlangsung | 5C | dicatat |
| 4 | Server belum menunda kiriman ketika papan offline. Untuk A2 dipakai putaran dan jeda yang lebih panjang. Disarankan ke 5A memakai `clean_session=false` | 5C/5A | terbuka |
| 5 | Log papan pada kampanye `-05` mencatat 5 kejadian *brownout* (tegangan turun) | 5A | perlu dicek 5A |

## Tanda tangan

| Perwakilan 5A | Perwakilan 5C |
|---|---|
| Yusuf Febri Andrian | Reksa Putra Armediansyah |
