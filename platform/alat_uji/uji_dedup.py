#!/usr/bin/env python3
"""Uji deduplikasi QoS 1 dengan sesi yang sengaja diputus (T-MQTT-04).

Bukti yang diminta Bagian 9.3 panduan: jumlah baris tersimpan sama dengan
jumlah pesan UNIK yang diterbitkan, bukan jumlah pesan yang tiba.

Langkah:
  1. Terbitkan N muatan inferensi QoS 1 dengan msg_id unik (sesi persisten).
  2. Di tengah sesi, tutup soket paksa (tanpa DISCONNECT) → klien menyambung
     ulang dan mengirim ulang pesan yang belum di-PUBACK (bendera DUP).
  3. Terbitkan ulang K msg_id yang sudah terkirim (duplikat aras aplikasi).
  4. Hitung baris tersimpan untuk penanda uji ini langsung di basis data,
     dan selisih penghitung duplikat platform.

Keluaran: ../hasil/bukti_dedup.log

Contoh:
  DATABASE_URL=mysql://iot5:****@127.0.0.1:3306/iot5_platform \\
  python3 alat_uji/uji_dedup.py --device t07-b02 --n 300 --ulang 40
"""
import argparse
import os
import random
import time
import urllib.parse

import pymysql

from _bersama import argumen_mqtt, inti, kirim, klien, topik, ts


def sambung_db(url: str):
    u = urllib.parse.urlparse(url)
    return pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                           password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"), autocommit=True)


def hitung_duplikat(db, dev):
    with db.cursor() as k:
        k.execute("SELECT COALESCE(SUM(duplikat),0), COALESCE(SUM(diterima),0) FROM penghitung_penerimaan WHERE device_id=%s", (dev,))
        d, t = k.fetchone()
        return int(d), int(t)


def main():
    p = argumen_mqtt(argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter))
    p.add_argument("--device", default="t07-b02")
    p.add_argument("--n", type=int, default=300)
    p.add_argument("--ulang", type=int, default=40, help="duplikat aras aplikasi")
    p.add_argument("--db", default=os.environ.get("DATABASE_URL"))
    p.add_argument("--keluar", default="../hasil/bukti_dedup.log")
    a = p.parse_args()
    if not a.db:
        p.error("DATABASE_URL/--db wajib (hanya dibaca untuk menghitung baris)")

    db = sambung_db(a.db)
    dev, t0 = a.device, time.time()
    tag = f"dedup{int(t0)}"
    dup0, ter0 = hitung_duplikat(db, dev)

    putus = {"n": 0}
    c = klien(a, f"uji-dedup-{dev}", clean=False)
    c.reconnect_delay_set(1, 2)
    c.max_inflight_messages_set(50)
    c.on_disconnect = lambda *_: putus.__setitem__("n", putus["n"] + 1)
    c.connect(a.host, a.port, 15)
    c.loop_start()

    T = topik(a.tenant, dev, "telemetry", "inference")
    muatan = []
    for i in range(a.n):
        m = inti(dev, f"{dev}-{tag}-{i:06d}", "1.0.0", "replay", t0)
        m.update({"model_id": "TIRUAN-v1", "model_sha256": "0" * 64, "tugas": "klasifikasi", "label": "etanol",
                  "label_idx": 0, "skor": [1.0], "nilai": None, "nilai_satuan": None,
                  "latensi_inferensi_us": 1000, "sumber_cuplikan": tag})
        muatan.append(m)
        kirim(c, T, m, qos=1)
        if i == a.n // 2:
            # Putus paksa: soket ditutup tanpa DISCONNECT, pesan in-flight akan dikirim ulang.
            c.socket().close()
            print(f"[{ts()}] soket ditutup paksa setelah pesan ke-{i}")
            time.sleep(3)
        time.sleep(0.005)

    rng = random.Random(7)
    for m in rng.sample(muatan, min(a.ulang, len(muatan))):
        kirim(c, T, m, qos=1)
    time.sleep(5)
    c.loop_stop()
    c.disconnect()
    time.sleep(2)

    with db.cursor() as k:
        k.execute("SELECT COUNT(*), COUNT(DISTINCT msg_id) FROM telemetri_inferensi WHERE device_id=%s AND msg_id LIKE %s",
                  (dev, f"{dev}-{tag}-%"))
        baris, unik = k.fetchone()
    dup1, ter1 = hitung_duplikat(db, dev)

    ok = baris == a.n and unik == a.n
    log = [
        f"# T-MQTT-04 bukti deduplikasi — {ts()}",
        f"perangkat            : {dev} (tiruan, synthetic=true)",
        f"penanda uji          : {tag}",
        f"pesan unik terbit    : {a.n}",
        f"duplikat aplikasi    : {a.ulang} (msg_id sama diterbitkan ulang)",
        f"pemutusan paksa      : 1 kali di pesan ke-{a.n // 2}; on_disconnect terpanggil {putus['n']} kali",
        f"baris tersimpan      : {baris} (msg_id unik {unik})",
        f"penghitung diterima  : +{ter1 - ter0}",
        f"penghitung duplikat  : +{dup1 - dup0} (≥ {a.ulang} diharapkan; lebihnya = kirim ulang DUP setelah putus)",
        f"kesimpulan           : {'LULUS' if ok else 'GAGAL'} — baris tersimpan {'=' if ok else '≠'} pesan unik terbit",
        "batasan keunikan     : UNIQUE KEY uq_inf_dev_msg (device_id, msg_id) di basisdata/skema.sql",
    ]
    teks = "\n".join(log) + "\n"
    print(teks)
    if a.keluar:
        with open(a.keluar, "w", encoding="utf-8") as f:
            f.write(teks)


if __name__ == "__main__":
    main()
