#!/usr/bin/env python3
"""T-DB-03: kueri agregasi berjendela waktu atas volume data uji.

Menyisipkan N baris inferensi SINTETIS (perangkat tiruan, msg_id berawalan
penanda) yang tersebar selama --hari terakhir, lalu menjalankan setiap kueri
laporan (laporan_otomatis/query/*.sql) dan kueri dasbor D3 atas periode itu,
mencatat waktu eksekusi dan rencana kueri (EXPLAIN), kemudian menghapus lagi
baris uji (kecuali --simpan).

Keluaran: hasil/uji_volume_db.log

Contoh: DATABASE_URL=... python3 uji_volume.py --n 200000
"""
import argparse
import glob
import json
import os
import random
import time
import urllib.parse
from datetime import datetime, timedelta, timezone

import pymysql

DIR = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(DIR, "..", ".."))
LABEL = ["etanol", "etilena", "amonia", "asetaldehida", "aseton", "toluena"]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--n", type=int, default=200_000)
    p.add_argument("--hari", type=int, default=7)
    p.add_argument("--device", default="t07-b01")
    p.add_argument("--db", default=os.environ.get("DATABASE_URL"))
    p.add_argument("--simpan", action="store_true", help="jangan hapus baris uji")
    p.add_argument("--jendela", default="1,24,168", help="panjang jendela kueri (jam), dipisah koma")
    a = p.parse_args()
    u = urllib.parse.urlparse(a.db)
    db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                         password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"), autocommit=False)
    k = db.cursor()
    k.execute("SET time_zone = '+00:00'")
    k.execute("SELECT tenant FROM perangkat WHERE device_id=%s AND jenis='tiruan'", (a.device,))
    tenant = k.fetchone()
    assert tenant, f"{a.device} harus perangkat tiruan terdaftar"
    tanda = f"vol{int(time.time())}"
    akhir = datetime.now(timezone.utc).replace(tzinfo=None, microsecond=0)
    awal = akhir - timedelta(days=a.hari)
    rng = random.Random(7)
    log = [f"# T-DB-03 uji volume — {akhir:%Y-%m-%dT%H:%M:%S}Z", f"baris uji: {a.n} inferensi sintetis ({a.device}) "
           f"tersebar {awal:%Y-%m-%dT%H:%M}Z .. {akhir:%Y-%m-%dT%H:%M}Z, penanda msg_id {tanda}-*"]

    t0 = time.time()
    sql = ("INSERT INTO telemetri_inferensi (device_id, tenant, msg_id, schema_version, ts_perangkat, ts_sync, ts_terima, "
           "ts_efektif, uptime_ms, fw_version, mode, synthetic, model_id, model_sha256, tugas, label, label_idx, skor, nilai, "
           "nilai_satuan, latensi_inferensi_us, sumber_cuplikan) VALUES "
           "(%s,%s,%s,'1.0',%s,1,%s,%s,%s,'1.0.0','replay',1,'VOL','" + "0" * 64 + "','klasifikasi',%s,%s,%s,NULL,NULL,%s,'VOL')")
    batch = []
    for i in range(a.n):
        t = awal + timedelta(seconds=rng.random() * a.hari * 86400)
        j = rng.randrange(len(LABEL))
        batch.append((a.device, tenant[0], f"{tanda}-{i:07d}", t, t + timedelta(milliseconds=rng.randint(40, 400)), t,
                      i * 1000, LABEL[j], j, json.dumps([1.0]), rng.randint(900, 2500)))
        if len(batch) == 5000:
            k.executemany(sql, batch); db.commit(); batch = []
    if batch:
        k.executemany(sql, batch); db.commit()
    log.append(f"waktu sisip: {time.time() - t0:.1f} s")
    k.execute("SELECT COUNT(*) FROM telemetri_inferensi")
    log.append(f"total baris telemetri_inferensi saat uji: {k.fetchone()[0]}")
    log.append("")
    jendela = [float(x) for x in a.jendela.split(",")]
    kepala = f"{'kueri':32}" + "".join(f" {f'{j:g} jam: baris':>15} {'ms':>8}" for j in jendela) + "  indeks (EXPLAIN, jendela terkecil | terbesar)"
    log += [kepala, "-" * len(kepala)]

    kueri = [(os.path.basename(f), open(f, encoding="utf-8").read())
             for f in sorted(glob.glob(os.path.join(REPO, "laporan_otomatis", "query", "*.sql")))]
    kueri.append(("dasbor_D3_inferensi (api.rs)",
                  "SELECT device_id, ts_efektif, label FROM telemetri_inferensi WHERE ts_efektif BETWEEN %(awal)s AND %(akhir)s "
                  "AND device_id = '" + a.device + "' AND (synthetic = FALSE OR %(sintetis)s = 1) ORDER BY ts_efektif DESC LIMIT 3000"))

    def indeks(q, param):
        k.execute("EXPLAIN " + q, param)
        kol = [d[0] for d in k.description]
        keys = sorted({str(dict(zip(kol, r)).get("key")) for r in k.fetchall()} - {"None"})
        return ",".join(keys) or "pindai-penuh"

    for nama, q in kueri:
        sel = f"{nama[:32]:32}"
        for j in jendela:
            param = {"awal": akhir - timedelta(hours=j), "akhir": akhir, "sintetis": 1}
            t1 = time.perf_counter()
            k.execute(q, param)
            n = len(k.fetchall())
            sel += f" {n:15d} {1000 * (time.perf_counter() - t1):8.1f}"
        p_kecil = {"awal": akhir - timedelta(hours=min(jendela)), "akhir": akhir, "sintetis": 1}
        p_besar = {"awal": akhir - timedelta(hours=max(jendela)), "akhir": akhir, "sintetis": 1}
        log.append(sel + f"  {indeks(q, p_kecil)} | {indeks(q, p_besar)}")
    log += ["", "Catatan: semua baris uji bertanda synthetic, jadi kueri dijalankan dengan sintetis=1 (kasus terberat).",
            "Waktu mencakup pengambilan seluruh baris ke Python. Pada jendela besar yang mencakup hampir seluruh tabel,",
            "pemindaian penuh memang rencana termurah; pada jendela kecil (laporan per periode) indeks waktu dipakai."]

    if not a.simpan:
        k.execute("DELETE FROM telemetri_inferensi WHERE device_id=%s AND msg_id LIKE %s", (a.device, f"{tanda}-%"))
        db.commit()
        log.append(f"\nbaris uji dihapus kembali: {k.rowcount}")
    teks = "\n".join(log) + "\n"
    print(teks)
    os.makedirs(os.path.join(REPO, "hasil"), exist_ok=True)
    open(os.path.join(REPO, "hasil", "uji_volume_db.log"), "w", encoding="utf-8").write(teks)


if __name__ == "__main__":
    main()
