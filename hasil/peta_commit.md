# Peta hash commit lama → baru

Pada 18 Desember 2026, identitas penulis commit di branch `penyesuaian-panduan-iot5` diseragamkan menjadi identitas kelompok (`Kelompok 7 5C`). Hash commit ikut berubah, tetapi **isi berkas setiap commit tidak berubah**.

Dokumen yang ditulis sebelum tanggal itu mengutip hash lama. Pakai tabel ini untuk menemukan commit yang sama:

- berita acara I1: `2a870fb`
- berita acara I3: `9e4aeb8`
- berita acara I2: `f15bfc5`
- `hasil/server_20261208/README.md`: `77c9436`, `f05e558`

| Hash lama | Hash baru | Pesan commit |
|---|---|---|
| `a0e9ac8` | `7d2c8bc` | Sesuaikan sisi 5C dengan Panduan Penugasan IoT 5A & 5C |
| `f05e558` | `1e04960` | Isi identitas Kelompok 7 dan perbarui catatan kredensial |
| `77c9436` | `15de271` | OTA: fw_crc32 pelengkap di manifes; catatan integrasi untuk 5A |
| `b26a4e7` | `436b24e` | Bukti uji platform di server VM Azure (8 Des 2026, data sintetis) |
| `411bfa2` | `e1406af` | Revisi perangkat menjadi g07-b01; potongan OTA 2048 byte |
| `a8fccb2` | `cc99975` | Laporan akhir 5C: draf lengkap bab non-data |
| `68a3c53` | `a12a1f4` | Broker: ACL untuk konfigurasi Mosquitto yang ada + skrip pasang & uji |
| `6ec4037` | `d21dffe` | Kontrak: self-test 90 s, alarm inferensi_lambat, tanpa TLS pada v1.0 |
| `adf9509` | `1aa8404` | Alat integrasi siap pakai: sesi_integrasi, kampanye_ota, cek_perangkat, uji_volume, laporan_resmi (T-REP-02 + T-STA-02), buat_arsip, panduan I1-I6 |
| `0322bde` | `668cbbb` | Panduan integrasi: aktifkan virtualenv Python di VM; abaikan .venv |
| `bef40ce` | `93de85a` | Label boleh memuat titik (muatan nyata 5A ace-0.1-eth-0.3); uji unit; uji_volume per jendela 1/24/168 jam |
| `2a870fb` | `3645ee8` | Proses ulang surat mati (POST /api/surat-mati/proses-ulang, migrasi 002), terapkan_migrasi.py, perbarui_platform.sh dengan rollback |
| `5f7af8d` | `89fa756` | Pindahkan log uji volume lokal ke contoh_sandbox (bentrok dengan bukti server di VM) |
| `adcda2e` | `80181d5` | Bukti server 15 Des: T-DB-03 LULUS (200k baris, per jendela waktu) |
| `9e4aeb8` | `6ee683c` | I1: kontrak MQTT/OTA v1.0 dibekukan (P1, kanal s01-s16, OTA offset, synthetic false), berita acara I1, batas firmware 4 MiB |
| `9e80b2b` | `7e4d6cf` | sesi_integrasi: Ctrl+C saat jeda akhir tidak membuang ringkasan; I1 temuan 4 selesai; panduan I2 pakai tmux |
| `b4e8568` | `aa954ee` | kampanye_ota: tolak bila sha256 berkas beda dengan versi di registri; pensiunkan_firmware_tiruan.py (versi tiruan simulator bentrok dengan 1.1.0 asli 5A) |
| `7014cfa` | `71c9cc8` | pensiunkan_firmware_tiruan: opsi --versi untuk entri apa pun catatannya |
| `d6e6b59` | `29453ac` | I3 LULUS: OTA 0.1.0 -> 1.1.0 di papan g07-b01 (595/595, CONFIRMED); berita acara I3; T-OTS-01/02 LULUS |
| `cb897c4` | `6421a67` | I3 temuan 2 selesai: laju OTA 6 potongan/s |
| `c8b37a8` | `a4a85ce` | Berita acara I3: konfirmasi 5A, commit 5A 06ab8c1 |
| `7f6400f` | `4f1eb65` | I4 LULUS: 1.2.0-failtest rollback ke 1.1.0 di papan (595/595, 1 putaran); berita acara I4; T-OTS-03 dengan data nyata |
| `bba21bc` | `e80e678` | kampanye_ota: cetak nilai manifes dan peringatkan bila beda kontrak; berita acara I3/I4: temuan timeout self-test 60 vs 90, konfirmasi log serial 5A |
| `ae2fb7f` | `96964b4` | Temuan timeout self-test selesai: platform.env VM sesuai kontrak OTA v1.0 |
| `f10b872` | `c900294` | Penyesuaian panduan: T-OTA-03 (--putus-setelah), kumpulkan_bukti.sh (berkas wajib 15.1.2), atribusi D1 di referensi, laporan diperbarui (I1/I3/I4, temuan integrasi, koreksi laju/cara tulis/TLS), README & matriks terkini |
| `07d576f` | `16d6d36` | Pengganti VM Azure (langganan dinonaktifkan 17 Des): platform di laptop WSL + terowongan bore/cloudflared; dasbor prabangun; amandemen alamat broker A1; transkrip bukti I3/I4 |
| `fd65b58` | `e3c7f32` | Railway: Dockerfile (platform + Mosquitto satu kontainer), mulai.sh, pemuat skema idempoten, railway.toml, panduan |
| `c8f1006` | `3c84f91` | Railway: alat uji + rantai laporan di kontainer (Console), endpoint unduh ber-token, volume /data; dokumen pindah ke Railway (broker caboose.proxy.rlwy.net:13537) |
| `0c15b38` | `63d5573` | Railway: pustaka Python hanya lewat pip (hindari konflik PyMySQL milik Debian) |
| `f15bfc5` | `4ed3cda` | Railway: port HTTP tetap 8080 (PORT dari Railway bisa 1883 dan bentrok dengan broker) |
| `97ae4eb` | `f1eb13c` | I2 LULUS 17 Des: berita acara, matriks, laporan (1860/1860 inference, 31/31 health, msg_id tanpa celah) |
| `e4a97e1` | `aab2111` | BA I2: tempat SHA-256 firmware 1.1.1 |
| `c949a0b` | `eaa049d` | Tangkapan dasbor D1-D6 (17 Des, selama I2) masuk lampiran; T-DSH-02 LULUS; rotasi sandi g07-b01 dicatat |
| `c7b3351` | `f4ad7ec` | Isi nama, NRP, pembagian kerja, peserta dan perwakilan 5C |
| `e1be181` | `ca5a9c1` | I5 LULUS: nilai.tex, gambar, dat, gnuplot dari jalan resmi 17 Des; pembahasan; I6 dan T-OTA-02/03/05/06/07 dilaporkan tidak dilaksanakan (Bagian 14.3); alamat Railway; laporan.pdf |
| `ab91953` | `29a9d51` | Bukti Railway: rekaman mentah I2, jalan resmi I5 (laporan_resmi), penghitung dan registri |
| `b0f981a` | `b28d81f` | Persiapan sesi 18 Des: analisis_gangguan.py (I6 dari DB: celah, msg_id hilang, antrean, LWT, restart), uji_acl.sh jalan di Railway, panduan sesi malam |
