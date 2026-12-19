#!/usr/bin/env python3
"""Analisis uji ketahanan I6: untuk setiap gangguan, apa yang terjadi, berapa
lama pemulihan, dan data apa yang hilang (Gambar 13.1 panduan).

Sumbernya basis data platform saja, sehingga gangguan yang mematikan broker
dan konsol (Restart Railway) tetap terhitung. MySQL berjalan di layanan
terpisah dan tidak ikut mati.

Cara kerja:
  * msg_id papan berbentuk {device}-{nomor boot 6 digit}-{urutan 9 digit}. Satu
    penghitung urutan dipakai bersama semua topik (dibuktikan pada I2). Nomor
    yang tidak pernah tersimpan berarti pesan yang hilang.
  * Celah penerimaan = selang antara dua pesan berurutan (menurut ts_terima)
    yang lebih panjang dari --jeda detik. Setiap celah dilaporkan beserta nomor
    urut di kedua sisinya, nomor yang hilang, pergantian nomor boot (papan
    restart), pesan yang dikirim ulang dari antrean papan, dan kejadian
    state/online di sekitarnya.

Contoh (Console Railway, setelah `set -a; . /app/alat.env; set +a`):
  python3 platform/alat_uji/analisis_gangguan.py --dari 2026-12-18T13:00:00Z --sampai 2026-12-18T13:40:00Z
"""
import argparse
import os
import re
import sys
import urllib.parse
from collections import defaultdict
from datetime import datetime, timedelta, timezone

import pymysql

DIR = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(DIR, "..", ".."))

# tabel -> (topik, punya ts_perangkat/uptime?)
TABEL = {
    "telemetri_inferensi": ("telemetry/inference", True),
    "telemetri_raw": ("telemetry/raw", True),
    "telemetri_health": ("telemetry/health", True),
    "kejadian_alarm": ("event/alarm", True),
    "kejadian_online": ("state/online", True),
    "ota_status_log": ("ota/status", True),
    "ota_ack_log": ("ota/ack", False),
}


def waktu(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).astimezone(timezone.utc).replace(tzinfo=None)


def sambung_db(url):
    u = urllib.parse.urlparse(url)
    db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                         password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"), autocommit=True)
    with db.cursor() as k:
        k.execute("SET time_zone = '+00:00'")
    return db


def rentang(nomor):
    """[3,4,5,9] -> '3–5, 9'"""
    if not nomor:
        return "–"
    hasil, awal, akhir = [], nomor[0], nomor[0]
    for n in nomor[1:]:
        if n == akhir + 1:
            akhir = n
            continue
        hasil.append(f"{awal}" if awal == akhir else f"{awal}–{akhir}")
        awal = akhir = n
    hasil.append(f"{awal}" if awal == akhir else f"{awal}–{akhir}")
    return ", ".join(hasil)


