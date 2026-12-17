# Panduan Sesi Integrasi 5A-07 ↔ 5C-07 (I1–I6)

Semua pekerjaan sisi 5C sudah menjadi **satu perintah per uji**. Saat papan 5A
(`g07-b01`) tersambung, 5C cukup menjalankan perintah di bawah. Semua bukti
dan draf berita acara terbentuk otomatis.

Semua perintah dijalankan **di VM** (`ssh azureuser@85.211.192.117`), dari
salinan repo `~/iot5`:

```bash
cd ~/iot5 && git pull
. ~/iot5/.venv/bin/activate                                    # paket Python (pymysql, paho, numpy, scipy)
set -a; . ~/.iot5_uji.env; . /etc/iot5/platform.env; set +a   # kredensial: tidak pernah ditampilkan
cd platform/alat_uji
```

Penyiapan sekali (bila `~/iot5/.venv` belum ada; Ubuntu 24.04 menolak `pip install` ke Python sistem):

```bash
sudo apt install -y python3-venv
python3 -m venv ~/iot5/.venv && ~/iot5/.venv/bin/pip install -q -r ~/iot5/laporan_otomatis/requirements.txt
```

| Butir | Nilai |
|---|---|
| Broker | `85.211.192.117:1883`, tanpa TLS di v1.0 (keterbatasan tercatat) |
| Akun papan | `g07-b01`, sandi dikirim lewat DM pribadi, disimpan 5A di `wifi_config.txt` (gitignored) |
| Topik | `iot5/kel-07/g07-b01/<kategori>/<subtopik>` |
| Dasbor 5C | `http://85.211.192.117:8081` |
| Kontrak | `kontrak/kontrak_mqtt_v1.0.md`, `kontrak/kontrak_ota_v1.0.md`, contoh muatan di `kontrak/catatan_untuk_5A.md` |

---

## 0. Setiap kali papan dicoba: diagnosis

```bash
python3 cek_perangkat.py --jam 2                     # keadaan, jumlah baris per tabel, pesan yang ditolak + alasannya
python3 cek_perangkat.py --jam 2 --muatan --md ../../hasil/cek_g07-b01.md   # muatan lengkap, simpan
```

Bila kontrak dilonggarkan setelah pesan terlanjur ditolak, pasang versi baru
lalu proses ulang surat matinya (waktu terima asli dipertahankan; penghitung
penerimaan tidak diubah; baris surat mati tetap ada dengan tanda hasilnya):

```bash
cd ~/iot5 && git pull && ./deploy/perbarui_platform.sh     # migrasi DB, build, pasang biner+skema, restart (rollback otomatis)
python3 platform/alat_uji/proses_ulang_surat_mati.py --device g07-b01
```

Keluaran `cek_perangkat.py` tidak memuat sandi dan **boleh ditempel ke grup 5A**. Setiap
penolakan menyebut medan (jalur JSON) dan aturan yang dilanggar, misalnya
`nilai_tidak_diizinkan: /alarm/jenis: "x" is not one of [...]`. Ulangi sampai
tabel "Pesan ditolak" kosong.

## I1. Kontrak dibekukan, satu muatan contoh diurai

Prasyarat (disepakati di grup, lalu dicatat di berita acara):

- [ ] Tugas model: P1 / P2 / P3 → isi `tugas` di kontrak MQTT §4.1
- [ ] Urutan kanal s00–s07 sesuai `catatan_untuk_5A.md` §2 (atau koreksi 5A)
- [ ] Cara tulis potongan OTA: *offset* atau *terima berurutan* (kontrak OTA §5). Esp-hal-ota menulis berurutan, jadi pilihan yang wajar adalah *terima berurutan* (penyimpangan dari teks B.2 dicatat)
- [ ] Nilai yang sudah disepakati: chunk 2048 B, satu ack per potongan, `timeout_unduh_s` 300, `timeout_self_test_s` 90, alarm `inferensi_lambat`, JSON ≤ 4096 B, tanpa TLS

Uji: 5A menerbitkan satu pesan `telemetry/inference` dan satu `state/online`.

```bash
python3 sesi_integrasi.py --kode I1 --durasi 120
```

Isi kolom 5A di `kontrak/berita_acara_integrasi_I1_<tanggal>.md`, lalu
ubah kepala kontrak menjadi **v1.0 — dibekukan <tanggal>**.

## I2. Telemetri ≥ 30 menit, selisih dijelaskan dengan angka

5A: papan menyala normal (mode `replay` atau `live`, `synthetic=false`), dan
**mencatat jumlah pesan yang diterbitkan per topik** (penghitung di firmware
atau log serial).

Sesi panjang dijalankan di `tmux`, supaya tetap berjalan bila SSH putus atau
laptop tidur (keluar dari tmux tanpa menghentikan: Ctrl+B lalu D; masuk lagi:
`tmux attach -t i2`):

