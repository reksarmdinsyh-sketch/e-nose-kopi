#!/usr/bin/env python3
"""Jalankan satu kampanye OTA ke papan SUNGGUHAN dan simpan buktinya.

Satu perintah untuk T-OTA-01..07 / uji I3 dan I4:
  1. unggah biner ke registri (bila versi sudah ada: sha256 berkas WAJIB sama, kalau tidak berhenti),
  2. buat kampanye untuk perangkat,
  3. pantau sampai perangkat selesai (CONFIRMED / FAILED / ROLLED_BACK / IDLE)
     atau batas waktu habis,
  4. simpan riwayat ota/status ke hasil/ota_status_<LABEL>.log dan
     registri ke hasil/registri_firmware.csv.

Contoh (di VM, setelah `set -a; . /etc/iot5/platform.env; set +a`):
  # T-OTA-01: pembaruan berhasil
  python3 kampanye_ota.py --label T-OTA-01 --berkas ~/fw/firmware-1.1.0.bin --versi 1.1.0
  # T-OTA-02: hash salah (biner sudah ada di registri)
  python3 kampanye_ota.py --label T-OTA-02 --versi 1.2.0 --berkas ~/fw/firmware-1.2.0.bin --uji hash_salah
  # T-OTA-04/05: varian -failtest (kanal uji)
  python3 kampanye_ota.py --label T-OTA-04 --versi 1.2.1-failtest --berkas ~/fw/failtest.bin --kanal uji
  # T-OTA-06: turun versi
  python3 kampanye_ota.py --label T-OTA-06 --versi 0.1.0 --berkas ~/fw/firmware-0.1.0.bin --uji turun_versi
  # T-OTA-07: potongan ganda & acak
  python3 kampanye_ota.py --label T-OTA-07 --versi 1.3.0 --berkas ~/fw/firmware-1.3.0.bin --uji potongan_ganda
"""
import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.request
import uuid

DIR = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(DIR, "..", ".."))


class Api:
    def __init__(self, dasar, token):
        self.dasar, self.token = dasar.rstrip("/"), token

    def __call__(self, jalur, data=None, mentah=None, jenis=None):
        kepala = {"Authorization": f"Bearer {self.token}"}
        if data is not None:
            mentah, jenis = json.dumps(data).encode(), "application/json"
        if jenis:
            kepala["Content-Type"] = jenis
        req = urllib.request.Request(self.dasar + jalur, data=mentah, headers=kepala,
                                     method="POST" if mentah is not None else "GET")
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                isi = r.read().decode()
                return json.loads(isi) if "json" in (r.headers.get("content-type") or "") else isi
        except urllib.error.HTTPError as e:
            sys.exit(f"!! {jalur}: HTTP {e.code}: {e.read().decode()[:400]}")


