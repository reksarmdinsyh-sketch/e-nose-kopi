#!/usr/bin/env python3
"""Proses ulang pesan surat mati dengan skema validasi yang berlaku sekarang.

Dipakai setelah kontrak dilonggarkan (mis. label boleh memuat titik), supaya
pesan yang dulu ditolak masuk ke tabel data dengan WAKTU TERIMA ASLINYA.
Selalu menjalankan uji kering dulu, lalu meminta konfirmasi.

  python3 proses_ulang_surat_mati.py --device g07-b01
  python3 proses_ulang_surat_mati.py --device g07-b01 --alasan nilai_tidak_diizinkan --ya

ADMIN_TOKEN dibaca dari lingkungan (di VM: set -a; . /etc/iot5/platform.env; set +a).
Yang TIDAK diubah: penghitung penerimaan (riwayat saat tiba tetap "ditolak"),
keadaan perangkat (D1/D2), dan OTA. Baris surat mati tetap ada, ditandai
hasil_proses_ulang untuk jejak audit.
"""
import argparse
import json
import os
import sys
import urllib.error
import urllib.request


def panggil(api, token, badan):
    req = urllib.request.Request(f"{api}/api/surat-mati/proses-ulang", data=json.dumps(badan).encode(),
                                 headers={"Content-Type": "application/json", "Authorization": f"Bearer {token}"})
    try:
        with urllib.request.urlopen(req, timeout=600) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        sys.exit(f"API menolak ({e.code}): {e.read().decode(errors='replace')[:300]}")


def tampil(h):
    print(f"  diperiksa {h['diperiksa']}, akan/sudah diterima {h['diterima']}, duplikat {h['duplikat']}, "
          f"tetap ditolak {sum(h['tetap_ditolak'].values())} {h['tetap_ditolak'] or ''}")
    for c in h["contoh_tetap_ditolak"]:
        print(f"    #{c['id']} {c['alasan']}: {c['rincian'][:150]}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--device", help="hanya perangkat ini (mis. g07-b01)")
    p.add_argument("--alasan", help="hanya alasan ini (mis. nilai_tidak_diizinkan)")
    p.add_argument("--dari", help="ISO 8601 UTC")
    p.add_argument("--sampai", help="ISO 8601 UTC")
    p.add_argument("--batas", type=int, default=5000)
    p.add_argument("--ya", action="store_true", help="lewati konfirmasi")
    p.add_argument("--api", default=os.environ.get("API_URL", "http://127.0.0.1:8081"))
    p.add_argument("--token", default=os.environ.get("ADMIN_TOKEN"))
    a = p.parse_args()
    if not a.token:
        sys.exit("ADMIN_TOKEN belum diatur (di VM: set -a; . /etc/iot5/platform.env; set +a)")
    badan = {k: v for k, v in {"device_id": a.device, "alasan": a.alasan, "dari": a.dari, "sampai": a.sampai,
                                "batas": a.batas}.items() if v is not None}
    print("== uji kering (tidak menulis apa pun)")
    h = panggil(a.api, a.token, dict(badan, uji_saja=True))
    tampil(h)
    if h["diterima"] == 0:
        print("tidak ada pesan yang kini lolos — tidak ada yang perlu diproses ulang")
        return
    if not a.ya and input(f"proses ulang {h['diperiksa']} pesan sekarang? [y/N] ").strip().lower() != "y":
        print("dibatalkan")
        return
    print("== proses ulang")
    tampil(panggil(a.api, a.token, dict(badan, uji_saja=False)))
    print("selesai. Baris surat mati tetap ada dengan tanda hasil_proses_ulang; penghitung penerimaan tidak diubah.")


if __name__ == "__main__":
    main()
