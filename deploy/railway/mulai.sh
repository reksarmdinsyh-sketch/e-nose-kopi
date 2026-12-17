#!/usr/bin/env bash
# Titik masuk kontainer Railway: siapkan Mosquitto + skema DB, lalu jalankan
# Mosquitto dan platform. Bila salah satu berhenti, kontainer keluar dan
# Railway memulainya ulang. Tidak ada sandi yang dicetak ke log.
set -euo pipefail
perlu() { for v in "$@"; do [ -n "${!v:-}" ] || { echo "variabel $v belum diatur di Railway"; exit 1; }; done; }
export DATABASE_URL="${DATABASE_URL:-${MYSQL_URL:-}}"
perlu DATABASE_URL ADMIN_TOKEN MQTT_PASS_INGEST MQTT_PASS_OTA MQTT_PASS_UJI PENCATAT_PASS G07_PASS

# --- Mosquitto: hanya akun ber-sandi, ACL per perangkat (deploy/mosquitto/iot5_acl tanpa sistem lama)
D=/etc/mosquitto/iot5; mkdir -p "$D"
awk '/^# ---------- sistem lama/{skip=1; next} /^# ----------/{skip=0} !skip' /app/iot5_acl > "$D/acl"
: > "$D/passwd"
mosquitto_passwd -b "$D/passwd" iot5-platform-ingest "$MQTT_PASS_INGEST"
mosquitto_passwd -b "$D/passwd" iot5-platform-ota "$MQTT_PASS_OTA"
mosquitto_passwd -b "$D/passwd" iot5-uji "$MQTT_PASS_UJI"
mosquitto_passwd -b "$D/passwd" iot5-pencatat "$PENCATAT_PASS"
mosquitto_passwd -b "$D/passwd" g07-b01 "$G07_PASS"
cat > "$D/iot5.conf" <<CONF
per_listener_settings false
allow_anonymous false
password_file $D/passwd
acl_file $D/acl
listener 1883
message_size_limit 262144
max_inflight_messages 50
log_dest stdout
log_type error
log_type warning
log_type notice
log_type information
CONF
chown -R mosquitto:mosquitto "$D"; chmod 600 "$D/passwd" "$D/acl"

# --- Skema basis data (idempoten)
python3 /app/terapkan_skema.py

# --- Lingkungan platform: nilai kontrak v1.0 sebagai bawaan
export MQTT_HOST=127.0.0.1 MQTT_PORT=1883 MQTT_CA_FILE=
export MQTT_USER_INGEST=iot5-platform-ingest MQTT_USER_OTA=iot5-platform-ota MQTT_CLIENT_PREFIX=iot5-platform
# Port HTTP tetap 8080 (domain Railway diarahkan ke 8080). Variabel PORT dari Railway
# TIDAK dipakai: Railway dapat mengisinya dengan 1883 (port TCP proxy broker) sehingga bentrok.
export API_ADDR="0.0.0.0:${API_PORT:-8080}"
export DASBOR_DIR=dasbor/dist SKEMA_PATH=skema/muatan_v1.0.json
export BATAS_MUATAN_BYTE=${BATAS_MUATAN_BYTE:-4096} WAJIB_TERDAFTAR=${WAJIB_TERDAFTAR:-1} ALARM_AKTIF_MENIT=${ALARM_AKTIF_MENIT:-10}
# Penyimpanan: volume /data (bila dipasang) agar firmware, bukti, dan unduhan bertahan antar-deploy.
if [ -d /data ]; then
  export FW_DIR=/data/firmware UNDUH_DIR=/data/unduh
  mkdir -p /data/hasil; rm -rf /app/hasil; ln -sfn /data/hasil /app/hasil
else
  export FW_DIR=data_firmware UNDUH_DIR=/app/unduh; mkdir -p /app/hasil
fi
mkdir -p "$FW_DIR" "$UNDUH_DIR"

# Lingkungan alat uji untuk tab Console:  set -a; . /app/alat.env; set +a
( umask 077; cat > /app/alat.env <<ENV
DATABASE_URL=$DATABASE_URL
MQTT_HOST=127.0.0.1
MQTT_PORT=1883
MQTT_USER=iot5-uji
MQTT_PASS=$MQTT_PASS_UJI
PENCATAT_PASS=$PENCATAT_PASS
ADMIN_TOKEN=$ADMIN_TOKEN
API_URL=http://127.0.0.1:${API_PORT:-8080}
UNDUH_DIR=$UNDUH_DIR
ENV
)
export OTA_CHUNK_SIZE_BYTE=${OTA_CHUNK_SIZE_BYTE:-2048} OTA_LAJU_CHUNK_PER_S=${OTA_LAJU_CHUNK_PER_S:-6}
export OTA_TIMEOUT_UNDUH_S=${OTA_TIMEOUT_UNDUH_S:-300} OTA_TIMEOUT_SELF_TEST_S=${OTA_TIMEOUT_SELF_TEST_S:-90}
export OTA_MAKS_PUTARAN=${OTA_MAKS_PUTARAN:-3} OTA_JEDA_PUTARAN_S=${OTA_JEDA_PUTARAN_S:-5}
export RUST_LOG=${RUST_LOG:-info}
echo "platform: API $API_ADDR, FW_DIR $FW_DIR, OTA chunk $OTA_CHUNK_SIZE_BYTE B @ $OTA_LAJU_CHUNK_PER_S/s, self-test $OTA_TIMEOUT_SELF_TEST_S s"

mosquitto -c "$D/iot5.conf" &
sleep 1
./target/release/iot5-platform &
wait -n
echo "salah satu proses berhenti — kontainer keluar agar Railway memulai ulang"
exit 1
