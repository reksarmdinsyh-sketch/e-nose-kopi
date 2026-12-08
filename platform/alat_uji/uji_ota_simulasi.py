#!/usr/bin/env python3
"""Uji SERVER OTA 5C memakai simulator klien (perangkat_ota_tiruan.py).

Menjalankan rangkaian kampanye yang mencerminkan skenario T-OTA-01..07 dari
sisi server: manifes, pemotongan, pengiriman ulang, pemantauan, registri, dan
riwayat kampanye gagal. Bukti T-OTA-01..07 yang DINILAI tetap harus diambil
dari papan ESP32-S3 5A; log di sini bernama sim_ota_*.log agar tidak tertukar.

Butuh: platform berjalan, ADMIN_TOKEN, perangkat t01-ota terdaftar (tiruan).

Contoh:
  ADMIN_TOKEN=... python3 alat_uji/uji_ota_simulasi.py --api http://127.0.0.1:8080
"""
import argparse
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request

DIR = os.path.dirname(os.path.abspath(__file__))


def api(a, jalur, data=None, metode=None):
    req = urllib.request.Request(a.api + jalur, method=metode or ("POST" if data is not None else "GET"),
                                 data=json.dumps(data).encode() if data is not None else None,
                                 headers={"Content-Type": "application/json", "Authorization": f"Bearer {a.token}"})
    try:
        with urllib.request.urlopen(req) as r:
            isi = r.read().decode()
            return json.loads(isi) if r.headers.get_content_type() == "application/json" else isi
    except urllib.error.HTTPError as e:
        return {"galat": e.code, "pesan": e.read().decode()}


def firmware(a, versi, kanal="rilis", ukuran=60_000):
    ada = {f["fw_version"]: f["id"] for f in api(a, "/api/firmware")}
    if versi not in ada:
        subprocess.run([sys.executable, os.path.join(DIR, "buat_firmware_tiruan.py"), "--versi", versi, "--kanal", kanal,
                        "--ukuran", str(ukuran), "--api", a.api, "--token", a.token], check=True, stdout=subprocess.DEVNULL)
        ada = {f["fw_version"]: f["id"] for f in api(a, "/api/firmware")}
    return ada[versi]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--api", default="http://127.0.0.1:8080")
    p.add_argument("--token", default=os.environ.get("ADMIN_TOKEN"))
    p.add_argument("--device", default="t01-ota")
    p.add_argument("--keluar", default=os.path.join(DIR, "..", "..", "hasil"))
    p.add_argument("--lewati-mandek", action="store_true", help="lewati skenario mandek (±2 menit)")
    a = p.parse_args()

    fw_awal = (next((d for d in api(a, "/api/perangkat") if d["device_id"] == a.device), {}) or {}).get("fw_version") or "1.0.0"
    # kode, skenario simulator, versi firmware, kanal, opsi kampanye, hasil yang diharapkan, alasan yang diharapkan
    rangkaian = [
        ("01-normal", "normal", "1.1.0", "rilis", {}, "berhasil", None),
        ("02-hash-salah", "normal", "1.2.0", "rilis", {"kampanye_uji": True, "skenario_uji": "hash_salah"}, "gagal", "hash_tidak_cocok"),
        ("03-putus-unduh", "putus_unduh", "1.2.0", "rilis", {"timeout_unduh_s": 20}, "gagal", "unduh_tidak_lengkap"),
        ("04-gagal-selftest", "gagal_selftest", "1.2.1-failtest", "uji", {"kampanye_uji": True}, "rollback", "self_test_gagal"),
        ("05-gagal-boot", "gagal_boot", "1.2.2-failtest", "uji", {"kampanye_uji": True}, "rollback", "boot_gagal_watchdog"),
        ("06-turun-versi", "normal", "1.0.5", "rilis", {"kampanye_uji": True, "skenario_uji": "turun_versi"}, "gagal", "versi_turun"),
        ("07-potongan-ganda", "normal", "1.2.0", "rilis", {"kampanye_uji": True, "skenario_uji": "potongan_ganda"}, "berhasil", None),
    ]
    if not a.lewati_mandek:
        rangkaian.append(("08-mandek", "putus_unduh", "1.3.0", "rilis", {"timeout_unduh_s": 100}, "gagal", "unduh_tidak_lengkap"))

    fw = fw_awal
    ringkas = []
    for kode, sken, versi, kanal, opsi, harap, alasan_harap in rangkaian:
        fid = firmware(a, versi, kanal)
        sim = subprocess.Popen([sys.executable, os.path.join(DIR, "perangkat_ota_tiruan.py"), "--device", a.device,
                                "--fw", fw, "--skenario", sken, "--sekali"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        time.sleep(2)
        r = api(a, "/api/ota/kampanye", {"firmware_id": fid, "device_ids": [a.device], **opsi})
        if "campaign_id" not in r:
            print(f"{kode}: kampanye ditolak server: {r}")
            sim.kill()
            ringkas.append((kode, "-", "DITOLAK_SERVER", str(r)))
            continue
        cid = r["campaign_id"]
        mandek_terlihat = False
        batas = time.time() + 240
        while time.time() < batas:
            d = api(a, f"/api/ota/kampanye/{cid}")["perangkat"][0]
            mandek_terlihat |= bool(d["mandek"])
            if d["hasil"] != "berjalan" and d["state"] == "IDLE":
                break
            time.sleep(1)
        sim.wait(timeout=30)
        log = api(a, f"/api/ota/kampanye/{cid}/log")
        with open(os.path.join(a.keluar, f"sim_ota_{kode}.log"), "w", encoding="utf-8") as f:
            f.write(f"# SIMULASI (perangkat tiruan {a.device}, synthetic=true) — bukan bukti T-OTA papan 5A\n")
            f.write(f"# skenario simulator={sken}; opsi kampanye={json.dumps(opsi)}; mandek_terdeteksi={mandek_terlihat}\n")
            f.write(log)
        ok = d["hasil"] == harap and (alasan_harap is None or d["alasan"] == alasan_harap)
        if kode == "08-mandek":
            ok = ok and mandek_terlihat
        ringkas.append((kode, cid, "LULUS" if ok else "GAGAL",
                        f"hasil={d['hasil']} alasan={d['alasan']} fw {d['fw_sebelum']}→{d['fw_sesudah']} "
                        f"potongan {d['chunk_diterima']}/{d['chunk_total']} terkirim={d['chunk_terkirim']} putaran={d['putaran_kirim']}"
                        + (f" mandek_terdeteksi={mandek_terlihat}" if kode == "08-mandek" else "")))
        print(ringkas[-1])
        if d["hasil"] == "berhasil":
            fw = d["fw_sesudah"]

    with open(os.path.join(a.keluar, "sim_ota_ringkasan.log"), "w", encoding="utf-8") as f:
        f.write("# ringkasan uji server OTA dengan simulator klien (synthetic)\n")
        for b in ringkas:
            f.write(" | ".join(b) + "\n")
    reg = api(a, "/api/ota/registri.csv")
    with open(os.path.join(a.keluar, "registri_firmware.csv"), "w", encoding="utf-8") as f:
        f.write(reg)
    print(f"{sum(b[2] == 'LULUS' for b in ringkas)}/{len(ringkas)} LULUS")


if __name__ == "__main__":
    main()
