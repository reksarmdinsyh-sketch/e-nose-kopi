#!/usr/bin/env bash
# pasang_wsl.sh — pasang platform IoT5 5C di laptop (WSL Ubuntu) sebagai pengganti VM Azure.
#
#   git clone -b penyesuaian-panduan-iot5 https://github.com/reksarmdinsyh-sketch/e-nose-kopi ~/iot5
#   cd ~/iot5 && bash deploy/wsl/pasang_wsl.sh
#
# Memasang: Mosquitto (akun per identitas + ACL, hanya 127.0.0.1), MySQL (skema
# platform), Rust + build platform, Python venv untuk alat uji/laporan, bore
# (terowongan TCP broker ke internet) dan cloudflared (terowongan HTTPS dasbor).
# Dasbor sudah dibangun di repo (platform/dasbor/dist), jadi Node tidak perlu.
#
# Aman dijalankan ulang: rahasia hanya dibuat sekali. Bila /etc/iot5/platform.env
# sudah ada, sandi lama dipakai lagi (papan 5A tidak perlu mengganti sandinya).
# Tidak ada sandi yang dicetak ke layar.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$REPO"
ENV=/etc/iot5/platform.env
UJI=~/.iot5_uji.env
mkdir -p ~/.local/bin ~/iot5_log
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

echo "== 1/7 paket Ubuntu"
sudo apt-get update -qq
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq \
  mosquitto mosquitto-clients mysql-server python3-venv python3-pip \
  build-essential pkg-config curl git openssl ca-certificates >/dev/null
echo "   ok"

echo "== 2/7 rahasia"
if sudo test -f "$ENV"; then
  echo "   $ENV sudah ada — rahasia lama dipakai lagi"
  set -a; . <(sudo cat "$ENV"); set +a
  DBPASS="$(printf '%s' "$DATABASE_URL" | sed -E 's#mysql://[^:]+:([^@]+)@.*#\1#')"
  . "$UJI"
else
  DBPASS=$(openssl rand -hex 16)
  MQTT_PASS_INGEST=$(openssl rand -hex 16); MQTT_PASS_OTA=$(openssl rand -hex 16)
  MQTT_PASS=$(openssl rand -hex 16); PENCATAT_PASS=$(openssl rand -hex 16)
  ADMIN_TOKEN=$(openssl rand -hex 24)
  sudo mkdir -p /etc/iot5
  sudo tee "$ENV" >/dev/null <<EOF
# Dibangkitkan deploy/wsl/pasang_wsl.sh — JANGAN di-commit.
DATABASE_URL=mysql://iot5:${DBPASS}@127.0.0.1:3306/iot5_platform
MQTT_HOST=127.0.0.1
MQTT_PORT=1883
MQTT_CA_FILE=
MQTT_USER_INGEST=iot5-platform-ingest
MQTT_PASS_INGEST=${MQTT_PASS_INGEST}
MQTT_USER_OTA=iot5-platform-ota
MQTT_PASS_OTA=${MQTT_PASS_OTA}
MQTT_CLIENT_PREFIX=iot5-platform
API_ADDR=127.0.0.1:8081
ADMIN_TOKEN=${ADMIN_TOKEN}
DASBOR_DIR=dasbor/dist
SKEMA_PATH=skema/muatan_v1.0.json
BATAS_MUATAN_BYTE=4096
WAJIB_TERDAFTAR=1
ALARM_AKTIF_MENIT=10
FW_DIR=data_firmware
OTA_CHUNK_SIZE_BYTE=2048
OTA_LAJU_CHUNK_PER_S=6
OTA_TIMEOUT_UNDUH_S=300
OTA_TIMEOUT_SELF_TEST_S=90
OTA_MAKS_PUTARAN=3
OTA_JEDA_PUTARAN_S=5
RUST_LOG=info
EOF
  sudo chown root:"$(id -gn)" "$ENV"; sudo chmod 640 "$ENV"
  ( umask 077; cat > "$UJI" <<EOF
MQTT_HOST=127.0.0.1
MQTT_PORT=1883
MQTT_USER=iot5-uji
MQTT_PASS=${MQTT_PASS}
PENCATAT_PASS=${PENCATAT_PASS}
EOF
  )
  ( umask 077; openssl rand -hex 12 > ~/.iot5_g07-b01.pass )
  echo "   dibuat: $ENV (640), $UJI (600), ~/.iot5_g07-b01.pass (600)"
fi

