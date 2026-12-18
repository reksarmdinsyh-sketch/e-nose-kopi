#!/usr/bin/env bash
# kumpulkan_bukti.sh — kumpulkan bukti di VM ke hasil/ sesuai Listing 15.2 panduan,
# lalu kemas menjadi satu .tgz untuk diunduh ke laptop dan di-commit.
#
#   cd ~/iot5 && . .venv/bin/activate && set -a; . /etc/iot5/platform.env; set +a
#   ./deploy/kumpulkan_bukti.sh
#   # di laptop: scp azureuser@85.211.192.117:~/bukti_5C07_*.tgz .
#
# Berkas yang dibangkitkan dari basis data/API (tanpa kredensial):
#   hasil/penghitung_penerimaan.csv   penghitung per jam per perangkat (Bab 11.5)
#   hasil/surat_mati_contoh.csv       muatan ditolak + alasan (T-ING-01..05)
#   hasil/registri_firmware.csv       registri + riwayat kampanye (T-OTS-03)
#   hasil/kampanye_ota.csv            ringkasan setiap kampanye per perangkat
#   hasil/bukti_dedup.log             salinan bukti T-MQTT-04 (server 8 Des)
# Berkas yang sudah ada di hasil/ (ota_status_*.log, sesi_I*/, laporan_resmi/, uji_*.log) ikut dikemas.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${DATABASE_URL:?muat dulu /etc/iot5/platform.env}"
: "${ADMIN_TOKEN:?muat dulu /etc/iot5/platform.env}"
API="${API_URL:-http://127.0.0.1:8081}"
PY=python3; [ -x .venv/bin/python3 ] && PY=.venv/bin/python3
mkdir -p hasil

echo "== dari API"
curl -fsS -H "Authorization: Bearer $ADMIN_TOKEN" "$API/api/ota/registri.csv" > hasil/registri_firmware.csv
curl -fsS -H "Authorization: Bearer $ADMIN_TOKEN" "$API/api/surat-mati.csv?dari=2026-12-01T00:00:00Z" > hasil/surat_mati_contoh.csv
[ -f hasil/bukti_dedup.log ] || cp hasil/server_20261208/bukti_dedup.log hasil/bukti_dedup.log 2>/dev/null || true

echo "== dari basis data"
"$PY" - <<'EOF'
import csv, os, urllib.parse, pymysql
u = urllib.parse.urlparse(os.environ["DATABASE_URL"])
db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                     password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"))
k = db.cursor()
k.execute("SET time_zone = '+00:00'")
def tulis(nama, sql):
    k.execute(sql)
    with open(f"hasil/{nama}", "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow([d[0] for d in k.description])
        w.writerows(k.fetchall())
    print(f"   hasil/{nama}: {k.rowcount} baris")
tulis("penghitung_penerimaan.csv",
      "SELECT DATE_FORMAT(jam,'%Y-%m-%dT%H:00:00Z') AS jam_utc, device_id, masuk, diterima, ditolak, duplikat "
      "FROM penghitung_penerimaan ORDER BY jam, device_id")
tulis("kampanye_ota.csv",
      "SELECT k.campaign_id, k.dibuat_pada, f.fw_version, f.kanal, k.skenario_uji, k.timeout_unduh_s, k.timeout_self_test_s, "
      "p.device_id, p.fw_sebelum, p.fw_sesudah, p.state, p.hasil, p.alasan, p.chunk_diterima, p.chunk_total, "
      "p.chunk_terkirim, p.putaran_kirim, p.selesai_pada "
      "FROM ota_kampanye k JOIN firmware f ON f.id = k.firmware_id JOIN ota_kampanye_perangkat p ON p.campaign_id = k.campaign_id "
      "ORDER BY k.dibuat_pada, p.device_id")
EOF

[ -f hasil/uji_acl.log ] && echo "   hasil/uji_acl.log ada" || echo "   (uji_acl.log belum ada: jalankan deploy/mosquitto/uji_acl.sh)"

echo "== kemas"
ARSIP="${UNDUH_DIR:-$HOME}/bukti_5C07_$(date -u +%Y%m%dT%H%MZ).tgz"
tar czhf "$ARSIP" --exclude='hasil/contoh_sandbox' --exclude='hasil/batal' hasil/ kontrak/berita_acara_integrasi_*.md \
    $(ls -d dok/laporan.pdf dok/nilai.tex dok/gbr dok/dat dok/gnuplot dok/tangkapan_dasbor 2>/dev/null)
echo "   $ARSIP ($(du -h "$ARSIP" | cut -f1))"
echo "   pindai rahasia:"
if tar xzf "$ARSIP" -O 2>/dev/null | grep -aEq "(PASS|PASSWORD|SANDI|TOKEN)[A-Z_]*=[^\$<[:space:]]{6,}|mysql://[^:/]+:[^@\$<]{4,}@"; then
  echo "   !! pola rahasia ditemukan — JANGAN dikirim, periksa dulu"; exit 1
else
  echo "   bersih"
fi
if [ -n "${RAILWAY_PUBLIC_DOMAIN:-}" ]; then
  echo "== unduh di browser: https://$RAILWAY_PUBLIC_DOMAIN/api/unduh/$(basename "$ARSIP")?token=<ADMIN_TOKEN>"
else
  echo "== unduh dari laptop: scp <server>:$ARSIP ."
fi
