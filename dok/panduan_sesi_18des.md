# Panduan sesi 18 Desember malam: I6, T-OTA-02..07, I5 ulang

Semua perintah dijalankan di **Console Railway** (layanan `e-nose-kopi`), diawali sekali dengan:

```bash
cd /app && set -a; . /app/alat.env; set +a
```

Jam di perintah memakai **UTC (WIB − 7 jam)**. Catat jam WIB setiap gangguan di kertas atau di chat dengan 5A.

## 0. Persiapan 5C (sebelum 5A siap)

1. Unggah biner 5A lewat dasbor, di tab **OTA**: masukkan token admin, lalu isi **Unggah firmware ke registri**:

   | Versi | Kanal | Berkas | SHA-256 yang harus tampil |
   |---|---|---|---|
   | `1.1.0` | rilis | `simpul-p1-1.1.0.bin` | `6475badf…` |
   | `1.2.0-failtest` | uji | `simpul-p1-1.2.0-failtest.bin` | `43ab56a4…` |
   | versi baru > 1.1.1 dari 5A (mis. `1.1.2`) | rilis | dari 5A | cocokkan dengan 5A |
   | biner gagal-boot dari 5A (mis. `1.3.0-failboot`) | uji | dari 5A | cocokkan dengan 5A |

2. Uji ACL broker Railway (T-SEC):
   ```bash
   bash deploy/mosquitto/uji_acl.sh
   ```
   Hasil yang diharapkan: `ringkasan: 4/4 LULUS`.

## 1. I6 ketahanan (±25 menit, bersama 5A)

1. Rekam 15 menit:
   ```bash
   python3 platform/alat_uji/sesi_integrasi.py --kode I6 --durasi 900
   ```
2. Sekitar **menit ke-3**: 5A memutus WiFi papan selama **2 menit**, lalu menyambungkannya lagi. Catat jam putus dan jam sambung.
3. Sekitar **menit ke-9**: 5A mencabut **daya papan** selama ±1 menit, lalu mencoloknya lagi. Catat jamnya. **Screenshot dasbor tab Perangkat** saat statusnya *luring terberitahu* atau *hilang kontak* (T-DSH-01).
4. Setelah rekaman selesai dan tabel ringkasan muncul, **restart broker**: Railway → tab **Deployments** → menu ⋮ pada deployment aktif → **Restart**. Catat jamnya. Console akan terputus; buka lagi setelah ±1–2 menit dan jalankan lagi baris `set -a` di atas.
5. Tunggu 3 menit setelah papan tersambung lagi, lalu analisis seluruh jendela I6 (contoh untuk I6 yang dimulai 20:00 WIB):
   ```bash
   python3 platform/alat_uji/analisis_gangguan.py --kode I6 --dari 2026-12-18T12:59:00Z --sampai 2026-12-18T13:35:00Z
   ```
   Keluaran: ringkasan per gangguan (lama tanpa pesan, papan restart atau tidak, nomor msg_id hilang, pesan yang dikirim ulang dari antrean, LWT), disimpan di `hasil/analisis_I6_*.md`.
6. Minta dari 5A: log serial papan selama I6 (hitungan terbit/PUBACK/gagal per menit) dan perilaku papan saat putus (antre atau buang).

## 2. Skenario OTA (papan sekarang di 1.1.1)

Jalankan berurutan; tunggu satu selesai sebelum memulai yang berikutnya. Setiap perintah menyimpan `hasil/ota_status_<label>.log`. **Screenshot tab OTA** saat kampanye sedang berjalan (T-DSH-03).

| Uji | Perintah | Hasil yang diharapkan |
|---|---|---|
| T-OTA-06 turun versi | `python3 platform/alat_uji/kampanye_ota.py --label T-OTA-06 --versi 1.1.0 --uji turun_versi --tunggu 300` | papan menolak manifes, tetap 1.1.1 |
| T-OTA-02 hash salah | `python3 platform/alat_uji/kampanye_ota.py --label T-OTA-02 --versi 1.2.0-failtest --uji hash_salah --tunggu 600` | FAILED saat VERIFYING (hash tidak cocok), tetap 1.1.1 |
| T-OTA-03 unduhan putus | `python3 platform/alat_uji/kampanye_ota.py --label T-OTA-03 --versi 1.2.0-failtest --putus-setelah 200 --timeout-unduh 60 --tunggu 600` | FAILED `unduh_tidak_lengkap` setelah ±60 s, tetap 1.1.1 |
| T-OTA-04 uji mandiri gagal | `python3 platform/alat_uji/kampanye_ota.py --label T-OTA-04 --versi 1.2.0-failtest --tunggu 900` | ROLLED_BACK `self_test_gagal`, kembali ke 1.1.1 |
| T-OTA-05 gagal boot | `python3 platform/alat_uji/kampanye_ota.py --label T-OTA-05 --versi <versi failboot 5A> --tunggu 900` | bootloader kembali ke slot lama, ROLLED_BACK |
| T-OTA-07 potongan ganda (sekaligus T-OTA-01 ulang) | `python3 platform/alat_uji/kampanye_ota.py --label T-OTA-07 --versi <versi baru 5A> --uji potongan_ganda --tunggu 900` | CONFIRMED; potongan ganda di-ack tanpa merusak berkas |

T-OTA-07 dijalankan **terakhir**, karena mengubah versi papan.

## 3. Penutup

1. Tunggu sampai jam bulat berikutnya lewat, lalu jalankan laporan resmi atas periode yang mencakup I2 sampai sesi malam ini (contoh: sesi selesai 21:40 WIB, jadi akhirnya 22:00 WIB = 15:00 UTC):
   ```bash
   cd /app/laporan_otomatis && bash laporan_resmi.sh 2026-12-17T15:00:00Z 2026-12-18T15:00:00Z
   ```
2. Kemas bukti dan unduh `.tgz`-nya (link dicetak di akhir; tambahkan ADMIN_TOKEN setelah `token=`):
   ```bash
   cd /app && bash deploy/kumpulkan_bukti.sh
   ```
3. Kirim `.tgz` itu bersama screenshot dasbor dan log serial 5A untuk dimasukkan ke laporan dan arsip.
