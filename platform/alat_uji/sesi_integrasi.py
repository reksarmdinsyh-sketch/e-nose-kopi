#!/usr/bin/env python3
"""Rekam satu sesi integrasi (I2, I6, ...) dan hitung selisihnya dengan angka.

Selama --durasi detik, skrip berlangganan semua topik perangkat lewat akun
pencatat (hanya baca) dan menyimpan setiap pesan ke rekaman JSONL. Setelah
selesai, jumlah pesan yang TERLIHAT di broker dibandingkan dengan yang
TERSIMPAN di basis data dan yang DITOLAK ke surat mati, per topik. Hasilnya:

  hasil/sesi_<KODE>_<stempel>/rekaman.jsonl   rekaman mentah (bukti)
  hasil/sesi_<KODE>_<stempel>/ringkasan.md    tabel selisih per topik
  kontrak/berita_acara_integrasi_<KODE>_<tanggal>.md   draf berita acara
                                               (angka 5C sudah terisi; 5A mengisi
                                               jumlah pesan yang mereka terbitkan)

Bagian 13.3 panduan: "Jumlah pesan yang dikirim 5A dibandingkan dengan jumlah
baris yang disimpan 5C; selisihnya dijelaskan dengan angka."

Contoh (di VM, setelah `set -a; . ~/.iot5_uji.env; . /etc/iot5/platform.env; set +a`):
  python3 sesi_integrasi.py --kode I2 --durasi 1800 --device g07-b01
"""
import argparse
import base64
import hashlib
import json
import os
import sys
import threading
import time
import urllib.parse
from collections import Counter, defaultdict
from datetime import datetime, timedelta, timezone

import pymysql

from _bersama import argumen_mqtt, klien, ts

DIR = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(DIR, "..", ".."))

TABEL = {  # subtopik -> tabel basis data
    "telemetry/inference": "telemetri_inferensi",
    "telemetry/raw": "telemetri_raw",
    "telemetry/health": "telemetri_health",
    "event/alarm": "kejadian_alarm",
    "state/online": "kejadian_online",
    "ota/status": "ota_status_log",
    "ota/ack": "ota_ack_log",
}
QOS = {"telemetry/raw": 0}


def sambung_db(url):
    u = urllib.parse.urlparse(url)
    db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                         password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"), autocommit=True)
    with db.cursor() as k:
        k.execute("SET time_zone = '+00:00'")
    return db


