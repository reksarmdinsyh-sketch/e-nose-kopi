#!/usr/bin/env bash
# laporan_resmi.sh — jalan RESMI rantai laporan (uji I5) + laporan akhir kelompok.
#
#   DATABASE_URL=... ./laporan_resmi.sh <awal> <akhir>
#   contoh: ./laporan_resmi.sh 2026-12-16T00:00:00Z 2026-12-17T00:00:00Z
#   uji rantai saja (BUKAN laporan resmi): tambah argumen ketiga --sertakan-sintetis
#
# 1. jalankan.sh DUA KALI atas periode yang sama (tanpa data sintetis) dan
#    bandingkan hash stat.json  -> bukti T-REP-02 (hasil/reproduksi_<stempel>.txt)
# 2. salin nilai.tex, gbr/*.pdf, dat/*.dat, gnuplot/*.gp ke ../dok/
#    (Listing 15.2: dok/gnuplot, dok/dat; angka laporan akhir dari nilai.tex)
# 3. kompilasi ../dok/laporan.tex -> ../dok/laporan.pdf
# Periode sebaiknya dimulai dan diakhiri di jam bulat (penghitung beresolusi jam).
set -euo pipefail
export LC_ALL=C.UTF-8
cd "$(dirname "$0")"
AWAL="${1:?awal periode wajib (mis. 2026-12-16T00:00:00Z)}"
AKHIR="${2:?akhir periode wajib}"
: "${DATABASE_URL:?DATABASE_URL belum diatur}"
OPSI="${3:-}"
if [ -n "$OPSI" ] && [ "$OPSI" != "--sertakan-sintetis" ]; then echo "argumen ketiga hanya boleh --sertakan-sintetis"; exit 2; fi
# periode yang belum selesai dipotong ke waktu kueri -> dua jalan bisa berbeda; laporan resmi wajib periode lampau
if [ "$(date -u -d "$AKHIR" +%s)" -gt "$(date -u +%s)" ]; then
  echo "akhir periode ($AKHIR) masih di masa depan; pilih periode yang sudah selesai (jam bulat)"; exit 2
fi
[ -n "$OPSI" ] && echo "!! MODE UJI: data sintetis disertakan — hasilnya BUKAN laporan resmi (T-REP-03 menuntut tanpa sintetis)"
STEMPEL="$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p hasil
REP="hasil/reproduksi_${STEMPEL}.txt"

echo "== jalan 1"; ./jalankan.sh "$AWAL" "$AKHIR" ${OPSI:+"$OPSI"} > "hasil/jalan1_${STEMPEL}.txt" 2>&1 || { tail -30 "hasil/jalan1_${STEMPEL}.txt"; exit 1; }
H1="$(cut -c1-64 hasil/stat.json.sha256)"; cp hasil/stat.json "hasil/stat_jalan1_${STEMPEL}.json"
sleep 2
echo "== jalan 2"; ./jalankan.sh "$AWAL" "$AKHIR" ${OPSI:+"$OPSI"} > "hasil/jalan2_${STEMPEL}.txt" 2>&1 || { tail -30 "hasil/jalan2_${STEMPEL}.txt"; exit 1; }
H2="$(cut -c1-64 hasil/stat.json.sha256)"; cp hasil/stat.json "hasil/stat_jalan2_${STEMPEL}.json"
{
  echo "# T-REP-02 reproduktibilitas — periode $AWAL .. $AKHIR — $STEMPEL ${OPSI:+(MODE UJI $OPSI)}"
  echo "stat.json jalan 1 : $H1"
  echo "stat.json jalan 2 : $H2"
  if [ "$H1" = "$H2" ]; then echo "kesimpulan        : LULUS — identik byte demi byte"; else echo "kesimpulan        : GAGAL — berbeda"; diff "hasil/stat_jalan1_${STEMPEL}.json" "hasil/stat_jalan2_${STEMPEL}.json" | head -20; fi
  echo "PDF (berbeda karena memuat waktu pembangkitan):"; tail -2 hasil/laporan.sha256
} | tee "$REP"

# mode uji: jangan sentuh dok/ di repo — kerjakan di salinan sementara
KERJA="$(mktemp -d)"; trap 'rm -rf "$KERJA"' EXIT
if [ -n "$OPSI" ]; then DOK="$KERJA/dok"; cp -r ../dok "$DOK"; PDF_AKHIR="hasil/laporan_akhir_UJI_${STEMPEL}.pdf"
else DOK="$(cd ../dok && pwd)"; PDF_AKHIR="../dok/laporan.pdf"; fi

echo "== T-STA-02: hitungan manual atas dat/ vs stat.json, nilai.tex, PDF"
PDF_OTO="$(ls -t hasil/laporan_2*.pdf | head -1)"
python3 tools/periksa_manual.py --dir . --pdf "$PDF_OTO" | tee -a "$REP" || echo "!! ada angka tidak cocok — lihat hasil/periksa_manual.md"

echo "== salin hasil rantai ke $DOK"
mkdir -p "$DOK/gbr" "$DOK/dat" "$DOK/gnuplot" "$KERJA/bangun"
cp nilai.tex "$DOK/nilai.tex"
rm -f "$DOK"/gbr/*.pdf "$DOK"/dat/*.dat
cp gbr/*.pdf "$DOK/gbr/" 2>/dev/null || true
cp dat/*.dat dat/kueri_manifes.json "$DOK/dat/" 2>/dev/null || true
cp gnuplot/*.gp "$DOK/gnuplot/"

echo "== kompilasi laporan akhir (dok/laporan.tex)"
B="$KERJA/bangun"
( cd "$DOK"
  pdflatex -interaction=nonstopmode -halt-on-error -no-shell-escape -output-directory "$B" laporan.tex > /dev/null
  ( cd "$B" && BIBINPUTS="$DOK:" BSTINPUTS="$DOK:" bibtex laporan > /dev/null ) || echo "   (bibtex: peringatan, lihat $B/laporan.blg)"
  pdflatex -interaction=nonstopmode -no-shell-escape -output-directory "$B" laporan.tex > /dev/null
  pdflatex -interaction=nonstopmode -no-shell-escape -output-directory "$B" laporan.tex > /dev/null
) || { grep -A3 '^!' "$B/laporan.log" | head -20; exit 1; }
cp "$B/laporan.pdf" "$PDF_AKHIR"
if [ -z "$OPSI" ]; then  # bukti jalan resmi ikut ke hasil/ di akar repo (di-commit)
  mkdir -p ../hasil/laporan_resmi
  cp "$REP" hasil/stat.json hasil/stat.json.sha256 hasil/laporan.sha256 hasil/periksa_manual.md ../hasil/laporan_resmi/
  cp "$(ls -t hasil/laporan_2*.pdf | head -1)" ../hasil/laporan_resmi/
  cp "$(ls -t hasil/log_pembangkitan_*.txt | head -1)" ../hasil/laporan_resmi/
fi
echo "   galat LaTeX=$(grep -c '^!' "$B/laporan.log" || true); rujukan tak terdefinisi=$(grep -c 'undefined' "$B/laporan.log" || true)"
echo "   penanda yang masih harus diisi: \\isi=$(grep -o '\\isi{' "$DOK/laporan.tex" | wc -l), \\belum=$(grep -o '\\belum{' "$DOK/laporan.tex" | wc -l) (definisi termasuk)"
echo "== selesai: $PDF_AKHIR, $REP, laporan otomatis di hasil/laporan_*.pdf"
