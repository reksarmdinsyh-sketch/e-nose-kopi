# Platform di laptop (WSL) — pengganti VM Azure sejak 17 Desember 2026

Langganan *Azure for Students* yang memuat VM `enose-vm` dinonaktifkan pada
17 Des 2026 (kredit habis), sehingga VM tidak dapat dinyalakan. Platform
dipindah ke laptop anggota 5C (Windows + WSL Ubuntu). Isinya sama dengan VM:
Mosquitto (akun per identitas + ACL), MySQL, platform Rust, dan dasbor.

```
papan 5A ──MQTT──▶ bore.pub:<PORT> ══terowongan══▶ laptop WSL: Mosquitto 127.0.0.1:1883 ─▶ platform
penonton ──HTTPS─▶ <acak>.trycloudflare.com ═════▶ laptop WSL: dasbor 127.0.0.1:8081
```

## Pasang (sekali, ±15 menit)

Di terminal **Ubuntu (WSL)**, bukan PowerShell:

```bash
git clone -b penyesuaian-panduan-iot5 https://github.com/reksarmdinsyh-sketch/e-nose-kopi ~/iot5
cd ~/iot5 && bash deploy/wsl/pasang_wsl.sh
```

Skrip meminta sandi `sudo` WSL. Tidak ada sandi MQTT/basis data yang dicetak;
semuanya disimpan di `/etc/iot5/platform.env` (640), `~/.iot5_uji.env` (600),
dan `~/.iot5_g07-b01.pass` (600). Menjalankan ulang skrip aman: rahasia lama dipakai lagi.

## Nyalakan (setiap kali laptop/WSL baru hidup)

```bash
bash ~/iot5/deploy/wsl/nyalakan.sh
```

Keluarannya (juga di `~/iot5_alamat.txt`):

- **broker (5A)**: `bore.pub:<PORT>` → alamat yang dipasang 5A di papan (`mqtt://bore.pub:<PORT>`).
  Skrip berusaha memakai port yang sama setiap kali agar papan tidak perlu diubah lagi.
- **dasbor (publik)**: `https://….trycloudflare.com`. Alamat ini **berubah setiap kali**
  `nyalakan.sh` dijalankan ulang; bagikan yang terbaru.
- **dasbor (laptop)**: `http://localhost:8081` dari browser Windows.

Selama sesi: **jendela terminal WSL tetap terbuka** dan **laptop tidak tidur**
(Windows: Pengaturan → Sistem → Daya → *Saat dicolokkan, tidur setelah: Tidak pernah*).
WSL menghentikan proses latar bila semua terminalnya ditutup.

Matikan terowongan dan platform: `bash ~/iot5/deploy/wsl/nyalakan.sh mati`.

## Sandi papan untuk 5A

```bash
cat ~/.iot5_g07-b01.pass          # salin → DM pribadi ke Yusuf; jangan di-screenshot
printf '%s' "$(cat ~/.iot5_g07-b01.pass)" | sha256sum | cut -c1-8    # sidik jari, aman dibagikan
```

## Perintah lain sama dengan di VM

```bash
cd ~/iot5 && . .venv/bin/activate && set -a; . ~/.iot5_uji.env; . <(sudo cat /etc/iot5/platform.env); set +a
python3 platform/alat_uji/cek_perangkat.py --jam 1
python3 platform/alat_uji/sesi_integrasi.py --kode I2 --durasi 1860
python3 platform/alat_uji/kampanye_ota.py --label T-OTA-02 --versi 1.2.0-failtest --berkas ~/fw/simpul-p1-1.2.0-failtest.bin --kanal uji --uji hash_salah
```

Perbedaan dengan VM: tidak ada layanan systemd `iot5-platform`, jadi
`deploy/perbarui_platform.sh` tidak dipakai. Untuk memperbarui:
`git pull && (cd platform && cargo build --release) && bash deploy/wsl/nyalakan.sh mati && bash deploy/wsl/nyalakan.sh`.

Biner firmware dari 5A disalin dari Windows ke WSL, mis.
`mkdir -p ~/fw && cp /mnt/c/Users/<nama>/Downloads/simpul-p1-*.bin ~/fw/`.

## Keterbatasan yang dicatat di laporan

- Broker publik lewat `bore.pub` (layanan pihak ketiga gratis), tanpa TLS seperti kontrak v1.0;
  akun per perangkat dan ACL tetap berlaku.
- Platform hanya tersedia selama laptop menyala.
- Data basis data VM (8–15 Des) tertahan di disk VM yang tidak dapat diakses; bukti I1/I3/I4
  berupa berita acara dan transkrip terminal (`hasil/server_20261215/transkrip_I3_I4.txt`).
