# Platform di Railway — pengganti VM Azure (17 Desember 2026)

Satu proyek Railway berisi dua layanan:

| Layanan | Isi | Akses publik |
|---|---|---|
| **app** (dari repo ini, `railway.toml` → `deploy/railway/Dockerfile`) | Mosquitto (akun + ACL per perangkat) + platform (ingestion, server OTA, REST, dasbor) | Domain HTTPS → dasbor/API (port 8081); **TCP Proxy** → broker MQTT (port 1883) |
| **MySQL** (database bawaan Railway) | basis data platform; skema dimuat otomatis oleh `app` saat menyala | (opsional) TCP proxy untuk alat uji dari laptop |

## 1. Buat rahasia (di Ubuntu/WSL laptop)

```bash
for k in ADMIN_TOKEN MQTT_PASS_INGEST MQTT_PASS_OTA MQTT_PASS_UJI PENCATAT_PASS G07_PASS; do
  echo "$k=$(openssl rand -hex 16)"; done > ~/.iot5_railway_rahasia.env
chmod 600 ~/.iot5_railway_rahasia.env
cat ~/.iot5_railway_rahasia.env      # salin untuk langkah 3 — JANGAN di-screenshot
```

## 2. Buat proyek

1. **railway.com** → *Login* dengan GitHub → **New Project** → **Deploy from GitHub repo** →
   izinkan akses → pilih `reksarmdinsyh-sketch/e-nose-kopi`.
2. Klik layanan yang muncul → **Settings → Source → Branch**: `penyesuaian-panduan-iot5`.
   Railway membaca `railway.toml` dan membangun `deploy/railway/Dockerfile` (build pertama ±5–8 menit).
3. Di kanvas proyek: **+ Create → Database → MySQL**.

## 3. Variabel layanan app

Layanan app → **Variables → Raw Editor**, tempel:

```
DATABASE_URL=${{MySQL.MYSQL_URL}}
```
lalu tempel juga enam baris dari `~/.iot5_railway_rahasia.env` → **Update Variables**.
Nilai kontrak (chunk 2048 B, 6 potongan/s, unduh 300 s, self-test 90 s, JSON ≤ 4096 B) sudah
menjadi bawaan di `deploy/railway/mulai.sh`.

## 4. Jaringan

Layanan app → **Settings → Networking**:
- **Generate Domain** → port **8081** → dasbor: `https://<nama>.up.railway.app`
- **TCP Proxy** → port **1883** → broker: `<host>.proxy.rlwy.net:<port>` → ini alamat untuk papan 5A.

(Opsional, agar biner firmware tidak hilang saat deploy ulang: klik kanan layanan → **Attach Volume**, mount path `/data`.)

## 5. Periksa

- **Deployments → View logs**: harus ada `skema siap di basis data 'railway' (5 perangkat terdaftar)` dan
  `platform: API 0.0.0.0:8081 …`, tanpa `variabel … belum diatur`.
- Browser: `https://<nama>.up.railway.app/api/health` → `"ok":true`; halaman utama = dasbor.

## 6. Untuk 5A

- Broker: `mqtt://<host>.proxy.rlwy.net:<port>` (tanpa TLS, seperti kontrak v1.0), username `g07-b01`.
- Sandi: nilai `G07_PASS` → **DM pribadi**; sidik jari yang aman dibagikan:
  `grep ^G07_PASS ~/.iot5_railway_rahasia.env | cut -d= -f2 | tr -d '\n' | sha256sum | cut -c1-8`

## 7. Alat uji — langsung dari tab Console Railway

Kontainer berisi semua alat uji dan rantai laporan (Python, gnuplot, LaTeX), dengan
tata letak sama seperti repo (`/app`). Layanan app → tab **Console**, lalu:

```bash
cd /app && set -a; . /app/alat.env; set +a
python3 platform/alat_uji/cek_perangkat.py --jam 1
python3 platform/alat_uji/sesi_integrasi.py --kode I2 --durasi 1860
python3 platform/alat_uji/kampanye_ota.py --label T-OTA-02 --versi 1.2.0-failtest --kanal uji --uji hash_salah
cd laporan_otomatis && ./laporan_resmi.sh <awal> <akhir>; cd /app
./deploy/kumpulkan_bukti.sh      # .tgz bukti → diunduh lewat browser
```

Unduh hasil: `https://e-nose-kopi-production.up.railway.app/api/unduh/<nama-berkas>?token=<ADMIN_TOKEN>`
(nama berkas dicetak `kumpulkan_bukti.sh`; token dari `iot5_railway_rahasia.txt` di laptop).

**Pasang volume dulu** (klik kanan layanan app → *Attach Volume*, mount path `/data`):
tanpa volume, `hasil/`, biner firmware, dan unduhan hilang setiap kali kontainer di-deploy ulang.

Biner firmware 5A diunggah lewat API dari laptop (PowerShell), lalu kampanye dibuat di Console
dengan `--versi` saja (tanpa `--berkas`):

```powershell
$t=((Get-Content $HOME\iot5_railway_rahasia.txt | Select-String '^ADMIN_TOKEN=').Line -split '=',2)[1]
curl.exe -s -H "Authorization: Bearer $t" -F "fw_version=1.2.0-failtest" -F "kanal=uji" -F "catatan=dari 5A" -F "berkas=@simpul-p1-1.2.0-failtest.bin" https://e-nose-kopi-production.up.railway.app/api/firmware
```

## Keterbatasan

- Trial Railway: kredit $5 sekali untuk 30 hari, tanpa kartu; setelah habis layanan berhenti.
- Broker publik tanpa TLS (sama dengan kontrak v1.0); akun per perangkat + ACL tetap berlaku.
- Data basis data VM Azure (8–15 Des) tertahan di disk VM; bukti I1/I3/I4 = berita acara + transkrip.
