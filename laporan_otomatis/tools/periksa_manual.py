#!/usr/bin/env python3
"""T-STA-02: angka di PDF cocok dengan hitungan manual atas berkas data.

Hitungan ulang INDEPENDEN dari statistik.py: hanya pustaka standar Python
(tanpa NumPy/SciPy), langsung dari dat/kueri_*.tsv dan dat/*.dat. Setiap angka
dibandingkan tiga arah: hitungan manual = stat.json = nilai.tex, lalu dicari
dalam teks PDF (pdftotext) dalam format Indonesia (titik ribuan, koma desimal).

  python3 tools/periksa_manual.py --dir . --pdf hasil/laporan_YYYYMMDD.pdf
Keluaran: hasil/periksa_manual.md, kode keluar 1 bila ada yang tidak cocok.
"""
import argparse
import csv
import json
import os
import re
import shutil
import subprocess
import sys
from collections import Counter, defaultdict


def baca_tsv(dir_dat, nama):
    jalur = os.path.join(dir_dat, f"kueri_{nama}.tsv")
    with open(jalur, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def baca_dat(jalur):
    baris = []
    with open(jalur, encoding="utf-8") as f:
        for l in f:
            if l.strip() and not l.startswith("#"):
                baris.append(l.split())
    return baris


def persentil(xs, p):
    """Interpolasi linear antar-titik terurut (definisi 'linear' / tipe 7 Hyndman-Fan)."""
    xs = sorted(xs)
    if not xs:
        return None
    h = (len(xs) - 1) * p / 100.0
    i = int(h)
    return xs[i] if i + 1 >= len(xs) else xs[i] + (h - i) * (xs[i + 1] - xs[i])


def fmt_id(x, des=0):
    """Format angka gaya Indonesia: 4568 -> 4.568; 3454.15 -> 3.454,15."""
    s = f"{x:,.{des}f}"
    return s.replace(",", "_").replace(".", ",").replace("_", ".")


def makro(nilai_tex, nama):
    m = re.search(r"\\newcommand\{\\" + nama + r"\}\{([^}]*)\}", nilai_tex)
    return m.group(1) if m else None


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--dir", default=".", help="direktori laporan_otomatis (berisi dat/, hasil/, nilai.tex)")
    p.add_argument("--pdf", help="PDF laporan otomatis yang diperiksa")
    p.add_argument("--keluar", default=None)
    a = p.parse_args()
    D = os.path.abspath(a.dir)
    dat = os.path.join(D, "dat")
    st = json.load(open(os.path.join(D, "hasil", "stat.json"), encoding="utf-8"))
    ntex = open(os.path.join(D, "nilai.tex"), encoding="utf-8").read()
    teks_pdf = ""
    if a.pdf and shutil.which("pdftotext"):
        teks_pdf = subprocess.run(["pdftotext", "-layout", a.pdf, "-"], capture_output=True, text=True).stdout
        teks_pdf = re.sub(r"\s+", " ", teks_pdf)

    baris = []  # (butir, manual, stat, makro_tex, di_pdf, cocok)

    def cek(butir, manual, nilai_stat, nama_makro=None, des=0, toleransi=1e-6, pdf=True):
        ok = manual is not None and nilai_stat is not None and abs(float(manual) - float(nilai_stat)) <= toleransi
        tex = makro(ntex, nama_makro) if nama_makro else None
        teks = fmt_id(manual, des) if manual is not None else "-"
        if nama_makro:
            ok = ok and tex == teks
        di_pdf = "-"
        if teks_pdf and pdf and manual is not None:
            di_pdf = "ya" if teks in teks_pdf else "TIDAK"
            ok = ok and di_pdf == "ya"
        baris.append((butir, teks, round(float(nilai_stat), 6) if nilai_stat is not None else "-", tex if tex is not None else "-", di_pdf, "cocok" if ok else "**TIDAK COCOK**"))

    # 1. Kesehatan penerimaan: jumlah atas penerimaan_jam.dat (jam utuh)
    pj = baca_dat(os.path.join(dat, "penerimaan_jam.dat"))
    tot = [sum(int(float(r[i])) for r in pj) for i in range(1, 5)]
    t = st["kesehatan_penerimaan"]["total"]
    cek("pesan masuk (Σ penerimaan_jam.dat)", tot[0], t["masuk"], "pesanMasuk")
    cek("pesan diterima", tot[1], t["diterima"], "pesanDiterima")
    cek("pesan ditolak", tot[2], t["ditolak"], "pesanDitolak")
    cek("pesan duplikat", tot[3], t["duplikat"], "pesanDuplikat")
    if tot[0]:
        cek("laju penolakan (%)", 100 * tot[2] / tot[0], 100 * t["laju_penolakan"], "lajuPenolakan", 2, 1e-3, pdf=False)
        cek("laju duplikat (%)", 100 * tot[3] / tot[0], 100 * t["laju_duplikat"], "lajuDuplikat", 2, 1e-3, pdf=False)
    cek("jumlah jam utuh", len(pj), st["kesehatan_penerimaan"]["jumlah_jam"], pdf=False)

    # 2. Kelatenan: dari kueri_07 (baris mentah)
    lat = [float(r["latensi_ms"]) for r in baca_tsv(dat, "07_latensi")]
    k = st["kelatenan"]
    cek("latensi n", len(lat), k.get("n"), "latensiN")
    if lat:
        cek("latensi median (ms)", persentil(lat, 50), k["median_ms"], "latensiMedian", 2, 1e-3)
        cek("latensi p95 (ms)", persentil(lat, 95), k["p95_ms"], "latensiPsembilanlima", 2, 1e-3)
        cek("latensi maks (ms)", max(lat), k["maks_ms"], "latensiMaks", 2, 1e-3)
        cek("latensi negatif", sum(1 for x in lat if x < 0), k["jumlah_negatif"], "latensiNegatif")

    # 3. Sebaran klasifikasi: frekuensi label per perangkat dari kueri_05
    inf = baca_tsv(dat, "05_inferensi_klasifikasi")
    mb = st["metadata"]["baris_inferensi"]
    dikecualikan = mb["dikecualikan_sintetis"] + mb["dikecualikan_rentang"]
    frek = defaultdict(Counter)
    for r in inf:
        frek[r["device_id"]][r["label"]] += 1
    kl = st["sebaran_inferensi"].get("klasifikasi") or {}
    if dikecualikan == 0:
        for dev in sorted(set(frek) | set(kl)):
            s = kl.get(dev, {})
            cek(f"n klasifikasi {dev}", sum(frek[dev].values()), s.get("n"), pdf=False)
            for lab in sorted(set(frek[dev]) | set(s.get("frekuensi", {}))):
                cek(f"  frekuensi {dev} {lab}", frek[dev][lab], s.get("frekuensi", {}).get(lab), pdf=False)
        # proporsi di .dat yang digambar = frekuensi / n
        kode = {x["label"]: x["kode"] for x in st["sebaran_inferensi"]["label"]}
        sk = baca_dat(os.path.join(dat, "sebaran_klasifikasi.dat"))
        for dev, s in kl.items():
            r = next((r for r in sk if int(r[0]) == s["indeks"]), None)
            for lab, kd in kode.items():
                kol = int(kd[1:])
                n = sum(frek[dev].values())
                cek(f"  proporsi .dat {dev} {lab}", frek[dev][lab] / n if n else None,
                    float(r[kol]) if r else None, des=6, toleransi=1e-6, pdf=False)
    else:
        baris.append(("sebaran klasifikasi", "-", "-", "-", "-",
                      f"dilewati: {dikecualikan} baris dikecualikan statistik.py (sintetis/rentang); bandingkan manual"))
    cek("baris inferensi total", len(inf) + len(baca_tsv(dat, "06_inferensi_regresi")), mb["total"], "barisTotal")

    # 4. Ketersediaan: proporsi daring = daring / (daring + luring + hilang kontak)
    kd = {int(r[0]): float(r[1]) for r in baca_dat(os.path.join(dat, "ketersediaan.dat"))}
    for s in st["ketersediaan"]["per_perangkat"]:
        tahu = s["detik_daring"] + s["detik_luring_terberitahu"] + s["detik_hilang_kontak"]
        if tahu > 0:
            # detik di stat.json dibulatkan ke 0,1 s -> rasio hitungan ulang boleh beda < 1e-4
            cek(f"proporsi daring {s['device_id']} (dari detik, dibulatkan 0,1 s)", s["detik_daring"] / tahu,
                s["proporsi_daring"], des=4, toleransi=1e-4, pdf=False)
            cek(f"  = nilai di ketersediaan.dat", s["proporsi_daring"], kd.get(s["indeks"]), des=6, toleransi=1e-6, pdf=False)

    gagal = [b for b in baris if b[5] == "**TIDAK COCOK**"]
    md = [f"# T-STA-02 — hitungan manual vs laporan",
          "",
          f"- Periode: {st['metadata']['periode_awal']} – {st['metadata']['periode_akhir_efektif']}",
          f"- Data sintetis disertakan: {'ya (BUKAN laporan resmi)' if st['metadata']['sertakan_sintetis'] else 'tidak'}",
          f"- PDF diperiksa: `{os.path.basename(a.pdf) if a.pdf else '-'}`" + ("" if teks_pdf or not a.pdf else " (pdftotext tidak tersedia)"),
          "- Hitungan manual: pustaka standar Python saja, dari `dat/kueri_*.tsv` dan `dat/*.dat`; "
          "persentil = interpolasi linear antar-titik terurut.",
          "",
          "| Butir | Hitungan manual | stat.json | nilai.tex | Ada di PDF | Hasil |",
          "|---|---|---|---|---|---|"]
    md += [f"| {b[0]} | {b[1]} | {b[2]} | {b[3]} | {b[4]} | {b[5]} |" for b in baris]
    md += ["", f"**Kesimpulan:** {len(baris) - len(gagal)} dari {len(baris)} butir cocok"
           + (" — LULUS." if not gagal else f"; {len(gagal)} tidak cocok — GAGAL.")]
    keluar = a.keluar or os.path.join(D, "hasil", "periksa_manual.md")
    open(keluar, "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("\n".join(md[-1:]))
    print(f"rincian: {keluar}")
    sys.exit(1 if gagal else 0)


if __name__ == "__main__":
    main()