def main():
    p = argumen_mqtt(argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter))
    p.add_argument("--kode", required=True, help="kode sesi, mis. I2 atau I6")
    p.add_argument("--durasi", type=float, default=1800, help="detik (I2: minimal 1800)")
    p.add_argument("--device", default="g07-b01")
    p.add_argument("--pencatat-user", default=os.environ.get("PENCATAT_USER", "iot5-pencatat"))
    p.add_argument("--pencatat-pass", default=os.environ.get("PENCATAT_PASS"))
    p.add_argument("--db", default=os.environ.get("DATABASE_URL"))
    p.add_argument("--jeda-akhir", type=float, default=5, help="detik menunggu platform setelah rekaman ditutup")
    a = p.parse_args()
    if not a.db:
        p.error("DATABASE_URL belum diatur")
    a.user, a.password = a.pencatat_user, a.pencatat_pass

    stempel = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    folder = os.path.join(REPO, "hasil", f"sesi_{a.kode}_{stempel}")
    os.makedirs(folder, exist_ok=True)
    rek = open(os.path.join(folder, "rekaman.jsonl"), "w", encoding="utf-8")
    filter_ = f"iot5/{a.tenant}/{a.device}/#"

    terlihat = Counter()
    retained = Counter()  # salinan retained yang dikirim broker saat berlangganan: bukan pesan baru
    msgid = defaultdict(Counter)
    sambung = {"n": 0, "putus": 0}

    def on_connect(c, _u, _f, rc, _p):
        sambung["n"] += 1
        c.subscribe(filter_, qos=1)
        print(f"[{ts()}] pencatat tersambung (rc={rc}); merekam {filter_}", file=sys.stderr)

    def on_disconnect(*_):
        sambung["putus"] += 1

    def on_message(_c, _u, m):
        sub = "/".join(m.topic.split("/")[3:5])
        if m.retain:
            retained[sub] += 1
        else:
            terlihat[sub] += 1
        try:
            isi = m.payload.decode("utf-8")
            enc = "utf8"
            mid = json.loads(isi).get("msg_id")
        except Exception:
            isi, enc, mid = base64.b64encode(m.payload).decode(), "base64", None
        if mid and not m.retain:
            msgid[sub][mid] += 1
        rek.write(json.dumps({"ts_terima": ts(), "topik": m.topic, "qos": m.qos, "retain": bool(m.retain),
                              "ukuran_byte": len(m.payload), "enc": enc, "muatan": isi}, ensure_ascii=False) + "\n")

    siap = threading.Event()
    jendela = {}

    def on_subscribe(cl, ud, mid, rc, props=None):
        # jendela DB dimulai saat langganan aktif, agar pesan sebelum itu tidak terhitung di DB saja
        jendela.setdefault("mulai", datetime.now(timezone.utc).replace(tzinfo=None))
        siap.set()

    c = klien(a, f"pencatat-{a.kode}-{stempel}", clean=True)
    c.on_connect, c.on_disconnect, c.on_message, c.on_subscribe = on_connect, on_disconnect, on_message, on_subscribe
    c.reconnect_delay_set(1, 5)
    c.connect(a.host, a.port, 30)
    c.loop_start()
    if not siap.wait(20):
        sys.exit("gagal berlangganan ke broker dalam 20 s (cek akun pencatat / ACL)")
    t_mulai = jendela["mulai"]
    try:
        akhir = time.time() + a.durasi
        while time.time() < akhir:
            sisa = int(akhir - time.time())
            print(f"\r  merekam… sisa {sisa // 60:02d}:{sisa % 60:02d}, pesan terlihat {sum(terlihat.values())}   ",
                  end="", file=sys.stderr)
            time.sleep(1)
    except KeyboardInterrupt:
        print("\n  dihentikan manual", file=sys.stderr)
    t_selesai = datetime.now(timezone.utc).replace(tzinfo=None)
    c.loop_stop()
    c.disconnect()
    rek.close()
    print(file=sys.stderr)
    try:  # Ctrl+C di sini tidak boleh membuang rekaman: ringkasan tetap ditulis
        print(f"  menunggu platform {a.jeda_akhir:g} s, lalu menulis ringkasan…", file=sys.stderr)
        time.sleep(a.jeda_akhir)
    except KeyboardInterrupt:
        print("  (jeda dilewati)", file=sys.stderr)

    # Bandingkan dengan basis data: baris yang DITERIMA platform selama jendela rekaman.
    db = sambung_db(a.db)
    batas_atas = t_selesai + timedelta(seconds=a.jeda_akhir)
    baris = []
    with db.cursor() as k:
        for sub, tabel in TABEL.items():
            k.execute(f"SELECT COUNT(*), CAST(COALESCE(SUM(synthetic),0) AS SIGNED) FROM {tabel} "
                      "WHERE device_id=%s AND ts_terima >= %s AND ts_terima < %s", (a.device, t_mulai, batas_atas))
            simpan, sintetis = k.fetchone()
            topik = f"iot5/{a.tenant}/{a.device}/{sub}"
            k.execute("SELECT alasan, COUNT(*) FROM surat_mati WHERE topik=%s AND ts_terima >= %s AND ts_terima < %s "
                      "GROUP BY alasan", (topik, t_mulai, batas_atas))
            tolak = dict(k.fetchall())
            lihat = terlihat.get(sub, 0)
            unik = len(msgid.get(sub, {}))
            ganda = sum(n - 1 for n in msgid.get(sub, {}).values() if n > 1)
            baris.append((sub, QOS.get(sub, 1), lihat, unik, ganda, simpan, sum(tolak.values()), tolak, sintetis))
        k.execute("SELECT status_online, fw_version FROM perangkat WHERE device_id=%s", (a.device,))
        keadaan = k.fetchone()
    lain = {s: n for s, n in terlihat.items() if s not in TABEL}

    durasi = (t_selesai - t_mulai).total_seconds()
    h = hashlib.sha256(open(os.path.join(folder, "rekaman.jsonl"), "rb").read()).hexdigest()
    md = [f"# Sesi integrasi {a.kode} — {a.device}",
          "",
          f"- Jendela rekaman (UTC): {t_mulai:%Y-%m-%dT%H:%M:%S}Z – {t_selesai:%Y-%m-%dT%H:%M:%S}Z ({durasi / 60:.1f} menit)",
          f"- Rekaman mentah: `rekaman.jsonl` (SHA-256 `{h}`)",
          f"- Pencatat tersambung {sambung['n']} kali, terputus {sambung['putus']} kali",
          f"- Keadaan perangkat di platform saat selesai: {keadaan[0] if keadaan else '?'}, firmware {keadaan[1] if keadaan else '?'}",
          "",
          "| Topik | QoS | Terlihat di broker | msg_id unik | Ulangan msg_id | Tersimpan di DB | Ditolak (surat mati) | Selisih* |",
          "|---|---|---|---|---|---|---|---|"]
    for sub, q, lihat, unik, ganda, simpan, tolak, rinci, _ in baris:
        selisih = lihat - ganda - simpan - tolak
        rt = ", ".join(f"{k}: {v}" for k, v in sorted(rinci.items())) or "0"
        md.append(f"| `{sub}` | {q} | {lihat} | {unik} | {ganda} | {simpan} | {tolak} ({rt}) | {selisih} |")
    md += ["",
           "*Selisih = terlihat − ulangan msg_id − tersimpan − ditolak. Nilai 0 berarti setiap pesan yang tiba di broker",
           "tercatat tepat satu kali (disimpan atau ditolak beralasan). Nilai positif: pesan tiba di broker tetapi tidak",
           "tercatat (mis. platform sempat putus); nilai negatif: platform menerima pesan di luar jendela rekaman.",
           "",
           "Pesan `telemetry/raw` memakai QoS 0: pesan yang hilang antara papan dan broker tidak terlihat oleh",
           "pencatat maupun platform. Selisih itu hanya terlihat dengan membandingkan jumlah yang DITERBITKAN 5A",
           "(diisi di berita acara).",
           ""]
    if retained:
        md.append("Salinan *retained* yang diterima pencatat saat berlangganan (terbit sebelum jendela, tidak dihitung): " +
                  ", ".join(f"`{s}` {n}" for s, n in sorted(retained.items())))
    if lain:
        md.append("Topik lain yang terlihat (terbitan server OTA, tidak dibandingkan): " +
                  ", ".join(f"`{s}` {n}" for s, n in sorted(lain.items())))
    if any(b[8] for b in baris):
        md.append(f"\n**Peringatan:** {sum(b[8] for b in baris)} baris bertanda `synthetic` ikut tersimpan dalam jendela ini.")
    teks = "\n".join(md) + "\n"
    open(os.path.join(folder, "ringkasan.md"), "w", encoding="utf-8").write(teks)
    print(teks)

    # Draf berita acara dari templat.
    tpl = open(os.path.join(REPO, "kontrak", "berita_acara_integrasi_TEMPLAT.md"), encoding="utf-8").read()
    rel = os.path.relpath(folder, REPO)
    isi_5c = "; ".join(f"{b[0]}: {b[5]} tersimpan, {b[6]} ditolak" for b in baris if b[2] or b[5] or b[6])
    tpl = (tpl.replace("[I1–I6]", a.kode).replace("[ISI TANGGAL]", f"{t_mulai:%Y-%m-%d}")
           .replace("| Tanggal, waktu (UTC) | |", f"| Tanggal, waktu (UTC) | {t_mulai:%Y-%m-%d %H:%M}–{t_selesai:%H:%M} UTC |")
           .replace("| `device_id` yang dipakai | |", f"| `device_id` yang dipakai | `{a.device}` |")
           .replace("| Jumlah baris tersimpan menurut 5C (per tabel) | |", f"| Jumlah baris tersimpan menurut 5C (per tabel) | {isi_5c or '0'} |")
           .replace("| Rekaman mentah | `hasil/rekaman_I<n>.jsonl` (pelanggan_pencatat.py) |",
                    f"| Rekaman mentah | `{rel}/rekaman.jsonl` + `{rel}/ringkasan.md` |"))
    ba = os.path.join(REPO, "kontrak", f"berita_acara_integrasi_{a.kode}_{t_mulai:%Y%m%d}.md")
    if not os.path.exists(ba):
        open(ba, "w", encoding="utf-8").write(tpl)
        print(f"draf berita acara: {os.path.relpath(ba, REPO)}", file=sys.stderr)
    print(f"bukti: {rel}/", file=sys.stderr)


if __name__ == "__main__":
    main()
