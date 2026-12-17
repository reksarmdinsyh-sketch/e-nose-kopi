#!/usr/bin/env python3
"""Muat skema platform ke MySQL Railway (idempoten) dan daftarkan perangkat contoh.

Skema memakai CREATE TABLE IF NOT EXISTS / INSERT IGNORE / ON DUPLICATE KEY,
jadi aman dijalankan setiap kali kontainer menyala. Menunggu MySQL siap ≤ 60 s.
"""
import os
import re
import time
import urllib.parse

import pymysql

u = urllib.parse.urlparse(os.environ["DATABASE_URL"])
arg = dict(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
           password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"), autocommit=True)
for i in range(30):
    try:
        db = pymysql.connect(**arg)
        break
    except pymysql.err.OperationalError as e:
        print(f"menunggu MySQL ({e.args[0]})…")
        time.sleep(2)
else:
    raise SystemExit("MySQL tidak dapat dihubungi")


def pernyataan(teks):
    baris = []
    for l in teks.splitlines():
        if l.strip().startswith("--"):
            continue
        baris.append(re.sub(r"\s--\s.*$", "", l))   # komentar di ujung baris (boleh memuat ';')
    return [p.strip() for p in "\n".join(baris).split(";") if p.strip()]


k = db.cursor()
for f in ("basisdata/skema.sql", "basisdata/contoh_perangkat.sql"):
    for q in pernyataan(open(f, encoding="utf-8").read()):
        k.execute(q)
k.execute("SELECT COUNT(*) FROM perangkat")
print(f"skema siap di basis data '{arg['database']}' ({k.fetchone()[0]} perangkat terdaftar)")