```bash
tmux new -s i2
cd ~/iot5 && . .venv/bin/activate && set -a; . ~/.iot5_uji.env; . /etc/iot5/platform.env; set +a
python3 platform/alat_uji/sesi_integrasi.py --kode I2 --durasi 1860      # 31 menit
```

Selama sesi: jangan restart platform/broker dan jangan jalankan uji volume.

Hasil: `hasil/sesi_I2_<stempel>/{rekaman.jsonl,ringkasan.md}` dan draf
berita acara dengan kolom "tersimpan menurut 5C" sudah terisi. Kolom
**"terbit menurut 5A"** diisi dari angka 5A, lalu selisihnya dijelaskan:

- selisih 5C (broker vs DB) dihitung skrip dan seharusnya 0;
- selisih 5A vs broker untuk `telemetry/raw` (QoS 0) adalah pesan yang hilang di jaringan, dan memang dibolehkan kontrak;
- untuk QoS 1, ulangan `msg_id` ditampilkan terpisah, dan DB menyimpan satu (dedup).

Ambil tangkapan dasbor (Perangkat, Inferensi, Penerimaan) untuk T-DSH-01/02
selama sesi ini, simpan di `dok/tangkapan_dasbor/`.

## I3. Kampanye OTA berhasil di papan

5A menyerahkan biner aplikasi (keluaran `espflash save-image`) versi lebih
tinggi dari yang berjalan, misalnya `firmware-1.1.0.bin`, beserta SHA-256-nya.
Taruh biner di `~/fw/` (jangan di repo).

```bash
sha256sum ~/fw/firmware-1.1.0.bin                  # cocokkan dengan angka dari 5A
python3 kampanye_ota.py --label I3-T-OTA-01 --versi 1.1.0 --berkas ~/fw/firmware-1.1.0.bin
```

Skrip mengunggah ke registri, membuat kampanye, memantau sampai CONFIRMED, lalu
menulis `hasil/ota_status_I3-T-OTA-01.log` dan `hasil/registri_firmware.csv`.
Ambil tangkapan halaman OTA di dasbor selama unduhan (T-DSH-03).

Uji tambahan (papan sama, berurutan):

```bash
python3 kampanye_ota.py --label T-OTA-02 --versi 1.1.1 --berkas ~/fw/firmware-1.1.1.bin --uji hash_salah     # papan harus FAILED hash_tidak_cocok
python3 kampanye_ota.py --label T-OTA-07 --versi 1.1.1 --uji potongan_ganda                                    # potongan ganda/acak, tetap CONFIRMED
python3 kampanye_ota.py --label T-OTA-06 --versi 0.1.0 --berkas ~/fw/firmware-0.1.0.bin --uji turun_versi     # versi awal papan; setelah I3 papan di 1.1.0, jadi ini turun versi yang harus ditolak papan
```

### Sisa skenario T-OTA (matriks 5A), setelah I4

Papan sekarang 1.1.0 (slot B). Setiap kampanye ±2–4 menit; kabari 5A dulu agar log serial direkam.

```bash
# T-OTA-02 hash salah: manifes membawa SHA-256 salah; papan harus FAILED hash_tidak_cocok, tetap 1.1.0
python3 platform/alat_uji/kampanye_ota.py --label T-OTA-02 --versi 1.2.0-failtest --kanal uji --uji hash_salah
# T-OTA-03 unduhan terputus: server berhenti setelah 200 potongan; papan harus FAILED unduh_tidak_lengkap ≤ 60 s
python3 platform/alat_uji/kampanye_ota.py --label T-OTA-03 --versi 1.2.0-failtest --kanal uji --putus-setelah 200 --timeout-unduh 60
# T-OTA-06 turun versi: papan harus menolak di OFFERED (versi_turun), tanpa mengunduh
python3 platform/alat_uji/kampanye_ota.py --label T-OTA-06 --versi 0.1.0 --berkas ~/fw/<biner-0.1.0>.bin --uji turun_versi
# T-OTA-07 potongan ganda/acak: perlu versi lebih tinggi yang lulus uji mandiri (mis. 1.1.1 dari 5A)
python3 platform/alat_uji/kampanye_ota.py --label T-OTA-07 --versi 1.1.1 --berkas ~/fw/<biner-1.1.1>.bin --uji potongan_ganda
# T-OTA-05 gagal boot: biner -failtest yang gagal boot (watchdog/app rollback), dari 5A
python3 platform/alat_uji/kampanye_ota.py --label T-OTA-05 --versi 1.3.0-failtest --berkas ~/fw/<biner-gagal-boot>.bin --kanal uji
```

## I4. Kampanye OTA gagal + rollback di papan

5A menyerahkan varian `-failtest` (self-test sengaja gagal), yang **hanya**
boleh lewat kanal `uji`:

```bash
python3 kampanye_ota.py --label I4-T-OTA-04 --versi 1.2.0-failtest --berkas ~/fw/firmware-1.2.0-failtest.bin --kanal uji
```

