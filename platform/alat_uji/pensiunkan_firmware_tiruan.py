#!/usr/bin/env python3
"""Pindahkan firmware TIRUAN simulator ke nama <versi>-tiruan di registri.

Uji simulator OTA (8 Des) mendaftarkan biner acak dengan nomor versi biasa
(1.1.0, 1.2.0, ...). Nomor itu bentrok dengan versi firmware asli 5A: registri
memegang satu biner per versi, sehingga kampanye 1.1.0 bisa mengirim biner
tiruan ke papan. Skrip ini mengganti nama entri tiruan (baris DB + berkas di
FW_DIR) menjadi <versi>-tiruan. Riwayat kampanye lama tetap utuh (relasi lewat id).

Tanpa --versi: hanya baris dengan catatan 'paket OTA tiruan%' yang disentuh.
Dengan --versi 1.1.0: versi itu dipindahkan apa pun catatannya.

  set -a; . /etc/iot5/platform.env; set +a
  python3 platform/alat_uji/pensiunkan_firmware_tiruan.py          # tampilkan rencana
  python3 platform/alat_uji/pensiunkan_firmware_tiruan.py --ya     # jalankan
"""
import argparse
import hashlib
import os
import urllib.parse

import pymysql

REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--ya", action="store_true")
    p.add_argument("--versi", nargs="+", help="pindahkan versi ini saja, apa pun catatannya (mis. 1.1.0)")
    p.add_argument("--fw-dir", default=os.environ.get("FW_DIR", "data_firmware"))
    a = p.parse_args()
    fw_dir = a.fw_dir if os.path.isabs(a.fw_dir) else os.path.join(REPO, "platform", a.fw_dir)
    u = urllib.parse.urlparse(os.environ["DATABASE_URL"])
    db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                         password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"))
    k = db.cursor()
    if a.versi:
        k.execute("SELECT id, fw_version, nama_berkas, sha256 FROM firmware WHERE fw_version IN %s ORDER BY id", (a.versi,))
    else:
        k.execute("SELECT id, fw_version, nama_berkas, sha256 FROM firmware "
                  "WHERE catatan_perubahan LIKE 'paket OTA tiruan%' AND fw_version NOT LIKE '%-tiruan' ORDER BY id")
    baris = k.fetchall()
    if not baris:
        print("tidak ada firmware tiruan yang perlu dipindahkan")
        return
    print(f"FW_DIR = {fw_dir}")
    for i, v, nama, sha in baris:
        print(f"  #{i} {v:16} {nama} -> {v}-tiruan / {v}-tiruan.bin")
    if not a.ya:
        print("rencana saja; jalankan lagi dengan --ya")
        return
    for i, v, nama, sha in baris:
        lama, baru = os.path.join(fw_dir, nama), os.path.join(fw_dir, f"{v}-tiruan.bin")
        if os.path.exists(lama) and hashlib.sha256(open(lama, "rb").read()).hexdigest() == sha:
            os.rename(lama, baru)
            pindah = "berkas dipindah"
        else:
            pindah = "berkas tidak ada/berbeda — hanya baris DB"
        k.execute("UPDATE firmware SET fw_version = %s, nama_berkas = %s WHERE id = %s", (f"{v}-tiruan", f"{v}-tiruan.bin", i))
        db.commit()
        print(f"  #{i} {v} -> {v}-tiruan ({pindah})")


if __name__ == "__main__":
    main()
