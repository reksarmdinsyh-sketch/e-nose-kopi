#!/usr/bin/env bash
# uji_acl.sh — bukti ACL bekerja (bagian dari T-SEC / Bagian 17.2).
# Memakai akun uji (MQTT_PASS untuk iot5-uji, PENCATAT_PASS untuk iot5-pencatat)
# dari /app/alat.env (kontainer Railway) atau ~/.iot5_uji.env (VM).
# Keluaran: <repo>/hasil/uji_acl.log
set -uo pipefail
if [ -f /app/alat.env ]; then . /app/alat.env; else . ~/.iot5_uji.env; fi
command -v mosquitto_pub >/dev/null || sudo apt-get install -y -q mosquitto-clients >/dev/null
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
H="${MQTT_HOST:-127.0.0.1}"; LOG="$REPO/hasil/uji_acl.log"; mkdir -p "$REPO/hasil"
lulus=0; total=0
cek() { # $1 keterangan  $2 topik  $3 harapan (sampai|ditolak)
  local tanda="acl-$(date +%s%N)"; total=$((total+1))
  timeout 6 mosquitto_sub -h $H -u iot5-pencatat -P "$PENCATAT_PASS" -t "$2" -C 1 -W 5 > /tmp/acl_terima.txt 2>/dev/null &
  sleep 1
  mosquitto_pub -h $H -u iot5-uji -P "$MQTT_PASS" -t "$2" -q 1 -m "{\"uji_acl\":\"$tanda\"}" 2>/dev/null
  wait
  if grep -q "$tanda" /tmp/acl_terima.txt; then dapat=sampai; else dapat=ditolak; fi
  if [ "$dapat" = "$3" ]; then hasil=LULUS; lulus=$((lulus+1)); else hasil=GAGAL; fi
  printf '%-6s %-55s %-45s harapan=%-8s dapat=%s\n' "$hasil" "$1" "$2" "$3" "$dapat" | tee -a "$LOG"
}
echo "# uji ACL broker — $(date -u +%FT%TZ) — penerbit: iot5-uji, pengamat: iot5-pencatat" | tee "$LOG"
cek "akun uji menerbitkan telemetri di kel-07"          iot5/kel-07/t07-b01/telemetry/raw  sampai
cek "akun uji mencoba menerbitkan manifes OTA"          iot5/kel-07/t07-b01/ota/offer      ditolak
cek "akun uji mencoba menerbitkan potongan OTA"         iot5/kel-07/t07-b01/ota/chunk      ditolak
cek "akun uji mencoba menerbitkan di tenant lain"       iot5/kel-99/x01-b01/telemetry/raw  ditolak
echo "# ringkasan: $lulus/$total LULUS" | tee -a "$LOG"