def jam(t):
    return f"{t:%H:%M:%S}.{t.microsecond // 1000:03d}" if t else "–"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--dari", required=True, help="awal jendela UTC, mis. 2026-12-18T13:00:00Z")
    p.add_argument("--sampai", required=True, help="akhir jendela UTC")
    p.add_argument("--device", default="g07-b01")
    p.add_argument("--jeda", type=float, default=5.0, help="celah penerimaan minimum yang dilaporkan (detik)")
    p.add_argument("--db", default=os.environ.get("DATABASE_URL") or os.environ.get("MYSQL_URL"))
    p.add_argument("--kode", default="I6", help="awalan nama berkas keluaran")
    a = p.parse_args()
    if not a.db:
        sys.exit("DATABASE_URL belum diatur (jalankan: set -a; . /app/alat.env; set +a)")
    t0, t1 = waktu(a.dari), waktu(a.sampai)
    pola = re.compile(rf"^{re.escape(a.device)}-(\d{{6}})-(\d{{9}})$")

    db = sambung_db(a.db)
    baris = []  # (ts_terima, boot, urut, topik, ts_perangkat, ts_sync, uptime_ms, msg_id, ekstra)
    bukan_pola = 0
    with db.cursor() as k:
        for tabel, (topik, lengkap) in TABEL.items():
            kolom = "msg_id, ts_terima, " + ("ts_perangkat, ts_sync, uptime_ms" if lengkap else "NULL, NULL, NULL")
            if tabel == "kejadian_online":
                kolom += ", CONCAT(status, '/', alasan)"
            elif tabel == "ota_status_log":
                kolom += ", state"
            else:
                kolom += ", NULL"
            k.execute(f"SELECT {kolom} FROM {tabel} WHERE device_id=%s AND ts_terima >= %s AND ts_terima < %s",
                      (a.device, t0, t1))
            for mid, tt, tp, sync, up, ekstra in k.fetchall():
                m = pola.match(mid)
                if not m:
                    bukan_pola += 1
                    continue
                baris.append((tt, int(m.group(1)), int(m.group(2)), topik, tp, sync, up, mid, ekstra))
        k.execute("SELECT alasan, COUNT(*) FROM surat_mati WHERE device_id=%s AND ts_terima >= %s AND ts_terima < %s "
                  "GROUP BY alasan", (a.device, t0, t1))
        tolak = dict(k.fetchall())
    if not baris:
        sys.exit("tidak ada pesan perangkat ini di jendela tersebut")
    baris.sort(key=lambda b: b[0])

    md = [f"# Analisis gangguan {a.kode} — {a.device}", "",
          f"- Jendela (UTC): {t0:%Y-%m-%dT%H:%M:%S}Z – {t1:%Y-%m-%dT%H:%M:%S}Z",
          f"- Pesan tersimpan: {len(baris)}; ditolak ke surat mati: {sum(tolak.values())}"
          + (f" ({', '.join(f'{k} {v}' for k, v in tolak.items())})" if tolak else ""),
          f"- Celah penerimaan dilaporkan bila > {a.jeda:g} s"]
    if bukan_pola:
        md.append(f"- {bukan_pola} pesan dengan msg_id di luar pola papan tidak dihitung")

    # Pesan wasiat (LWT) diterbitkan BROKER saat papan terputus; isinya (termasuk
    # msg_id) sudah dibuat papan ketika tersambung. Nomornya dihitung "ada",
    # tetapi waktunya tidak dipakai untuk menentukan celah penerimaan.
    def wasiat(b):
        return b[3] == "state/online" and (b[8] or "").endswith("/will")
    papan = [b for b in baris if not wasiat(b)]

    # --- per nomor boot: nomor urut yang hilang
    ada_per_boot, rentang_boot = defaultdict(set), {}
    for b in baris:
        ada_per_boot[b[1]].add(b[2])
    per_boot = defaultdict(list)
    for b in papan:
        per_boot[b[1]].append(b)
    md += ["", "## Kelengkapan nomor urut per boot", "",
           "| Boot | Pesan pertama (UTC) | Pesan terakhir (UTC) | Urutan | Tersimpan | Nomor hilang | Rentang nomor hilang |",
           "|---|---|---|---|---|---|---|"]
    hilang_per_boot = {}
    for boot in sorted(per_boot, key=lambda x: per_boot[x][0][0]):
        bs = per_boot[boot]
        urut = sorted(b[2] for b in bs)
        lo, hi = urut[0], urut[-1]
        ada = ada_per_boot[boot]
        hilang = [n for n in range(lo, hi + 1) if n not in ada]
        hilang_per_boot[boot] = set(hilang)
        md.append(f"| `{boot:06d}` | {jam(bs[0][0])} | {jam(bs[-1][0])} | {lo}–{hi} | "
                  f"{sum(1 for n in ada if lo <= n <= hi)} | {len(hilang)} | {rentang(hilang)} |")

    # --- kejadian state/online
    online = [b for b in baris if b[3] == "state/online"]
    md += ["", "## Kejadian `state/online`", ""]
    if online:
        md += ["| ts_terima (UTC) | Status/alasan | Boot | Urutan | uptime (s) |", "|---|---|---|---|---|"]
        for b in online:
            up = f"{b[6] / 1000:.1f}" if b[6] is not None else "–"
            md.append(f"| {jam(b[0])} | {b[8]} | `{b[1]:06d}` | {b[2]} | {up} |")
    else:
        md.append("Tidak ada.")

    # --- celah penerimaan (hanya pesan terbitan papan)
    gangguan = []
    for x, y in zip(papan, papan[1:]):
        d = (y[0] - x[0]).total_seconds()
        if d <= a.jeda:
            continue
        g = {"x": x, "y": y, "d": d, "restart": x[1] != y[1]}
        if g["restart"]:
            g["hilang"] = None
        else:
            # Pesan antrean bisa tiba lebih dulu dengan nomor lebih kecil; batas atas
            # diambil dari nomor terbesar yang tiba dalam 30 s setelah celah.
            sesudah = [b[2] for b in papan if b[1] == y[1] and y[0] <= b[0] <= y[0] + timedelta(seconds=30)]
            lo, hi = x[2], max(sesudah + [y[2]])
            g["hilang"] = sorted(n for n in hilang_per_boot.get(x[1], ()) if lo < n < hi)
        g["antre"] = [b for b in papan if b[0] >= y[0] and b[1] == y[1] and b[4] is not None and b[5]
                      and x[0] - timedelta(seconds=a.jeda) <= b[4] < y[0] - timedelta(seconds=a.jeda)]
        g["online"] = [b for b in online if x[0] - timedelta(seconds=120) <= b[0] <= y[0] + timedelta(seconds=120)]
        gangguan.append(g)

    md += ["", "## Ringkasan gangguan", ""]
    if not gangguan:
        md.append("Tidak ada celah penerimaan.")
    else:
        md += ["| # | Pesan terakhir sebelum (UTC) | Pesan pertama sesudah (UTC) | Lama tanpa pesan (s) | Papan restart | "
               "Nomor hilang | Dikirim ulang dari antrean | Wasiat (LWT) diterima |", "|---|---|---|---|---|---|---|---|"]
        for i, g in enumerate(gangguan, 1):
            lwt = [b for b in g["online"] if wasiat(b)]
            md.append(f"| {i} | {jam(g['x'][0])} | {jam(g['y'][0])} | {g['d']:.1f} | "
                      f"{'ya' if g['restart'] else 'tidak'} | "
                      f"{'tak terhitung dari DB' if g['hilang'] is None else len(g['hilang'])} | {len(g['antre'])} | "
                      f"{', '.join(jam(b[0]) for b in lwt) if lwt else 'tidak'} |")

    md += ["", "## Rincian per gangguan", ""]
    for i, g in enumerate(gangguan, 1):
        x, y = g["x"], g["y"]
        md += [f"### Gangguan {i}: {jam(x[0])} → {jam(y[0])} UTC ({g['d']:.1f} s tanpa pesan dari papan)", ""]
        md.append(f"- Pesan terakhir sebelum celah: `{x[7]}` ({x[3]})")
        md.append(f"- Pesan pertama sesudah celah: `{y[7]}` ({y[3]})")
        if g["restart"]:
            md.append(f"- **Papan restart**: nomor boot `{x[1]:06d}` → `{y[1]:06d}`"
                      + (f"; uptime pesan pertama {y[6] / 1000:.1f} s" if y[6] is not None else ""))
            md.append(f"- Pesan boot lama sesudah nomor {x[2]} tidak dapat dihitung dari DB (antrean RAM hilang saat "
                      "daya mati); bandingkan dengan hitungan terbit di log serial 5A")
        else:
            md.append(f"- Nomor urut {x[2]} → {y[2]}; **hilang {len(g['hilang'])}**"
                      + (f" ({rentang(g['hilang'])})" if g["hilang"] else ""))
        if g["antre"]:
            md.append(f"- Dikirim ulang dari antrean papan: {len(g['antre'])} pesan (ts_perangkat di dalam celah, "
                      f"tiba {jam(min(b[0] for b in g['antre']))}–{jam(max(b[0] for b in g['antre']))})")
        if g["online"]:
            md.append("- `state/online` di sekitarnya: " + "; ".join(f"{jam(b[0])} {b[8]}" for b in g["online"]))
        md.append("")
    md += ["Catatan: satu nomor hilang tepat di sekitar sambung ulang dapat berasal dari pesan wasiat (LWT)",
           "yang dibuat papan saat tersambung tetapi tidak pernah dikirim broker (mis. broker di-restart).",
           "Pesan QoS 0 (`telemetry/raw`) boleh hilang menurut kontrak."]

    teks = "\n".join(md) + "\n"
    print(teks)
    keluar = os.path.join(REPO, "hasil", f"analisis_{a.kode}_{t0:%Y%m%dT%H%M}Z.md")
    os.makedirs(os.path.dirname(keluar), exist_ok=True)
    open(keluar, "w", encoding="utf-8").write(teks)
    print(f"disimpan: {os.path.relpath(keluar, REPO)}", file=sys.stderr)


if __name__ == "__main__":
    main()