Hasil yang diharapkan: `ROLLED_BACK (self_test_gagal)`, lalu papan kembali ke
versi lama dan melapor `CONFIRMED (rollback_selesai)`. Dasbor harus
menampilkan versi lama lagi (D2 diambil dari telemetri).

## I5. Laporan PDF resmi atas periode I2–I4

Pilih periode berjam bulat yang **sudah lewat** dan mencakup I2–I4:

```bash
cd ~/iot5/laporan_otomatis
./laporan_resmi.sh 2026-12-16T08:00:00Z 2026-12-16T12:00:00Z
```

Satu perintah ini menjalankan rantai laporan dua kali dan membandingkan hash
`stat.json` (T-REP-02). Setelah itu ia memeriksa angka PDF terhadap hitungan
manual atas `dat/` (T-STA-02), menyalin `nilai.tex`, `gbr/`, `dat/`, dan
`gnuplot/` ke `dok/`, mengompilasi `dok/laporan.pdf`, dan menyimpan bukti ke
`hasil/laporan_resmi/`. Data sintetis otomatis tersaring. Jangan menambahkan
`--sertakan-sintetis`, karena argumen itu hanya untuk uji rantai.

## I6. Ketahanan

Satu sesi rekaman yang panjang, dengan tiga gangguan berjarak:

```bash
python3 sesi_integrasi.py --kode I6 --durasi 1500 &     # 25 menit
```

| Menit | Gangguan | Siapa | Yang diharapkan |
|---|---|---|---|
| 3 | Matikan hotspot/WiFi papan 2 menit | 5A | `hilang_kontak` (LWT) setelah ±1,5 × keepalive, lalu `online` lagi; `reconnect_count` naik |
| 10 | `sudo systemctl stop mosquitto; sleep 60; sudo systemctl start mosquitto` | 5C | papan dan platform tersambung ulang sendiri, platform berlangganan ulang di setiap ConnAck |
| 17 | Cabut daya papan, nyalakan lagi setelah 1 menit | 5A | `hilang_kontak`, lalu `online` dengan `reset_reason` power-on; `uptime_ms` kembali kecil |

Mematikan broker juga memutus sistem lama (`enose`) selama 60 detik. Beri tahu grup dulu.
Catat jam tiap gangguan di berita acara I6. Ringkasan sesi menunjukkan selisih
per topik, dan tabel `kejadian_online` menunjukkan setiap transisi keadaan.

---

## Menyerahkan bukti ke repo

VM tidak memegang kredensial push. Kemas bukti di VM, unduh ke laptop, lalu
commit dari laptop (atau unggah ke Claude):

```bash
# di VM
cd ~/iot5 && tar czf ~/bukti_$(date -u +%Y%m%d).tgz hasil/ kontrak/berita_acara_integrasi_I* dok/laporan.pdf dok/nilai.tex dok/gbr dok/dat
# di laptop (PowerShell)
scp azureuser@85.211.192.117:~/bukti_*.tgz .
```

Atau satu perintah yang juga membangkitkan berkas wajib Listing 15.2
(`penghitung_penerimaan.csv`, `surat_mati_contoh.csv`, `registri_firmware.csv`,
`kampanye_ota.csv`, `bukti_dedup.log`) dan memindai rahasia:

```bash
cd ~/iot5 && . .venv/bin/activate && set -a; . /etc/iot5/platform.env; set +a
./deploy/kumpulkan_bukti.sh
```

Sebelum penyerahan akhir, buat arsip dan pindai rahasia:

```bash
./deploy/buat_arsip.sh M4      # IoT5_5C_07_M4.zip + sha256; gagal bila ada pola rahasia
```

## Pemetaan uji → perintah

| Uji | Perintah | Bukti |
|---|---|---|
| I1 | `sesi_integrasi.py --kode I1` | berita acara I1 |
| I2, T-MQTT-04 (papan) | `sesi_integrasi.py --kode I2 --durasi 1860` | `hasil/sesi_I2_*`, berita acara I2 |
| I3, T-OTA-01/02/06/07, T-OTS-01..03 | `kampanye_ota.py …` | `hasil/ota_status_*.log`, `hasil/registri_firmware.csv` |
| I4, T-OTA-04/05 | `kampanye_ota.py --kanal uji …` | `hasil/ota_status_I4-*.log` |
| I5, T-REP-02/03, T-STA-01..03 | `laporan_resmi.sh <awal> <akhir>` | `hasil/laporan_resmi/`, `dok/laporan.pdf` |
| I6 | `sesi_integrasi.py --kode I6 --durasi 1500` + gangguan | `hasil/sesi_I6_*`, berita acara I6 |
| T-DB-03 | `uji_volume.py --n 200000` | `hasil/uji_volume_db.log` |
| T-SEC-04 | `deploy/buat_arsip.sh M<n>` | `IoT5_5C_07_M<n>.sha256.txt` |
| diagnosis | `cek_perangkat.py` | ditempel ke grup |
