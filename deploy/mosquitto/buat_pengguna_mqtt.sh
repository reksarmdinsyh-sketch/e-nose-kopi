#!/usr/bin/env bash
# Buat/ganti kata sandi MQTT. Kata sandi diketik interaktif (tidak tersimpan
# di riwayat shell) dan hanya disimpan sebagai hash di /etc/mosquitto/iot5_passwd.
# Pemakaian: sudo ./buat_pengguna_mqtt.sh iot5-platform-ingest iot5-platform-ota iot5-pencatat g01-b01
set -euo pipefail
F=/etc/mosquitto/iot5_passwd
[ -f "$F" ] || { touch "$F"; chmod 640 "$F"; chown root:mosquitto "$F" 2>/dev/null || true; }
for u in "$@"; do
  echo "== kata sandi untuk $u"
  mosquitto_passwd "$F" "$u"
done
systemctl reload mosquitto 2>/dev/null || systemctl restart mosquitto
