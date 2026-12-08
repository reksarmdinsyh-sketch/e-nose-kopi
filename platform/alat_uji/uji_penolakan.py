#!/usr/bin/env python3
"""Uji penolakan dan penyuntikan (T-ING-01..05, T-SEC-01, T-SEC-02).

Menerbitkan muatan yang SENGAJA salah, lalu memeriksa lewat REST platform
bahwa setiap muatan tercatat di surat mati dengan alasan yang benar. Muatan
berisi karakter khusus LaTeX dan pola perintah shell juga diterbitkan; muatan
itu sah menurut skema (teks bebas `pesan` alarm) sehingga harus DITERIMA,
disimpan apa adanya, dan hanya versi bersihnya yang ditampilkan/dilaporkan.

Hasil ditulis ke berkas log (bawaan: ../hasil/uji_penolakan.log).

Contoh:
  python3 alat_uji/uji_penolakan.py --api http://127.0.0.1:8080 --device t01-b01
"""
import argparse
import json
import time
import urllib.request

from _bersama import Pengenal, argumen_mqtt, inti, kirim, klien, topik, ts

LATEX = r"\input{/etc/passwd} \write18{id} & % $ # _ { } ~ ^ \\"
SHELL = "$(touch /tmp/iot5_pwned) `touch /tmp/iot5_pwned2` ; rm -rf / | cat /etc/shadow"


def main():
    p = argumen_mqtt(argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter))
    p.add_argument("--api", default="http://127.0.0.1:8080")
    p.add_argument("--device", default="t01-b01")
    p.add_argument("--keluar", default="../hasil/uji_penolakan.log")
    a = p.parse_args()

    dev, tn = a.device, a.tenant
    gen = Pengenal(dev)
    t0 = time.time()
    tag = f"UJI{int(t0)}"

    def sah(**tambah):
        m = inti(dev, gen.baru(tag + "-"), "1.0.0", "replay", t0)
        m.update({"model_id": "TIRUAN-v1", "model_sha256": "0" * 64, "tugas": "klasifikasi", "label": "etanol",
                  "label_idx": 0, "skor": [0.9, 0.1], "nilai": None, "nilai_satuan": None,
                  "latensi_inferensi_us": 1000, "sumber_cuplikan": tag})
        m.update(tambah)
        return m

    T_INF = topik(tn, dev, "telemetry", "inference")
    hilang = sah()
    del hilang["msg_id"]
    besar = sah()
    besar["sumber_cuplikan"] = tag
    besar["pad"] = "x" * 5000

    kasus = [
        # kode, keterangan, topik, muatan, harapan
        ("T-ING-01", "bukan JSON", T_INF, f'{{"{tag}": bukan json'.encode(), "json_tidak_sah"),
        ("T-ING-02", "versi skema tidak dikenal", T_INF, sah(schema_version="9.9"), "versi_tidak_dikenal"),
        ("T-ING-03", "medan wajib hilang (msg_id)", T_INF, hilang, "medan_hilang"),
        ("T-ING-04", "device_id muatan ≠ topik", T_INF, sah(device_id="zz-palsu"), "id_tidak_cocok"),
        ("T-ING-05", "muatan > 4096 byte", T_INF, besar, "terlalu_besar"),
        ("tambahan", "tipe salah (uptime_ms string)", T_INF, sah(uptime_ms="sepuluh"), "tipe_salah"),
        ("tambahan", "mode di luar enum", T_INF, sah(mode="simulasi"), "nilai_tidak_diizinkan"),
        ("tambahan", "topik di luar kontrak", topik(tn, dev, "telemetry", "lain"), sah(), "topik_tidak_dikenal"),
        ("tambahan", "perangkat tidak terdaftar", topik(tn, "zz-asing", "telemetry", "inference"),
         sah(device_id="zz-asing"), "perangkat_tidak_terdaftar"),
        ("T-SEC-01", "label berisi perintah LaTeX", T_INF, sah(label="etanol\\input{x}"), "nilai_tidak_diizinkan"),
    ]

    with urllib.request.urlopen(f"{a.api}/api/surat-mati?batas=1") as r:
        awal = json.load(r)
    id_awal = awal[0]["id"] if awal else 0

    c = klien(a, f"uji-penolakan-{int(t0)}")
    c.connect(a.host, a.port, 15)
    c.loop_start()
    for _, _, t, m, _ in kasus:
        kirim(c, t, m).wait_for_publish(5)

    # Muatan sah yang membawa teks berbahaya di medan bebas (pesan alarm).
    alarm = []
    for kode_uji, isi in (("T-SEC-01", LATEX), ("T-SEC-02", SHELL)):
        m = inti(dev, gen.baru(tag + "-"), "1.0.0", "replay", t0)
        m.update({"jenis": "ambang_gas", "tingkat": "info", "nilai_pemicu": 1.0, "ambang": 0.5,
                  "pesan": f"{tag}-{kode_uji} {isi}"[:160]})
        kirim(c, topik(tn, dev, "event", "alarm"), m).wait_for_publish(5)
        alarm.append((kode_uji, m["msg_id"], isi))
    c.loop_stop()
    c.disconnect()
    time.sleep(2)

    with urllib.request.urlopen(f"{a.api}/api/surat-mati?batas=200") as r:
        sm = json.load(r)
    with urllib.request.urlopen(f"{a.api}/api/alarm?batas=200") as r:
        al = json.load(r)["baris"]

    baris = [f"# uji penolakan & penyuntikan — {ts()} — penanda {tag}", f"# api {a.api}, perangkat {dev}", ""]
    lulus = 0
    # Satu klien QoS 1 → broker dan platform memproses berurutan; baris surat
    # mati baru dicocokkan satu per satu dengan urutan kasus.
    baru = sorted((s for s in sm if s["id"] > id_awal), key=lambda s: s["id"])
    for i, (kode_uji, ket, t, m, harap) in enumerate(kasus):
        s = baru[i] if i < len(baru) else None
        ok = s is not None and s["alasan"] == harap and s["topik"] == t
        lulus += ok
        baris.append(f"{kode_uji:9} {'LULUS' if ok else 'GAGAL':5} {ket:34} harapan={harap:26} "
                     f"dapat={s['alasan'] if s else '-':26} surat_mati.id={s['id'] if s else '-'} rincian={s['rincian'] if s else ''}")

    for kode_uji, msg_id, isi in alarm:
        rec = next((x for x in al if x.get("pesan", "").startswith(f"{tag}-{kode_uji}")), None)
        tampil = rec["pesan"] if rec else None
        bahaya = [ch for ch in "\\{}$`&#^~<>" if tampil and ch in tampil]
        ok = rec is not None and not bahaya
        lulus += ok
        baris.append(f"{kode_uji:9} {'LULUS' if ok else 'GAGAL':5} {'teks berbahaya di pesan alarm':34} diterima={rec is not None} "
                     f"karakter_khusus_di_dasbor={''.join(bahaya) or 'tidak ada'} tampil={tampil!r}")

    total = len(kasus) + len(alarm)
    baris += ["", f"# ringkasan: {lulus}/{total} LULUS",
              "# T-SEC-01/02 tahap kedua (pembangkitan PDF tidak rusak & tidak ada perintah dieksekusi)",
              "# diperiksa oleh laporan_otomatis/jalankan.sh — lihat log pembangkitan."]
    teks = "\n".join(baris) + "\n"
    print(teks)
    if a.keluar:
        with open(a.keluar, "w", encoding="utf-8") as f:
            f.write(teks)


if __name__ == "__main__":
    main()
