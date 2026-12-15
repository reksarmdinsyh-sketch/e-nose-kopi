#!/usr/bin/env bash
# perbarui_platform.sh — pasang versi repo terbaru ke layanan iot5-platform di VM.
#
#   cd ~/iot5 && git pull && ./deploy/perbarui_platform.sh
#
# 1. migrasi basis data yang belum diterapkan (platform/basisdata/terapkan_migrasi.py)
# 2. cargo build --release di salinan repo ini
# 3. pasang biner + skema validasi ke tempat yang dipakai layanan (dibaca dari systemd),
#    dengan cadangan .bak
# 4. restart, tunggu /api/health ok; bila gagal dalam 30 s -> kembalikan cadangan
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
LAYANAN=iot5-platform
ENV=/etc/iot5/platform.env

BIN_LAYANAN="$(systemctl show -p ExecStart --value "$LAYANAN" | sed -n 's/.*path=\([^ ;]*\).*/\1/p')"
WD="$(systemctl show -p WorkingDirectory --value "$LAYANAN")"
[ -n "$BIN_LAYANAN" ] && [ -n "$WD" ] || { echo "tidak bisa membaca ExecStart/WorkingDirectory $LAYANAN"; exit 1; }
PORT="$(sudo grep -E '^API_ADDR=' "$ENV" | sed 's/.*://' || true)"; PORT="${PORT:-8081}"
SKEMA_REL="$(sudo grep -E '^SKEMA_PATH=' "$ENV" | cut -d= -f2- || true)"; SKEMA_REL="${SKEMA_REL:-skema/muatan_v1.0.json}"
case "$SKEMA_REL" in /*) SKEMA_LAYANAN="$SKEMA_REL" ;; *) SKEMA_LAYANAN="$WD/$SKEMA_REL" ;; esac
echo "layanan : $LAYANAN  biner=$BIN_LAYANAN  skema=$SKEMA_LAYANAN  port=$PORT"

echo "== 1. migrasi basis data"
PY=python3; [ -x "$REPO/.venv/bin/python3" ] && PY="$REPO/.venv/bin/python3"
( set -a; . <(sudo cat "$ENV"); set +a; "$PY" "$REPO/platform/basisdata/terapkan_migrasi.py" )

echo "== 2. build"
( cd "$REPO/platform" && cargo build --release 2>&1 | tail -1 )
BIN_BARU="$REPO/platform/target/release/iot5-platform"

echo "== 3. pasang"
ganti() {  # ganti <sumber> <tujuan>
  if [ "$(readlink -f "$1")" = "$(readlink -f "$2")" ]; then echo "   $2 = salinan repo ini, tidak perlu disalin"; return; fi
  if sudo cmp -s "$1" "$2"; then echo "   $2 sudah sama"; return; fi
  sudo cp -p "$2" "$2.bak" 2>/dev/null || true
  sudo install -m "$3" "$1" "$2"; echo "   dipasang: $2 (cadangan $2.bak)"
}
ganti "$BIN_BARU" "$BIN_LAYANAN" 755
ganti "$REPO/platform/skema/muatan_v1.0.json" "$SKEMA_LAYANAN" 644

echo "== 4. restart"
sudo systemctl restart "$LAYANAN"
for i in $(seq 1 30); do
  if curl -fs "127.0.0.1:$PORT/api/health" | grep -q '"ok":true'; then
    echo "   sehat setelah ${i} s: $(curl -s 127.0.0.1:$PORT/api/health)"
    sudo journalctl -u "$LAYANAN" --since "-1 min" --no-pager | grep -E "skema validasi dimuat|ingestion tersambung" | tail -2
    exit 0
  fi
  sleep 1
done
echo "!! platform tidak sehat dalam 30 s — kembalikan cadangan"
sudo journalctl -u "$LAYANAN" -n 20 --no-pager
for f in "$BIN_LAYANAN" "$SKEMA_LAYANAN"; do [ -f "$f.bak" ] && sudo cp -p "$f.bak" "$f"; done
sudo systemctl restart "$LAYANAN"; sleep 3; curl -s "127.0.0.1:$PORT/api/health"; echo
exit 1
