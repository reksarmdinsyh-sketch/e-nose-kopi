#!/usr/bin/env python3
"""Paket OTA tiruan (diserahkan 5C ke 5A pada M2, Bagian 1.5 panduan).

Membangkitkan berkas biner deterministik berukuran tertentu — BUKAN firmware
sungguhan, hanya untuk menguji jalur OTA (manifes, potongan, SHA-256) —
lalu, bila --api dan --token diberikan, mengunggahnya ke registri.

Contoh:
  python3 alat_uji/buat_firmware_tiruan.py --versi 1.0.1 --ukuran 200000 --keluar /tmp/fw-1.0.1.bin
  ADMIN_TOKEN=... python3 alat_uji/buat_firmware_tiruan.py --versi 1.0.1 --api http://127.0.0.1:8080
  ADMIN_TOKEN=... python3 alat_uji/buat_firmware_tiruan.py --versi 1.0.2-failtest --kanal uji --api ...
"""
import argparse
import hashlib
import json
import os
import random
import urllib.request
import uuid


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--versi", required=True)
    p.add_argument("--ukuran", type=int, default=200_000)
    p.add_argument("--kanal", choices=["rilis", "uji"], default="rilis")
    p.add_argument("--catatan", default="paket OTA tiruan (bukan firmware sungguhan)")
    p.add_argument("--keluar", default=None)
    p.add_argument("--api", default=None)
    p.add_argument("--token", default=os.environ.get("ADMIN_TOKEN"))
    a = p.parse_args()

    rng = random.Random(a.versi)
    data = b"IOT5-TIRUAN\0" + a.versi.encode() + b"\0" + bytes(rng.getrandbits(8) for _ in range(a.ukuran))
    data = data[: a.ukuran]
    sha = hashlib.sha256(data).hexdigest()
    if a.keluar:
        with open(a.keluar, "wb") as f:
            f.write(data)
    print(f"versi {a.versi}: {len(data)} byte, sha256 {sha}")

    if a.api:
        if not a.token:
            p.error("--token atau ADMIN_TOKEN wajib untuk mengunggah")
        batas = uuid.uuid4().hex
        bagian = []
        for k, v in (("fw_version", a.versi), ("kanal", a.kanal), ("catatan", a.catatan)):
            bagian.append(f'--{batas}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode())
        bagian.append(f'--{batas}\r\nContent-Disposition: form-data; name="berkas"; filename="fw-{a.versi}.bin"\r\n'
                      f"Content-Type: application/octet-stream\r\n\r\n".encode() + data + b"\r\n")
        bagian.append(f"--{batas}--\r\n".encode())
        req = urllib.request.Request(f"{a.api}/api/firmware", data=b"".join(bagian), method="POST",
                                     headers={"Content-Type": f"multipart/form-data; boundary={batas}",
                                              "Authorization": f"Bearer {a.token}"})
        with urllib.request.urlopen(req) as r:
            print(json.dumps(json.load(r), indent=2))


if __name__ == "__main__":
    main()
