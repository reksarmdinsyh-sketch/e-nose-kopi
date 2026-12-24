# Matriks Pengujian Kelas 5C (Lampiran C.2 dan C.3)

**Status resmi** diisi LULUS/GAGAL/BELUM. Untuk uji yang memang memakai muatan
buatan (penolakan, dedup, injeksi), bukti dari server platform sudah sah sebagai
bukti resmi. Uji yang membutuhkan papan 5A tetap BELUM sampai integrasi.
Kolom **Uji lokal** = lingkungan uji lokal (`hasil/contoh_sandbox/`);
bukti server = `hasil/server_20261208/` (VM Azure, data sintetis).

| Kode | Yang diuji | Bukti resmi | Status resmi | Uji lokal (sintetis) |
|---|---|---|---|---|
| T-ING-01 | Bukan JSON → `json_tidak_sah` | `hasil/server_20261208/uji_penolakan.log` | LULUS | LULUS — `contoh_sandbox/uji_penolakan.log` |
| T-ING-02 | Versi skema tidak dikenal → ditolak dan tercatat | `hasil/server_20261208/uji_penolakan.log` | LULUS | LULUS |
| T-ING-03 | Medan wajib hilang → ditolak dengan nama medan | `hasil/server_20261208/uji_penolakan.log` | LULUS | LULUS (`rincian=msg_id`) |
| T-ING-04 | `device_id` muatan ≠ topik → ditolak | `hasil/server_20261208/uji_penolakan.log` | LULUS | LULUS |
| T-ING-05 | Muatan > batas → ditolak tanpa diproses sebagian | `hasil/server_20261208/uji_penolakan.log` | LULUS | LULUS (5487 B > 4096 B) |
| T-MQTT-04 | Dedup QoS 1: baris = pesan unik, sesi diputus | `hasil/server_20261208/bukti_dedup.log` | LULUS | LULUS (300 = 300) |
| T-DB-01 | Batasan keunikan di basis data | `platform/basisdata/skema.sql` (`UNIQUE KEY uq_*_dev_msg (device_id, msg_id)` di setiap tabel muatan) + `hasil/server_20261208/bukti_dedup.log` | LULUS — 300 pesan unik + 40 duplikat + 1 pemutusan paksa → 300 baris | ada di skema |
| T-DB-02 | `mode`, `synthetic` tersimpan dan dipakai menyaring | `laporan_otomatis/query/*.sql` + `hasil/laporan_resmi/stat.json` | LULUS — I5: 0 baris sintetis dalam periode; penyaringan dibuktikan pada laporan sintetis 8 Des | penyaring ada di semua kueri |
| T-DB-03 | Kueri agregasi berjendela waktu atas volume data uji | `hasil/server_20261215/uji_volume_db.log` | LULUS — 200.000 baris di VM: jendela 1 jam ≤ 25 ms, 24 jam ≤ 291 ms, 7 hari ≤ 5,2 s; D3 ≤ 23 ms | LULUS — 100.000 baris (`contoh_sandbox/uji_volume_db.log`) |
| T-DSH-01 | Tiga keadaan perangkat terbedakan | `dok/tangkapan_dasbor/D1_D2_perangkat.png` | SEBAGIAN — papan nyata hanya tertangkap *daring*; luring/hilang kontak butuh I6 (tidak dilaksanakan) | terlihat (daring/luring terberitahu/hilang kontak) |
| T-DSH-02 | Versi firmware di dasbor dari telemetri | `dok/tangkapan_dasbor/D1_D2_perangkat.png` (1.1.1, slot A, 17 Des) | LULUS | ya (`perangkat.fw_version` dari muatan) |
| T-DSH-03 | Kemajuan OTA per perangkat + deteksi mandek | `dok/tangkapan_dasbor/T-OTA-02_D4_berjalan.png`, `T-OTA-04_D4_mandek.png` | LULUS — kemajuan dan MANDEK tampil dengan papan sungguhan (19 Des) | LULUS — `sim_ota_08-mandek.log` |
| T-OTS-01 | Manifes lolos pemeriksaan perangkat | `hasil/ota_status_I3-T-OTA-01.log` + berita acara I3 | LULUS — papan `g07-b01` menerima manifes 1.1.0 dan mencapai CONFIRMED (15 Des) | lolos simulator |
| T-OTS-02 | Jumlah potongan dan hash total konsisten | berita acara I3 | LULUS — 595/595 potongan, SHA-256 total diverifikasi papan (VERIFYING → READY_TO_BOOT) | uji unit `potongan_tersusun_ulang_sama_dengan_hash_utuh` |
| T-OTS-03 | Riwayat kampanye gagal tercatat | `hasil/registri_firmware.csv` (15 Des) + `server_20261208/` | LULUS — papan nyata: `ota-20261215-02` gagal (`tulis_flash_gagal`) dan `ota-20261215-04` rollback tercatat di registri | ya (6 kampanye gagal/rollback) |
| T-STA-01 | Enam kelompok statistik terisi dari data nyata | `hasil/laporan_resmi/stat.json` | SEBAGIAN — penerimaan, ketersediaan, klasifikasi, kelatenan, OTA (8 kampanye) terisi; regresi kosong (model P1 klasifikasi saja) | terisi dari data sintetis |
| T-STA-02 | Angka PDF cocok dengan hitungan manual atas `.dat` | `hasil/laporan_resmi/periksa_manual.md` | LULUS — I5 17 Des dan 19 Des: 28/28 cocok | LULUS 45/45 atas laporan server 8 Des (`server_20261208/periksa_manual_T-STA-02.md`) |
| T-STA-03 | Uji hipotesis lengkap (asumsi, efek, selang) | `dok/laporan.pdf` | TIDAK DAPAT DIUJI pada data nyata — hanya 1 papan (butuh ≥ 2 perangkat) | ya di laporan otomatis sintetis |
| T-REP-01 | Rantai laporan satu perintah | `hasil/server_20261208/laporan/log_pembangkitan_*.txt` | LULUS | LULUS |
| T-REP-02 | Dua jalan atas periode sama → statistik sama | `hasil/laporan_resmi/reproduksi_20261219T160318Z.txt` (dan `_20261217T170007Z`) | LULUS — I5 final: `stat.json` identik (`e1c15bb7…`) | LULUS (hash identik) |
| T-REP-03 | Halaman metadata lengkap | `hasil/laporan_resmi/laporan_20261217.pdf` | LULUS — versi MySQL 9.7.4, gnuplot 6.0.2, pdfTeX, Python/NumPy/SciPy, hash kueri | ada |
| T-SEC-01 | Karakter khusus LaTeX tidak merusak PDF | `hasil/server_20261208/uji_penolakan.log` + `laporan/` | LULUS | LULUS (ditolak pola / dibersihkan + disandikan) |
| T-SEC-02 | Pola perintah shell tidak dieksekusi | `hasil/server_20261208/laporan/log_pembangkitan_*.txt` | LULUS | LULUS (berkas penanda tidak tercipta) |
| T-SEC-03 | pdflatex tanpa shell escape | `laporan_otomatis/jalankan.sh` | LULUS | ya (`-no-shell-escape`, `openin_any=p`) |
| ACL broker | Akun uji tidak dapat menerbitkan `ota/offer`, `ota/chunk`, atau di tenant lain | `hasil/uji_acl.log` (Railway, 19 Des 13:16 UTC) | LULUS — 4/4 | – |
| T-SEC-04 | Arsip dan riwayat commit bebas kredensial | keluaran pemindaian | **GAGAL** pada riwayat lama — lihat README §7 | rotasi rahasia wajib |

