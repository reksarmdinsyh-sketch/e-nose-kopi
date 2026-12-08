#!/usr/bin/env bash
# jalankan.sh — SATU perintah untuk seluruh rantai laporan otomatis (Bagian 12).
#
# Pemakaian:
#   DATABASE_URL=mysql://user:sandi@host:3306/iot5_platform ./jalankan.sh <awal> <akhir> [--sertakan-sintetis]
# Contoh:
#   ./jalankan.sh 2027-01-15 2027-01-22
#   ./jalankan.sh 2027-01-15T08:00:00Z 2027-01-15T12:00:00Z
#
# Tahap: kueri+agregasi → statistik (stat.json) → gnuplot → nilai.tex → pdflatex → hash.
# Periode adalah PARAMETER, bukan nilai tertanam. Berkas perantara di dat/ dan
# hasil/ disimpan, tidak dibuang. --sertakan-sintetis hanya untuk uji rantai;
# PDF-nya diberi tanda besar "DATA SINTETIS".
set -euo pipefail
export LC_ALL=C.UTF-8

cd "$(dirname "$0")"
AWAL="${1:?periode awal wajib diisi (YYYY-MM-DD atau YYYY-MM-DDTHH:MM:SSZ)}"
AKHIR="${2:?periode akhir wajib diisi}"
OPSI="${3:-}"
: "${DATABASE_URL:?DATABASE_URL belum diatur}"

STEMPEL="$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p dat gbr hasil
LOG="hasil/log_pembangkitan_${STEMPEL}.txt"
exec > >(tee -a "$LOG") 2>&1
echo "== rantai laporan ${STEMPEL}: periode ${AWAL} .. ${AKHIR} ${OPSI}"

# Pengaman T-SEC-02: tidak boleh ada perintah dari muatan yang tereksekusi.
PENANDA=(/tmp/iot5_pwned /tmp/iot5_pwned2)
for p in "${PENANDA[@]}"; do rm -f "$p" 2>/dev/null || true; done

KERJA="$(mktemp -d)"                     # direktori kerja tersendiri, dibuang setelah selesai
trap 'rm -rf "$KERJA"' EXIT

echo "-- 1-2. kueri + agregasi"
python3 tools/agregasi.py --awal "$AWAL" --akhir "$AKHIR" --keluar dat/ ${OPSI:+"$OPSI"}

echo "-- 3. statistik"
rm -f dat/*.dat
python3 tools/statistik.py --masukan dat/ --keluar hasil/stat.json
sha256sum hasil/stat.json > hasil/stat.json.sha256
cat hasil/stat.json.sha256

echo "-- 4. gnuplot"
rm -f gbr/*.pdf
for gp in gnuplot/*.gp; do
  [ "$(basename "$gp")" = "umum.gp" ] && continue
  dat="$(sed -n 's/^# MASUKAN: *//p' "$gp" | head -1)"
  if [ -n "$dat" ] && ! grep -qv '^#' "$dat" 2>/dev/null; then
    echo "   lewati $gp (tidak ada data di $dat)"
    continue
  fi
  timeout 60 gnuplot "$gp"
  echo "   $gp -> gbr/$(basename "$gp" .gp).pdf"
done

echo "-- 5. nilai.tex"
python3 tools/bangkit_nilai.py --stat hasil/stat.json --keluar nilai.tex \
  --versi-gnuplot "$(gnuplot --version)" --versi-tex "$(pdflatex --version | head -1)"

echo "-- 6. pdflatex (tanpa shell escape, dengan batas waktu, akses berkas paranoid)"
for _ in 1 2; do
  openin_any=p openout_any=p timeout 120 pdflatex -interaction=nonstopmode -halt-on-error -no-shell-escape \
    -output-directory "$KERJA" templat/laporan.tex > "$KERJA/pdflatex.out" || {
      tail -40 "$KERJA/laporan.log"; echo "!! pdflatex gagal"; exit 1; }
done
grep -q "runsystem(.*)\.\.\.executed" "$KERJA/laporan.log" && { echo "!! shell escape tereksekusi"; exit 1; }
echo "   error=$(grep -c '^!' "$KERJA/laporan.log" || true) rujukan_tak_terdefinisi=$(grep -c 'Reference.*undefined' "$KERJA/laporan.log" || true)"

echo "-- 7. hash + arsip"
NAMA="laporan_$(date -u +%Y%m%d)"
cp "$KERJA/laporan.pdf" "hasil/${NAMA}.pdf"
cp "$KERJA/laporan.log" "hasil/${NAMA}.log"
sha256sum "hasil/${NAMA}.pdf" | tee -a hasil/laporan.sha256

for p in "${PENANDA[@]}"; do
  if [ -e "$p" ]; then echo "!! T-SEC-02 GAGAL: $p tercipta"; exit 1; fi
done
echo "   T-SEC-02: tidak ada berkas penanda perintah tercipta"
echo "== selesai. Berkas perantara: dat/ hasil/ nilai.tex (disimpan, tidak dibuang). Log: $LOG"
