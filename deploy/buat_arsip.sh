#!/usr/bin/env bash
# buat_arsip.sh — arsip penyerahan milestone kelompok 5C-07.
#
#   ./deploy/buat_arsip.sh M3          -> IoT5_5C_07_M3.zip di akar repo
#
# Isi = berkas yang dilacak git pada HEAD (git archive), jadi berkas rahasia
# yang di-.gitignore tidak mungkin ikut. Sebelum zip dibuat, isi arsip dipindai
# untuk pola rahasia; bila ada temuan, arsip TIDAK dibuat.
set -euo pipefail
M="${1:?milestone wajib, mis. M3}"
[[ "$M" =~ ^M[0-9]+$ ]] || { echo "format milestone: M<angka>"; exit 2; }
cd "$(git rev-parse --show-toplevel)"
NAMA="IoT5_5C_07_${M}"
KELUAR="${NAMA}.zip"

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "!! ada perubahan belum di-commit — arsip memakai HEAD, perubahan itu TIDAK ikut"
fi

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
git archive --format=tar --prefix="${NAMA}/" HEAD | tar -x -C "$TMP"

echo "== pindai rahasia"
POLA='(BEGIN (RSA|OPENSSH|EC|PRIVATE) KEY|-----BEGIN CERTIFICATE|ADMIN_TOKEN=[^$<[:space:]]{8,}|(PASS|PASSWORD|SANDI)[A-Z_]*=[^$<"[:space:]]{6,}|mysql://[^:/[:space:]]+:[^@$<[:space:]]{4,}@|AccessKey|ghp_[A-Za-z0-9]{20,}|github_pat_|sk-[A-Za-z0-9]{20,}|"accessToken"[[:space:]]*:[[:space:]]*"[A-Za-z0-9]{12,}")'
TEMUAN="$(grep -rInE "$POLA" "$TMP/$NAMA" --exclude='*.pdf' --exclude='*.zip' \
          | grep -vE 'contoh|CONTOH|\*\*\*|user:sandi|<|\[ISI|isi_sandi|SANDI_DI_SINI|\.\.\.|xxxx|\$\{?[A-Z_]+\}?' || true)"
BERKAS_TERLARANG="$(cd "$TMP/$NAMA" && find . \( -name '*.env' ! -name '.env.contoh' -o -name '*.pem' -o -name '*.key' \
                    -o -name 'iot5_passwd' -o -name 'wifi_config.txt' -o -name '*.pass' \) -print)"
if [ -n "$TEMUAN$BERKAS_TERLARANG" ]; then
  echo "!! kemungkinan rahasia ditemukan — arsip tidak dibuat:"
  [ -n "$TEMUAN" ] && echo "$TEMUAN" | sed "s|$TMP/||" | cut -c1-160
  [ -n "$BERKAS_TERLARANG" ] && echo "$BERKAS_TERLARANG"
  exit 1
fi
echo "   bersih"

echo "== isi wajib (Bagian 1.6 / 15.2 panduan)"
for f in README.md kontrak/kontrak_mqtt_v1.0.md kontrak/kontrak_ota_v1.0.md platform/basisdata/skema.sql \
         laporan_otomatis/jalankan.sh dok/laporan.tex dok/matriks_pengujian_5C.md; do
  [ -e "$TMP/$NAMA/$f" ] && echo "   ada   $f" || echo "   TIDAK $f"
done
ls "$TMP/$NAMA/dok/laporan.pdf" >/dev/null 2>&1 && echo "   ada   dok/laporan.pdf" || echo "   belum dok/laporan.pdf (jalankan laporan_otomatis/laporan_resmi.sh lalu commit)"

rm -f "$KELUAR"
( cd "$TMP" && zip -qr -X "$OLDPWD/$KELUAR" "$NAMA" )
{
  echo "arsip   : $KELUAR"
  echo "commit  : $(git rev-parse HEAD) ($(git rev-parse --abbrev-ref HEAD))"
  echo "dibuat  : $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "berkas  : $(unzip -Z1 "$KELUAR" | grep -vc '/$')"
  echo "ukuran  : $(du -h "$KELUAR" | cut -f1)"
  echo "sha256  : $(sha256sum "$KELUAR" | cut -d' ' -f1)"
} | tee "${NAMA}.sha256.txt"