## Integrasi bersama (C.3)

Langkah dan perintah tiap sesi: `dok/panduan_integrasi.md`.

| Kode | Yang diuji | Bukti | Status |
|---|---|---|---|
| I1 | Kontrak diperiksa silang, satu muatan contoh diurai | `kontrak/berita_acara_integrasi_I1_20261215.md` | LULUS — kontrak v1.0 dibekukan 15 Des; muatan `g07-b01` tersimpan (tinggal nama & tanda tangan) |
| I2 | Telemetri ≥ 30 menit, selisih dijelaskan dengan angka | `kontrak/berita_acara_integrasi_I2_20261217.md`, `hasil/sesi_I2_20261217T154807Z/` (17 Des: 1.860/1.860 inference, 31/31 health, 0 msg_id hilang) | LULUS |
| I3 | Kampanye OTA berhasil di papan | `kontrak/berita_acara_integrasi_I3_20261215.md` | LULUS — 0.1.0 → 1.1.0, 595/595, CONFIRMED (15 Des) |
| I4 | Kampanye OTA gagal + rollback di papan | `kontrak/berita_acara_integrasi_I4_20261215.md` | LULUS — 1.2.0-failtest → ROLLED_BACK (self_test_gagal) → kembali 1.1.0 (15 Des) |
| I5 | Laporan PDF atas periode I2–I4, data sintetis tersaring | `hasil/laporan_resmi/laporan_20261219.pdf` (periode 17 Des 15:00 – 19 Des 16:00 UTC) | LULUS — mencakup I2, I6, 8 kampanye OTA; data I3/I4 tertahan di VM Azure |
| I6 | Ketahanan: jaringan putus, broker mati, papan mati paksa | `kontrak/berita_acara_integrasi_I6_20261219.md`, `hasil/analisis_I6_20261219T1359Z.md` | LULUS (19 Des) — hilang 167 = 167, 8 = 8 dengan log 5A |