def unggah(api, berkas, versi, kanal, catatan):
    data = open(berkas, "rb").read()
    b = uuid.uuid4().hex
    bag = [f'--{b}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode()
           for k, v in (("fw_version", versi), ("kanal", kanal), ("catatan", catatan))]
    bag.append(f'--{b}\r\nContent-Disposition: form-data; name="berkas"; filename="{os.path.basename(berkas)}"\r\n'
               f"Content-Type: application/octet-stream\r\n\r\n".encode() + data + b"\r\n")
    bag.append(f"--{b}--\r\n".encode())
    return api("/api/firmware", mentah=b"".join(bag), jenis=f"multipart/form-data; boundary={b}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--label", required=True, help="nama bukti, mis. T-OTA-01")
    p.add_argument("--versi", required=True)
    p.add_argument("--berkas", help="biner .bin (wajib bila versi belum ada di registri)")
    p.add_argument("--kanal", choices=["rilis", "uji"], default="rilis")
    p.add_argument("--catatan", default="")
    p.add_argument("--device", default="g07-b01")
    p.add_argument("--uji", choices=["hash_salah", "potongan_ganda", "turun_versi"], help="skenario uji server")
    p.add_argument("--allow-downgrade", action="store_true")
    p.add_argument("--timeout-unduh", type=int)
    p.add_argument("--timeout-self-test", type=int)
    p.add_argument("--tunggu", type=int, default=900, help="batas pemantauan (detik)")
    p.add_argument("--putus-setelah", type=int, metavar="N",
                   help="T-OTA-03: hentikan pengiriman potongan setelah N potongan diakui (kampanye dibatalkan "
                        "di server), lalu tunggu perangkat FAILED unduh_tidak_lengkap karena timeout_unduh_s")
    p.add_argument("--api", default=os.environ.get("API_URL", "http://127.0.0.1:8081"))
    p.add_argument("--token", default=os.environ.get("ADMIN_TOKEN"))
    a = p.parse_args()
    if not a.token:
        p.error("ADMIN_TOKEN belum diatur")
    api = Api(a.api, a.token)

    reg = {f["fw_version"]: f for f in api("/api/firmware")}
    if a.versi not in reg:
        if not a.berkas:
            p.error(f"versi {a.versi} belum ada di registri; berikan --berkas")
        r = unggah(api, os.path.expanduser(a.berkas), a.versi, a.kanal, a.catatan or f"uji {a.label}")
        print(f"registri: {r['fw_version']} {r['ukuran_byte']} byte sha256 {r['sha256']}")
        reg = {f["fw_version"]: f for f in api("/api/firmware")}
    fw = reg[a.versi]
    if a.berkas:  # versi sudah ada: berkas yang diserahkan HARUS biner yang sama
        import hashlib
        sha = hashlib.sha256(open(os.path.expanduser(a.berkas), "rb").read()).hexdigest()
        if sha != fw["sha256"]:
            sys.exit(f"!! versi {a.versi} di registri adalah biner LAIN (sha256 {fw['sha256'][:16]}…, "
                     f"{fw['ukuran_byte']} byte, catatan: {fw.get('catatan_perubahan') or '-'}),\n"
                     f"   sedangkan {a.berkas} ber-sha256 {sha[:16]}…. Kampanye TIDAK dibuat.\n"
                     f"   Bila entri registri itu tiruan simulator: python3 platform/alat_uji/pensiunkan_firmware_tiruan.py")
        print(f"registri: {a.versi} sudah ada, sha256 cocok dengan {os.path.basename(a.berkas)}")

    perangkat = {d["device_id"]: d for d in api("/api/perangkat")}
    d = perangkat.get(a.device)
    if not d:
        sys.exit(f"!! perangkat {a.device} belum terdaftar")
    print(f"perangkat {a.device}: {d['status_online']}, firmware {d['fw_version']}")
    if d["status_online"] != "online":
        print("   PERINGATAN: perangkat tidak daring; manifes tetap terbit tetapi perangkat mungkin tidak menerimanya")

    minta = {"firmware_id": fw["id"], "device_ids": [a.device], "allow_downgrade": a.allow_downgrade,
             "kampanye_uji": bool(a.uji) or fw["kanal"] == "uji"}
    if a.uji:
        minta["skenario_uji"] = a.uji
    if a.timeout_unduh:
        minta["timeout_unduh_s"] = a.timeout_unduh
    if a.timeout_self_test:
        minta["timeout_self_test_s"] = a.timeout_self_test
    cid = api("/api/ota/kampanye", data=minta)["campaign_id"]
    print(f"kampanye {cid}: {a.versi} → {a.device}" + (f" [uji: {a.uji}]" if a.uji else ""))
    # Nilai manifes vs kontrak OTA v1.0 §11 (platform.env lama bisa menimpa nilai bawaan)
    k = api(f"/api/ota/kampanye/{cid}")["kampanye"]
    print(f"manifes: chunk {k.get('chunk_size_byte')} B, timeout unduh {k.get('timeout_unduh_s')} s, "
          f"self-test {k.get('timeout_self_test_s')} s")
    for medan, nilai in (("chunk_size_byte", 2048), ("timeout_unduh_s", 300), ("timeout_self_test_s", 90)):
        if k.get(medan) is not None and int(k[medan]) != nilai and not (a.timeout_unduh or a.timeout_self_test):
            print(f"   PERINGATAN: {medan} = {k[medan]}, kontrak OTA v1.0 = {nilai} "
                  f"(periksa /etc/iot5/platform.env: OTA_{medan.upper()})")

    mulai, terakhir, selesai_pada = time.time(), None, None
    putus_pada, pernah_failed = None, False
    batas_putus = int(k.get("timeout_unduh_s") or 300) + 120
    while time.time() - mulai < a.tunggu:
        r = api(f"/api/ota/kampanye/{cid}")["perangkat"][0]
        if a.putus_setelah and putus_pada is None and r["chunk_diterima"] >= a.putus_setelah:
            api(f"/api/ota/kampanye/{cid}/batal", data={})
            putus_pada = time.time()
            print(f"  [{int(putus_pada - mulai):4d}s] PUTUS: server berhenti mengirim setelah {r['chunk_diterima']} potongan; "
                  f"menunggu perangkat FAILED (unduh_tidak_lengkap) dalam ≤ {k.get('timeout_unduh_s')} s")
        if putus_pada is not None:
            pernah_failed = pernah_failed or r["state"] == "FAILED"
            if r["state"] != (terakhir or (None,))[0]:
                print(f"  [{int(time.time() - mulai):4d}s] {r['state']:<13} {r['chunk_diterima']}/{r['chunk_total']} "
                      f"alasan={r['alasan'] or '-'}")
                terakhir = (r["state"],)
            if (pernah_failed and r["state"] == "IDLE") or time.time() - putus_pada > batas_putus:
                break
            time.sleep(2)
            continue
        jejak = (r["state"], r["chunk_diterima"], r["hasil"], r["mandek"])
        if jejak != terakhir:
            print(f"  [{int(time.time() - mulai):4d}s] {r['state']:<13} {r['chunk_diterima']}/{r['chunk_total']} "
                  f"hasil={r['hasil']} alasan={r['alasan'] or '-'}" + ("  MANDEK" if r["mandek"] else ""))
            terakhir = jejak
        if r["hasil"] != "berjalan":
            selesai_pada = selesai_pada or time.time()
            # beri waktu status penutup (CONFIRMED rollback_selesai / IDLE) masuk
            if r["state"] in ("IDLE", "CONFIRMED") or time.time() - selesai_pada > 60:
                break
        time.sleep(2)

    log = api(f"/api/ota/kampanye/{cid}/log")
    os.makedirs(os.path.join(REPO, "hasil"), exist_ok=True)
    jalur = os.path.join(REPO, "hasil", f"ota_status_{a.label}.log")
    with open(jalur, "w", encoding="utf-8") as f:
        f.write(f"# {a.label} — kampanye {cid}, firmware {a.versi} (kanal {fw['kanal']}, sha256 {fw['sha256']}), "
                f"perangkat {a.device}\n# skenario uji server: {a.uji or '-'}\n"
                f"# hasil akhir: {r['hasil']}, alasan: {r['alasan'] or '-'}, fw {r['fw_sebelum']} -> {r['fw_sesudah']}, "
                f"potongan {r['chunk_diterima']}/{r['chunk_total']}, terkirim {r['chunk_terkirim']}, putaran {r['putaran_kirim']}, "
                f"pernah mandek: {bool(r['mandek'])}\n")
        f.write(log)
    with open(os.path.join(REPO, "hasil", "registri_firmware.csv"), "w", encoding="utf-8") as f:
        f.write(api("/api/ota/registri.csv"))
    print(f"\nhasil: {r['hasil']} ({r['alasan'] or '-'}); bukti: hasil/ota_status_{a.label}.log, hasil/registri_firmware.csv")


if __name__ == "__main__":
    main()