echo "== 3/7 MySQL"
sudo service mysql start >/dev/null 2>&1 || true
for i in $(seq 1 20); do sudo mysqladmin ping >/dev/null 2>&1 && break; sleep 1; done
sudo mysql <<EOF
CREATE DATABASE IF NOT EXISTS iot5_platform CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
CREATE USER IF NOT EXISTS 'iot5'@'localhost' IDENTIFIED BY '${DBPASS}';
CREATE USER IF NOT EXISTS 'iot5'@'127.0.0.1' IDENTIFIED BY '${DBPASS}';
ALTER USER 'iot5'@'localhost' IDENTIFIED BY '${DBPASS}';
ALTER USER 'iot5'@'127.0.0.1' IDENTIFIED BY '${DBPASS}';
GRANT ALL ON iot5_platform.* TO 'iot5'@'localhost';
GRANT ALL ON iot5_platform.* TO 'iot5'@'127.0.0.1';
FLUSH PRIVILEGES;
EOF
sudo mysql iot5_platform < platform/basisdata/skema.sql
sudo mysql iot5_platform < platform/basisdata/contoh_perangkat.sql
echo "   basis data iot5_platform siap ($(sudo mysql -N iot5_platform -e 'SELECT COUNT(*) FROM perangkat') perangkat terdaftar)"

echo "== 4/7 Mosquitto (akun + ACL, hanya 127.0.0.1; dibuka ke internet lewat bore)"
sudo tee /etc/mosquitto/conf.d/iot5.conf >/dev/null <<'EOF'
# Platform IoT5 di WSL. Broker hanya mendengar 127.0.0.1; papan 5A masuk lewat
# terowongan bore (deploy/wsl/nyalakan.sh). Tanpa TLS sesuai kontrak v1.0.
per_listener_settings false
allow_anonymous false
password_file /etc/mosquitto/iot5_passwd
acl_file /etc/mosquitto/iot5_acl
listener 1883 127.0.0.1
message_size_limit 262144
max_inflight_messages 50
EOF
# ACL repo tanpa bagian sistem lama E-Nose Kopi
awk '/^# ---------- sistem lama/{skip=1; next} /^# ----------/{skip=0} !skip' deploy/mosquitto/iot5_acl \
  | sudo tee /etc/mosquitto/iot5_acl >/dev/null
sudo rm -f /etc/mosquitto/iot5_passwd; sudo touch /etc/mosquitto/iot5_passwd
G07="$(cat ~/.iot5_g07-b01.pass)"
for pasangan in "iot5-platform-ingest:$MQTT_PASS_INGEST" "iot5-platform-ota:$MQTT_PASS_OTA" \
                "iot5-uji:$MQTT_PASS" "iot5-pencatat:$PENCATAT_PASS" "g07-b01:$G07"; do
  sudo mosquitto_passwd -b /etc/mosquitto/iot5_passwd "${pasangan%%:*}" "${pasangan#*:}"
done
unset G07
sudo chown mosquitto:mosquitto /etc/mosquitto/iot5_passwd /etc/mosquitto/iot5_acl
sudo chmod 600 /etc/mosquitto/iot5_passwd /etc/mosquitto/iot5_acl
sudo service mosquitto restart >/dev/null 2>&1 || sudo service mosquitto start
sleep 1
if timeout 4 mosquitto_sub -h 127.0.0.1 -u iot5-pencatat -P "$PENCATAT_PASS" -t 'iot5/#' -W 2 -C 1 >/dev/null 2>&1; [ $? -eq 27 ]; then
  echo "   broker siap (login pencatat OK)"
else
  echo "   !! broker belum menerima login — periksa: sudo tail /var/log/mosquitto/mosquitto.log"
fi

echo "== 5/7 Rust + build platform (5–10 menit pertama kali)"
command -v cargo >/dev/null || curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal >/dev/null
. "$HOME/.cargo/env"
( cd platform && cargo build --release 2>&1 | tail -1 )
mkdir -p platform/data_firmware

echo "== 6/7 Python venv (alat uji + rantai laporan)"
[ -d .venv ] || python3 -m venv .venv
.venv/bin/pip install -q --upgrade pip >/dev/null
.venv/bin/pip install -q -r laporan_otomatis/requirements.txt
echo "   ok"

echo "== 7/7 terowongan: bore (broker) + cloudflared (dasbor)"
command -v bore >/dev/null || cargo install -q bore-cli
if ! command -v cloudflared >/dev/null; then
  curl -fsSL -o ~/.local/bin/cloudflared https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64
  chmod +x ~/.local/bin/cloudflared
fi
[ -f ~/.iot5_bore_port ] || echo $(( 20000 + RANDOM % 40000 )) > ~/.iot5_bore_port
echo "   bore $(bore --version 2>/dev/null | head -1), cloudflared $(cloudflared --version 2>/dev/null | head -1 | cut -d' ' -f3)"

echo
echo "Selesai memasang. Sidik jari sandi g07-b01 (aman dibagikan): $(printf '%s' "$(cat ~/.iot5_g07-b01.pass)" | sha256sum | cut -c1-8)"
echo "Nyalakan semua layanan + terowongan:  bash deploy/wsl/nyalakan.sh"