## Uji OTA di papan 5A (matriks 5A, kampanye dijalankan 5C)

Skenario T-OTA dinilai pada Kelas 5A (Tabel 10.1, rubrik 5A level 4 menuntut T-OTA-01..07),
tetapi kampanyenya dijalankan server 5C. Perintah: `dok/panduan_integrasi.md` §T-OTA.

| Kode | Skenario | Bukti | Status |
|---|---|---|---|
| T-OTA-01 | Pembaruan normal | `hasil/ota_status_I3-T-OTA-01.log` | LULUS (I3, 15 Des) |
| T-OTA-02 | Hash salah | `hasil/ota_status_T-OTA-02.log` | LULUS (19 Des, `ota-20261219-02`) — 595/595 lalu FAILED `hash_tidak_cocok` |
| T-OTA-03 | Unduhan terputus | `hasil/ota_status_T-OTA-03.log` | LULUS (19 Des, `ota-20261219-03`) — FAILED `unduh_tidak_lengkap` pada 181/595 oleh tenggat unduh 60 s papan; pemutusan dari server teruji pada `ota-20261219-08` (T-OTA-03b): berhenti 100/209, FAILED 120 s kemudian |
| T-OTA-04 | Gagal uji mandiri | `hasil/ota_status_I4-T-OTA-04.log` | LULUS (I4, 15 Des) |
| T-OTA-05 | Gagal boot | `hasil/ota_status_T-OTA-05.log` | LULUS (19 Des, `ota-20261219-06`) — `ROLLED_BACK boot_gagal_watchdog`, kembali ke 1.1.1 dalam 8 s |
| T-OTA-06 | Turun versi ditolak | `hasil/ota_status_T-OTA-06.log` | LULUS (19 Des, `ota-20261219-01`) — 0.1.0 ditolak `versi_turun`, 0 potongan |
| T-OTA-07 | Potongan ganda | `hasil/ota_status_T-OTA-07.log` | LULUS (19 Des, `ota-20261219-07`) — 1.139 ack untuk 599 potongan unik, CONFIRMED di 1.2.1 |
