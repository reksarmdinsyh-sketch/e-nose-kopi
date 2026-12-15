#!/usr/bin/env python3
"""Terapkan migrasi basis data yang belum tercatat di versi_skema_db.

  DATABASE_URL=mysql://... python3 terapkan_migrasi.py          # terapkan
  DATABASE_URL=mysql://... python3 terapkan_migrasi.py --cek    # hanya tampilkan

Berkas: migrasi/NNN_nama.sql, diterapkan berurutan menurut NNN. Setiap berkas
harus idempoten dan mencatat versinya sendiri ke versi_skema_db.
"""
import argparse
import glob
import os
import re
import urllib.parse

import pymysql

DIR = os.path.dirname(os.path.abspath(__file__))


def pernyataan(teks):
    """Pecah SQL menjadi pernyataan; abaikan komentar '--' satu baris."""
    baris = [l for l in teks.splitlines() if not l.strip().startswith("--")]
    return [p.strip() for p in "\n".join(baris).split(";") if p.strip()]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--db", default=os.environ.get("DATABASE_URL"))
    p.add_argument("--cek", action="store_true")
    a = p.parse_args()
    if not a.db:
        raise SystemExit("DATABASE_URL belum diatur (di VM: set -a; . /etc/iot5/platform.env; set +a)")
    u = urllib.parse.urlparse(a.db)
    db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                         password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"), autocommit=True)
    k = db.cursor()
    k.execute("SELECT versi FROM versi_skema_db")
    sudah = {r[0] for r in k.fetchall()}
    for f in sorted(glob.glob(os.path.join(DIR, "migrasi", "*.sql"))):
        m = re.match(r"(\d+)_", os.path.basename(f))
        if not m:
            continue
        v = int(m.group(1))
        if v in sudah:
            print(f"  sudah   {os.path.basename(f)}")
            continue
        if a.cek:
            print(f"  BELUM   {os.path.basename(f)}")
            continue
        for q in pernyataan(open(f, encoding="utf-8").read()):
            k.execute(q)
        print(f"  DITERAPKAN {os.path.basename(f)}")
    k.execute("SELECT versi, diterapkan, keterangan FROM versi_skema_db ORDER BY versi")
    for r in k.fetchall():
        print(f"  versi {r[0]}: {r[2]} ({r[1]})")


if __name__ == "__main__":
    main()
