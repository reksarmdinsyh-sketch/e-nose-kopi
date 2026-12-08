#!/usr/bin/env python3
"""Tahap 1–2 rantai laporan: jalankan kueri tersimpan (query/*.sql) atas satu
periode, lalu tulis hasilnya apa adanya ke dat/kueri_*.tsv.

Kueri TIDAK diketik ulang di sini: setiap berkas .sql dibaca dari disk, dan
hash SHA-256-nya dicatat di dat/kueri_manifes.json bersama jumlah baris,
sehingga setiap angka di laporan dapat ditelusuri ke kueri yang
menghasilkannya (pertanyaan pertahanan C12).

Koneksi dibaca dari DATABASE_URL (mysql://user:sandi@host:port/db). Kata sandi
tidak pernah ditulis ke berkas keluaran.
"""
import argparse
import csv
import decimal
import glob
import hashlib
import json
import os
import sys
import urllib.parse
from datetime import datetime, timedelta, timezone

import pymysql


def urai_tanggal(s: str) -> datetime:
    for f in ("%Y-%m-%dT%H:%M:%SZ", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%d"):
        try:
            return datetime.strptime(s, f)
        except ValueError:
            pass
    raise SystemExit(f"tanggal tidak dikenali: {s!r} (pakai YYYY-MM-DD atau YYYY-MM-DDTHH:MM:SSZ)")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--awal", required=True, help="awal periode UTC, inklusif (YYYY-MM-DD[THH:MM:SSZ])")
    p.add_argument("--akhir", required=True, help="akhir periode UTC; tanggal saja = sampai akhir hari itu")
    p.add_argument("--sertakan-sintetis", action="store_true",
                   help="HANYA untuk uji rantai: data synthetic disertakan dan laporan diberi tanda")
    p.add_argument("--keluar", default="dat")
    p.add_argument("--query", default="query")
    p.add_argument("--db", default=os.environ.get("DATABASE_URL"))
    a = p.parse_args()
    if not a.db:
        p.error("DATABASE_URL belum diatur")

    awal = urai_tanggal(a.awal)
    akhir = urai_tanggal(a.akhir)
    if len(a.akhir) == 10:
        akhir += timedelta(days=1)  # tanggal saja → inklusif sampai akhir hari
    if akhir <= awal:
        p.error("akhir harus setelah awal")
    # Periode yang belum selesai dipotong pada waktu kueri, agar durasi
    # (ketersediaan) tidak dihitung sampai waktu yang belum terjadi.
    kini = datetime.now(timezone.utc).replace(tzinfo=None, microsecond=0)
    akhir_efektif = min(akhir, kini)

    u = urllib.parse.urlparse(a.db)
    db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                         password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"),
                         charset="utf8mb4", autocommit=True)
    with db.cursor() as k:
        k.execute("SET time_zone = '+00:00'")  # UNIX_TIMESTAMP atas DATETIME UTC
        k.execute("SELECT VERSION()")
        versi_db = k.fetchone()[0]

    os.makedirs(a.keluar, exist_ok=True)
    for lama in glob.glob(os.path.join(a.keluar, "kueri_*.tsv")):
        os.remove(lama)
    param = {"awal": awal, "akhir": akhir_efektif, "sintetis": 1 if a.sertakan_sintetis else 0}
    manifes = {"periode_awal": awal.strftime("%Y-%m-%dT%H:%M:%SZ"), "periode_akhir": akhir.strftime("%Y-%m-%dT%H:%M:%SZ"),
               "periode_akhir_efektif": akhir_efektif.strftime("%Y-%m-%dT%H:%M:%SZ"),
               "periode_belum_selesai": akhir_efektif < akhir,
               "sertakan_sintetis": a.sertakan_sintetis, "versi_basis_data": versi_db, "kueri": []}

    for jalur in sorted(glob.glob(os.path.join(a.query, "*.sql"))):
        sql = open(jalur, encoding="utf-8").read()
        nama = os.path.splitext(os.path.basename(jalur))[0]
        with db.cursor() as k:
            k.execute(sql, param)
            kolom = [d[0] for d in k.description]
            baris = k.fetchall()
        keluar = os.path.join(a.keluar, f"kueri_{nama}.tsv")
        with open(keluar, "w", encoding="utf-8", newline="") as f:
            w = csv.writer(f, delimiter="\t", lineterminator="\n")
            w.writerow(kolom)
            for b in baris:
                w.writerow(["NA" if v is None else float(v) if isinstance(v, decimal.Decimal) else v for v in b])
        manifes["kueri"].append({"berkas": os.path.relpath(jalur), "sha256": hashlib.sha256(sql.encode()).hexdigest(),
                                 "keluaran": os.path.relpath(keluar), "jumlah_baris": len(baris)})
        print(f"{nama:32} {len(baris):7} baris", file=sys.stderr)

    with open(os.path.join(a.keluar, "kueri_manifes.json"), "w", encoding="utf-8") as f:
        json.dump(manifes, f, indent=2, sort_keys=True, ensure_ascii=False)
        f.write("\n")


if __name__ == "__main__":
    main()
