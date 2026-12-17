#!/usr/bin/env bash
# nyalakan.sh — hidupkan platform IoT5 di WSL beserta terowongannya.
# Jalankan setiap kali laptop/WSL baru dinyalakan:   bash ~/iot5/deploy/wsl/nyalakan.sh
# Matikan:                                          bash ~/iot5/deploy/wsl/nyalakan.sh mati
#
# Biarkan jendela terminal WSL tetap terbuka dan laptop tidak tidur selama sesi:
# WSL menghentikan proses latar bila semua terminalnya ditutup.
set -uo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
LOG=~/iot5_log; mkdir -p "$LOG"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

if [ "${1:-}" = "mati" ]; then
  pkill -f "bore local 1883" ; pkill -f "cloudflared tunnel" ; pkill -f target/release/iot5-platform
  echo "terowongan dan platform dimatikan (MySQL dan Mosquitto tetap jalan)"; exit 0
fi

sudo service mysql start >/dev/null 2>&1
sudo service mosquitto start >/dev/null 2>&1
for i in $(seq 1 20); do sudo mysqladmin ping >/dev/null 2>&1 && break; sleep 1; done

if ! pgrep -f target/release/iot5-platform >/dev/null; then
  ( cd "$REPO/platform" && set -a && . <(sudo cat /etc/iot5/platform.env) && set +a && \
    nohup ./target/release/iot5-platform >> "$LOG/platform.log" 2>&1 & )
fi
for i in $(seq 1 30); do curl -fs 127.0.0.1:8081/api/health | grep -q '"ok":true' && break; sleep 1; done
SEHAT="$(curl -s 127.0.0.1:8081/api/health || echo '{"ok":false}')"

PORT="$(cat ~/.iot5_bore_port 2>/dev/null || echo 0)"
if ! pgrep -f "bore local 1883" >/dev/null; then
  : > "$LOG/bore.log"
  nohup bore local 1883 --to bore.pub --port "$PORT" >> "$LOG/bore.log" 2>&1 &
  sleep 4
  if ! grep -q "listening at" "$LOG/bore.log"; then   # port diminta sedang dipakai orang lain → port acak
    pkill -f "bore local 1883"; : > "$LOG/bore.log"
    nohup bore local 1883 --to bore.pub >> "$LOG/bore.log" 2>&1 &
    sleep 4
  fi
fi
BROKER="$(grep -o 'bore.pub:[0-9]*' "$LOG/bore.log" | tail -1)"
[ -n "$BROKER" ] && echo "${BROKER#bore.pub:}" > ~/.iot5_bore_port

if ! pgrep -f "cloudflared tunnel" >/dev/null; then
  : > "$LOG/cloudflared.log"
  nohup cloudflared tunnel --no-autoupdate --url http://127.0.0.1:8081 >> "$LOG/cloudflared.log" 2>&1 &
fi
for i in $(seq 1 30); do grep -qo 'https://[a-z0-9-]*\.trycloudflare\.com' "$LOG/cloudflared.log" && break; sleep 1; done
DASBOR="$(grep -o 'https://[a-z0-9-]*\.trycloudflare\.com' "$LOG/cloudflared.log" | tail -1)"

{
  echo "# Alamat platform IoT5 5C — $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "platform       : $SEHAT"
  echo "broker (5A)    : ${BROKER:-GAGAL — lihat $LOG/bore.log}   (MQTT tanpa TLS, akun g07-b01)"
  echo "dasbor (publik): ${DASBOR:-GAGAL — lihat $LOG/cloudflared.log}"
  echo "dasbor (laptop): http://localhost:8081"
} | tee ~/iot5_alamat.txt
