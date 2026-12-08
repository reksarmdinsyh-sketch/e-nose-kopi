# Panduan Deploy Platform IoT5 (VM Ubuntu, mis. VM Azure lama `enose-vm`)

Semua perintah dijalankan di VM. Kata sandi diketik saat diminta; tidak ada
kata sandi di berkas repo.

## 0. Tutup risiko lama dulu

1. Ganti kata sandi MySQL user lama dan semua akun MQTT lama
   (`sudo mosquitto_passwd /etc/mosquitto/passwd <user>`), cabut token ThingsBoard lama.
2. Hentikan layanan lama: `sudo systemctl disable --now enose-backend enose-ota-sim`.
3. Di NSG Azure: tutup 1883 dan 18083 dari internet; buka 8883 (MQTT TLS) dan
   80/443 untuk dasbor. Port 8080 cukup diakses lewat reverse proxy.

## 1. Basis data

```bash
sudo mysql -e "CREATE DATABASE iot5_platform CHARACTER SET utf8mb4;
  CREATE USER 'iot5'@'localhost' IDENTIFIED BY '<KETIK-SANDI-BARU>';
  GRANT ALL ON iot5_platform.* TO 'iot5'@'localhost';"
sudo mysql iot5_platform < platform/basisdata/skema.sql
# daftarkan perangkat dengan tenant/device_id dari dosen (edit dulu berkasnya)
sudo mysql iot5_platform < platform/basisdata/contoh_perangkat.sql
```

Jangan ketik kata sandi di baris perintah yang tersimpan di riwayat; pakai
`mysql` interaktif atau `HISTCONTROL=ignorespace`.

## 2. Broker Mosquitto (ACL + TLS)

```bash
sudo cp deploy/mosquitto/iot5.conf /etc/mosquitto/conf.d/
sudo cp deploy/mosquitto/iot5_acl /etc/mosquitto/iot5_acl
# sertifikat: CA sendiri (contoh) — kunci privat TIDAK pernah masuk repo
sudo mkdir -p /etc/mosquitto/certs && cd /etc/mosquitto/certs
sudo openssl req -x509 -newkey rsa:2048 -nodes -days 365 -keyout ca.key -out ca.crt -subj "/CN=iot5-ca"
sudo openssl req -newkey rsa:2048 -nodes -keyout server.key -out server.csr -subj "/CN=<domain-atau-IP>"
sudo openssl x509 -req -in server.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out server.crt -days 365
sudo chown mosquitto: server.key && sudo chmod 600 server.key ca.key
# akun: platform, pencatat, dan satu per perangkat (username = device_id)
sudo deploy/mosquitto/buat_pengguna_mqtt.sh iot5-platform-ingest iot5-platform-ota iot5-pencatat g01-b01
sudo systemctl restart mosquitto
```

`ca.crt` (bukan `ca.key`) dibagikan ke 5A untuk firmware.

## 3. Platform

```bash
sudo useradd -r -s /usr/sbin/nologin iot5
sudo mkdir -p /opt/iot5 /etc/iot5 && sudo chown iot5: /opt/iot5
# salin repo ke /opt/iot5, lalu:
cd /opt/iot5/platform && cargo build --release
cd dasbor && npm ci && npm run build && cd ..
sudo cp .env.contoh /etc/iot5/platform.env && sudo chmod 600 /etc/iot5/platform.env
sudo nano /etc/iot5/platform.env      # isi DATABASE_URL, MQTT_PASS_*, ADMIN_TOKEN
mkdir -p data_firmware
sudo cp ../deploy/systemd/iot5-platform.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now iot5-platform
curl -s 127.0.0.1:8080/api/health
```

Dasbor dibuka lewat reverse proxy (nginx/caddy) ke `127.0.0.1:8080`, sebaiknya
dengan HTTPS.

## 4. Pemeriksaan setelah deploy

```bash
cd /opt/iot5/platform/alat_uji
python3 pelanggan_pencatat.py --user iot5-pencatat --password '...' --durasi 30
python3 uji_penolakan.py --api http://127.0.0.1:8080 --device <device tiruan terdaftar>
```
