#!/usr/bin/env python3
"""Pelanggan pencatat (keluaran M1 Kelas 5C).

Berlangganan seluruh ruang nama iot5/# dan menulis setiap pesan yang masuk —
apa pun isinya, sah atau tidak — sebagai satu baris JSON (JSONL) ke berkas
dan ke layar. Dipakai sebagai broker uji bersama 5A dan sebagai rekaman
mentah sesi integrasi (I2–I6).

Contoh:
  python3 alat_uji/pelanggan_pencatat.py --keluar ../hasil/rekaman_sesi.jsonl
  python3 alat_uji/pelanggan_pencatat.py --filter 'iot5/+/+/ota/#'
"""
import argparse
import base64
import json
import sys
import time

from _bersama import argumen_mqtt, klien, ts


def main():
    p = argumen_mqtt(argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter))
    p.add_argument("--filter", default="iot5/#")
    p.add_argument("--keluar", default=None, help="berkas JSONL (ditambahkan)")
    p.add_argument("--diam", action="store_true", help="jangan cetak ke layar")
    p.add_argument("--durasi", type=float, default=0, help="detik; 0 = sampai Ctrl-C")
    a = p.parse_args()

    f = open(a.keluar, "a", encoding="utf-8") if a.keluar else None
    jumlah = 0

    def saat_sambung(c, _u, _f, rc, _p):
        print(f"# tersambung rc={rc}; berlangganan {a.filter}", file=sys.stderr)
        c.subscribe(a.filter, qos=1)

    def saat_pesan(_c, _u, m):
        nonlocal jumlah
        jumlah += 1
        try:
            isi = m.payload.decode("utf-8")
            enc = "utf8"
        except UnicodeDecodeError:
            isi = base64.b64encode(m.payload).decode()
            enc = "base64"
        baris = {"ts_terima": ts(), "topik": m.topic, "qos": m.qos, "retain": bool(m.retain),
                 "ukuran_byte": len(m.payload), "enc": enc, "muatan": isi}
        s = json.dumps(baris, ensure_ascii=False)
        if f:
            f.write(s + "\n")
            f.flush()
        if not a.diam:
            print(s if len(s) < 400 else s[:400] + "…")

    c = klien(a, f"pencatat-{int(time.time())}")
    c.on_connect = saat_sambung
    c.on_message = saat_pesan
    c.connect(a.host, a.port, 30)
    c.loop_start()
    try:
        mulai = time.time()
        while a.durasi <= 0 or time.time() - mulai < a.durasi:
            time.sleep(0.2)
    except KeyboardInterrupt:
        pass
    c.loop_stop()
    print(f"# {jumlah} pesan tercatat", file=sys.stderr)


if __name__ == "__main__":
    main()
