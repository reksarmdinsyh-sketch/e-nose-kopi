#!/usr/bin/env python3
"""Diagnosis cepat satu perangkat: apa yang sudah diterima platform 5C?

Untuk dikirim ke 5A setiap kali papan dicoba: keadaan perangkat, jumlah baris
per tabel, dan setiap pesan yang DITOLAK beserta alasan, rincian validator, dan
potongan muatannya — sehingga 5A tahu medan mana yang harus diperbaiki.

  python3 cek_perangkat.py                    # g07-b01, 24 jam terakhir
  python3 cek_perangkat.py --jam 2 --muatan   # sertakan muatan lengkap pesan tolak
  python3 cek_perangkat.py --md hasil/cek_g07-b01.md   # simpan juga sebagai Markdown

DATABASE_URL dibaca dari lingkungan (di VM: set -a; . /etc/iot5/platform.env; set +a).
Keluaran tidak memuat kata sandi apa pun, aman ditempel ke grup.
"""
import argparse
import os
import urllib.parse
from datetime import datetime, timedelta, timezone

import pymysql

TABEL = ["telemetri_inferensi", "telemetri_raw", "telemetri_health", "kejadian_alarm", "kejadian_online",
         "ota_status_log", "ota_ack_log"]
SARAN = {  # kode alasan = yang dipakai platform/ingestion/validasi.rs
    "json_tidak_sah": "muatan bukan JSON UTF-8 yang sah (cek serialisasi / buffer terpotong)",
    "versi_tidak_dikenal": "schema_version harus \"1.0\" (string)",
    "medan_hilang": "medan wajib hilang — sembilan medan: schema_version, device_id, msg_id, ts, ts_sync, uptime_ms, fw_version, mode, synthetic (+ medan subtopik)",
    "id_tidak_cocok": "device_id di muatan harus sama dengan segmen topik",
    "terlalu_besar": "JSON melebihi 4096 byte (kontrak MQTT §5)",
    "tipe_salah": "tipe medan salah (mis. angka dikirim sebagai string, ts bukan ISO-8601 UTC) — lihat rincian",
    "nilai_tidak_diizinkan": "nilai di luar daftar/rentang/pola kontrak — rincian menyebut medan (jalur JSON) dan aturannya",
    "topik_tidak_dikenal": "topik tidak sesuai pola iot5/kel-07/<device>/<kategori>/<subtopik> kontrak §2",
    "perangkat_tidak_terdaftar": "device_id belum terdaftar di platform 5C (hubungi 5C)",
    "galat_internal": "galat di sisi platform 5C — bukan kesalahan 5A, laporkan ke 5C",
}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--device", default="g07-b01")
    p.add_argument("--jam", type=float, default=24, help="jendela pemeriksaan ke belakang (jam)")
    p.add_argument("--muatan", action="store_true", help="tampilkan muatan lengkap pesan yang ditolak")
    p.add_argument("--batas", type=int, default=20, help="jumlah pesan tolak terbaru yang dirinci")
    p.add_argument("--md", help="simpan juga ke berkas Markdown ini")
    p.add_argument("--db", default=os.environ.get("DATABASE_URL"))
    a = p.parse_args()
    if not a.db:
        raise SystemExit("DATABASE_URL belum diatur (di VM: set -a; . /etc/iot5/platform.env; set +a)")
    u = urllib.parse.urlparse(a.db)
    db = pymysql.connect(host=u.hostname, port=u.port or 3306, user=urllib.parse.unquote(u.username or ""),
                         password=urllib.parse.unquote(u.password or ""), database=u.path.lstrip("/"))
    k = db.cursor(pymysql.cursors.DictCursor)
    k.execute("SET time_zone = '+00:00'")
    kini = datetime.now(timezone.utc).replace(tzinfo=None)
    awal = kini - timedelta(hours=a.jam)
    o = [f"# Diagnosis {a.device} — {kini:%Y-%m-%d %H:%M} UTC (jendela {a.jam:g} jam terakhir)", ""]

    k.execute("SELECT * FROM perangkat WHERE device_id=%s", (a.device,))
    pr = k.fetchone()
    if not pr:
        o.append(f"**{a.device} belum terdaftar** di tabel perangkat — semua pesannya akan ditolak `perangkat_tidak_terdaftar`.")
    else:
        o += [f"- Keadaan: **{pr['status_online']}** sejak {pr['status_sejak'] or '-'} (alasan {pr['status_alasan'] or '-'})",
              f"- Terakhir terlihat: {pr['terakhir_terlihat'] or 'belum pernah'}",
              f"- Firmware dilaporkan: {pr['fw_version'] or '-'} (slot {pr['slot_aktif'] or '-'}, mode {pr['mode_terakhir'] or '-'})"]
    o += ["", "## Pesan tersimpan", "", "| Tabel | Jendela ini | Sepanjang waktu | Terakhir (ts_terima) |", "|---|---|---|---|"]
    for t in TABEL:
        k.execute(f"SELECT COUNT(*) n, SUM(ts_terima >= %s) j, MAX(ts_terima) m FROM {t} WHERE device_id=%s", (awal, a.device))
        r = k.fetchone()
        o.append(f"| `{t}` | {int(r['j'] or 0)} | {r['n']} | {r['m'] or '-'} |")

    k.execute("SELECT alasan, COUNT(*) n, MAX(ts_terima) m FROM surat_mati WHERE device_id=%s AND ts_terima >= %s "
              "GROUP BY alasan ORDER BY n DESC", (a.device, awal))
    grup = k.fetchall()
    o += ["", "## Pesan ditolak (surat mati)", ""]
    if not grup:
        o.append("Tidak ada pesan yang ditolak dalam jendela ini.")
    else:
        o += ["| Alasan | Jumlah | Terakhir | Arti / perbaikan |", "|---|---|---|---|"]
        o += [f"| `{g['alasan']}` | {g['n']} | {g['m']} | {SARAN.get(g['alasan'], '-')} |" for g in grup]
        k.execute("SELECT id, ts_terima, topik, alasan, rincian, ukuran_byte, muatan_utuh FROM surat_mati "
                  "WHERE device_id=%s AND ts_terima >= %s ORDER BY id DESC LIMIT %s", (a.device, awal, a.batas))
        o += ["", f"### {a.batas} penolakan terbaru", ""]
        for r in k.fetchall():
            m = bytes(r["muatan_utuh"]).decode("utf-8", "replace")
            o += [f"- #{r['id']} {r['ts_terima']} `{r['topik'].split('/', 3)[-1]}` — **{r['alasan']}**: {r['rincian'] or '-'} "
                  f"({r['ukuran_byte']} B)"]
            o.append("  ```json\n  " + (m if a.muatan else (m[:300] + (" …" if len(m) > 300 else ""))) + "\n  ```")
    # topik yang dikirim dengan device_id lain / tidak terurai tetapi masih tenant kel-07
    k.execute("SELECT topik, alasan, COUNT(*) n FROM surat_mati WHERE ts_terima >= %s AND (device_id IS NULL OR device_id<>%s) "
              "AND topik LIKE %s GROUP BY topik, alasan ORDER BY n DESC LIMIT 10", (awal, a.device, f"%{a.device}%"))
    lain = k.fetchall()
    if lain:
        o += ["", "## Penolakan lain yang topiknya memuat nama perangkat ini", ""]
        o += [f"- `{r['topik']}` — {r['alasan']} × {r['n']}" for r in lain]
    teks = "\n".join(o) + "\n"
    print(teks)
    if a.md:
        os.makedirs(os.path.dirname(os.path.abspath(a.md)), exist_ok=True)
        open(a.md, "w", encoding="utf-8").write(teks)


if __name__ == "__main__":
    main()
