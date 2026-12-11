#!/usr/bin/env bash
# pasang_acl.sh — pasang ACL broker pada konfigurasi Mosquitto yang SUDAH ADA
# (/etc/mosquitto/conf.d/enose.conf, per_listener_settings true).
# Aman: konfigurasi lama dicadangkan, dan bila broker gagal menyala setelah
# perubahan, cadangan dipulihkan otomatis.
# Pemakaian (dari folder repo): sudo bash deploy/mosquitto/pasang_acl.sh
set -euo pipefail
KONF=/etc/mosquitto/conf.d/enose.conf
ACL=/etc/mosquitto/iot5_acl
SINI="$(cd "$(dirname "$0")" && pwd)"
CADANGAN="$KONF.sebelum-acl-$(date +%Y%m%d%H%M%S)"

cp "$KONF" "$CADANGAN"
install -m 640 -o root -g mosquitto "$SINI/iot5_acl" "$ACL" 2>/dev/null || install -m 644 "$SINI/iot5_acl" "$ACL"
# Tambahkan acl_file tepat setelah setiap password_file (per listener), sekali saja.
if ! grep -q "^acl_file $ACL" "$KONF"; then
  sed -i "/^password_file /a acl_file $ACL" "$KONF"
fi
echo "== konfigurasi baru:"; cat "$KONF"

systemctl restart mosquitto; sleep 2
if systemctl is-active --quiet mosquitto; then
  echo "== broker aktif dengan ACL. Cadangan konfigurasi lama: $CADANGAN"
else
  echo "!! broker GAGAL menyala; memulihkan konfigurasi lama"
  journalctl -u mosquitto -n 15 --no-pager || true
  cp "$CADANGAN" "$KONF"; systemctl restart mosquitto
  systemctl is-active mosquitto
  exit 1
fi
