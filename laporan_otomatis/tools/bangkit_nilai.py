#!/usr/bin/env python3
"""Tahap 5 rantai laporan: hasil/stat.json → nilai.tex.

Setiap angka yang tampil di PDF didefinisikan di sini sebagai \\newcommand,
dan HANYA dari stat.json (Gambar 12.1 panduan). Templat LaTeX tidak pernah
memuat angka.

Semua teks yang berasal dari basis data (device_id, label, alasan, pesan
alarm yang sudah dibersihkan) dilewatkan penyandi `tex()` yang menetralkan
karakter khusus LaTeX — pertahanan lapis kedua setelah pembersih daftar-
karakter-diizinkan di platform (Bagian 11.5).

  python3 tools/bangkit_nilai.py --stat hasil/stat.json --keluar nilai.tex
  python3 tools/bangkit_nilai.py --contoh --keluar templat/nilai_contoh.tex
"""
import argparse
import hashlib
import json
import re
from datetime import datetime, timezone

GANTI = {
    "\\": r"\textbackslash{}", "{": r"\{", "}": r"\}", "$": r"\$", "&": r"\&", "#": r"\#",
    "_": r"\_", "%": r"\%", "~": r"\textasciitilde{}", "^": r"\textasciicircum{}",
    "<": r"\textless{}", ">": r"\textgreater{}", "|": r"\textbar{}",
    "≥": r"$\geq$", "≤": r"$\leq$", "×": r"$\times$", "→": r"$\rightarrow$", "−": "-", "–": "--", "—": "---",
}


def tex(s) -> str:
    """Netralkan seluruh karakter khusus LaTeX; buang karakter kendali."""
    if s is None:
        return "--"
    s = "".join(c for c in str(s) if c.isprintable())
    # Karakter di luar Latin-1 yang tidak dipetakan diganti '?' agar tidak
    # pernah menggagalkan kompilasi (T-SEC-01).
    return "".join(GANTI.get(c, c if ord(c) < 0x250 else "?") for c in s)


def angka(x, n=2, persen=False) -> str:
    if x is None:
        return "--"
    if persen:
        x = x * 100
    if isinstance(x, int) or (isinstance(x, float) and n == 0):
        s = f"{int(round(x)):,}".replace(",", ".")
    else:
        s = f"{x:,.{n}f}".replace(",", "X").replace(".", ",").replace("X", ".")
    return s


def nilai_p(p) -> str:
    """'= 0,0123' atau '< 0,0001' (nilai p kecil tidak ditulis sebagai 0)."""
    return r"< 0{,}0001" if p is not None and p < 1e-4 else "= " + angka(p, 4).replace(",", "{,}")


def nama_perintah(n: str) -> str:
    assert re.fullmatch(r"[A-Za-z]+", n), n
    return n


class Penulis:
    def __init__(self):
        self.baris = []

    def def_(self, nama, isi):
        self.baris.append(f"\\newcommand{{\\{nama_perintah(nama)}}}{{{isi}}}")

    def tabel(self, nama, rows, ncol, kosong="tidak ada data pada periode ini"):
        if not rows:
            isi = f"\\multicolumn{{{ncol}}}{{c}}{{\\emph{{{kosong}}}}} \\\\"
        else:
            isi = "\n".join(" & ".join(r) + r" \\" for r in rows)
        self.baris.append(f"\\newcommand{{\\{nama_perintah(nama)}}}{{%\n{isi}%\n}}")


def bangkit(s, w: Penulis, waktu, versi_gp, versi_tex, hash_stat):
    m = s["metadata"]
    w.def_("periodeAwal", tex(m["periode_awal"]))
    w.def_("periodeAkhir", tex(m["periode_akhir"]))
    w.def_("periodeAkhirEfektif", tex(m.get("periode_akhir_efektif", m["periode_akhir"])))
    w.def_("periodeBelumSelesai", "1" if m.get("periode_belum_selesai") else "0")
    w.def_("waktuBangkit", tex(waktu))
    w.def_("versiPembangkit", tex(f"statistik.py {m['versi_statistik']}; Python {m['python']}; NumPy {m['numpy']}; SciPy {m['scipy']}"))
    w.def_("versiBasisData", tex(m["versi_basis_data"]))
    w.def_("versiGnuplot", tex(versi_gp))
    w.def_("versiTex", tex(versi_tex))
    w.def_("hashStat", tex(hash_stat))
    w.def_("sertakanSintetis", "1" if m["sertakan_sintetis"] else "0")
    w.def_("jumlahPerangkat", angka(len(m["perangkat"]), 0))
    bi = m["baris_inferensi"]
    w.def_("barisDipakai", angka(bi.get("dipakai", 0), 0))
    w.def_("barisDikecualikanSintetis", angka(bi.get("dikecualikan_sintetis", 0), 0))
    w.def_("barisDikecualikanRentang", angka(bi.get("dikecualikan_rentang", 0), 0))
    w.def_("barisTotal", angka(bi.get("total", 0), 0))
    w.tabel("barisKueri", [[r"\texttt{" + tex(q["berkas"].split("/")[-1]) + "}", angka(q["jumlah_baris"], 0),
                            r"\texttt{" + tex(q["sha256"][:16]) + "}"] for q in m["kueri"]], 3)
    w.tabel("barisPetaPerangkat", [[f"P{p['indeks']}", r"\texttt{" + tex(p["device_id"]) + "}", tex(p["tenant"]), tex(p["jenis"])]
                                   for p in m["perangkat"]], 4)

    k = s["kesehatan_penerimaan"]
    t = k["total"]
    w.def_("pesanMasuk", angka(t["masuk"], 0))
    w.def_("pesanDiterima", angka(t["diterima"], 0))
    w.def_("pesanDitolak", angka(t["ditolak"], 0))
    w.def_("pesanDuplikat", angka(t["duplikat"], 0))
    w.def_("lajuPenolakan", angka(t["laju_penolakan"], 2, persen=True))
    w.def_("lajuDuplikat", angka(t["laju_duplikat"], 2, persen=True))
    w.def_("adaGbrPenerimaan", "1" if k["gambar_ada"] else "0")
    w.tabel("barisPenerimaanPerangkat", [[r"\texttt{" + tex(p["device_id"]) + "}", tex(p["jenis"]), angka(p["masuk"], 0),
                                          angka(p["diterima"], 0), angka(p["ditolak"], 0), angka(p["duplikat"], 0),
                                          angka(p["laju_penolakan"], 2, persen=True)] for p in k["per_perangkat"]], 7)
    w.tabel("barisAlasanTolak", [[r"\texttt{" + tex(a["alasan"]) + "}", angka(a["jumlah"], 0)] for a in k["alasan_penolakan"]], 2)

    kt = s["ketersediaan"]
    w.def_("adaGbrKetersediaan", "1" if kt["gambar_ada"] else "0")
    w.tabel("barisKetersediaan", [[f"P{p['indeks']}", angka(p["proporsi_daring"], 1, persen=True),
                                   angka(p["cakupan_pengamatan"], 1, persen=True), angka(p["episode_luring"], 0),
                                   angka(p["episode_hilang_kontak"], 0), angka(p["lama_luring_rerata_s"], 1),
                                   angka(p["lama_luring_maks_s"], 1) + (r"\textsuperscript{*}" if p["episode_terakhir_terpotong_periode"] else "")]
                                  for p in kt["per_perangkat"]], 7)

    sb = s["sebaran_inferensi"]
    w.def_("adaGbrKlasifikasi", "1" if sb["gambar_klasifikasi_ada"] else "0")
    w.def_("adaGbrRegresi", "1" if sb["gambar_regresi_ada"] else "0")
    w.tabel("barisPetaLabel", [[tex(l["kode"]), r"\texttt{" + tex(l["label"]) + "}"] for l in sb["label"]], 2)
    w.tabel("barisPetaGas", [[tex(g["kode"]), r"\texttt{" + tex(g["gas"]) + "}"] for g in sb["gas"]], 2)
    kode_label = {l["label"]: l["kode"] for l in sb["label"]}
    rows = []
    for dev, v in sorted(sb["klasifikasi"].items()):
        for lab, f in v["frekuensi"].items():
            if f:
                rows.append([r"\texttt{" + tex(dev) + "}", f"{tex(kode_label[lab])} (\\texttt{{{tex(lab)}}})", angka(f, 0),
                             angka(v["proporsi"][lab], 1, persen=True)])
    w.tabel("barisSebaranKlasifikasi", rows, 4)
    rows = []
    for dev, gv in sorted(sb["regresi"].items()):
        for g, r in gv.items():
            rows.append([r"\texttt{" + tex(dev) + "}", r"\texttt{" + tex(g) + "}", angka(r["n"], 0), angka(r["min"]), angka(r["q1"]),
                         angka(r["median"]), angka(r["q3"]), angka(r["maks"])])
    w.tabel("barisSebaranRegresi", rows, 8)

    l = s["kelatenan"]
    w.def_("latensiN", angka(l.get("n", 0), 0))
    w.def_("latensiMedian", angka(l.get("median_ms")))
    w.def_("latensiPsembilanlima", angka(l.get("p95_ms")))
    w.def_("latensiMaks", angka(l.get("maks_ms")))
    w.def_("latensiNegatif", angka(l.get("jumlah_negatif", 0), 0))
    w.def_("adaGbrLatensi", "1" if l.get("gambar_ada") else "0")

    o = s["ota"]
    w.def_("jumlahKampanye", angka(o["jumlah_kampanye"], 0))
    for kunci, nama in (("target", "otaTarget"), ("berhasil", "otaBerhasil"), ("gagal", "otaGagal"),
                        ("rollback", "otaRollback"), ("berjalan", "otaBerjalan"), ("mandek", "otaMandek")):
        w.def_(nama, angka(o["total"][kunci], 0))
    w.def_("adaGbrOta", "1" if o["gambar_ada"] else "0")
    w.tabel("barisKampanye", [[r"\texttt{" + tex(c["campaign_id"]) + "}", tex(c["fw_version"]), tex(c["skenario_uji"] or "--"),
                               angka(c["target"], 0), angka(c["berhasil"], 0), angka(c["gagal"], 0), angka(c["rollback"], 0),
                               angka(c["mandek"], 0), tex(", ".join(f"{a}" for a in c["alasan"]) or "--")]
                              for c in o["kampanye"]], 9)
    w.tabel("barisLamaKeadaan", [[r"\texttt{" + tex(st) + "}", angka(v, 2), angka(o["n_per_keadaan"][st], 0)]
                                 for st, v in o["lama_rerata_per_keadaan_s"].items()], 3)
    w.tabel("barisPetaOta", [[angka(b["baris"], 0), r"\texttt{" + tex(b["campaign_id"]) + "}", r"\texttt{" + tex(b["device_id"]) + "}"]
                             for b in o["baris_diagram"]], 3)

    pb = s["pembandingan"]
    w.def_("jumlahPembandingan", angka(pb["jumlah_pembandingan"], 0))
    w.def_("alphaUji", angka(pb["alpha"], 2))
    w.def_("penjaranganTiap", angka(pb["penjarangan_tiap"], 0))
    w.def_("panjangBlok", angka(pb["panjang_blok_bootstrap"], 0))
    w.def_("ulanganBootstrap", angka(pb["ulangan_bootstrap"], 0))
    w.def_("minimalN", angka(pb["minimal_n_per_perangkat"], 0))
    paragraf = []
    for i, u in enumerate(pb["uji"], 1):
        judul = f"Uji {i}: {tex(u['jenis'])}" + (f", gas \\texttt{{{tex(u['gas'])}}}" if u.get("gas") else "") + \
                f", firmware \\texttt{{{tex(u['fw_version'])}}}, mode \\texttt{{{tex(u['mode'])}}}"
        n_dev = ", ".join(f"\\texttt{{{tex(d)}}}: {angka(n, 0)}" for d, n in sorted(u["n_per_perangkat"].items()))
        if u["status"] != "diuji":
            paragraf.append(f"\\paragraph{{{judul}.}} {tex(u['status'])}. Jumlah pengamatan setelah penjarangan: {n_dev}.")
            continue
        ef = u["ukuran_efek"]
        ci = ef["ci95_bootstrap_blok"]
        ci_t = f"[{angka(ci[0], 3)}; {angka(ci[1], 3)}]" if ci else "tidak dapat dihitung"
        asumsi = u["asumsi"]
        cochran = ""
        if "aturan_cochran_terpenuhi" in asumsi:
            cochran = (f" Sel dengan frekuensi harapan $<5$: {angka(asumsi['frekuensi_harapan_kurang_5_persen_sel'], 1, persen=True)}\\%"
                       f" (aturan Cochran {'terpenuhi' if asumsi['aturan_cochran_terpenuhi'] else 'TIDAK terpenuhi; hasil uji kurang dapat diandalkan'}).")
        paragraf.append(
            f"\\paragraph{{{judul}.}} \\textbf{{H$_0$}}: {tex(u['h0'])} \\textbf{{H$_1$}}: {tex(u['h1'])} "
            f"Uji: {tex(u['uji'])}; statistik {angka(u['statistik'], 3)}, derajat bebas {angka(u['derajat_bebas'], 0)}, "
            f"$n = {angka(u['n'], 0)}$ ({n_dev}); $p {nilai_p(u['p'])}$, $p$ terkoreksi Bonferroni ${nilai_p(u['p_bonferroni'])}$. "
            f"Ukuran efek {tex(ef['nama'])} $= {angka(ef['nilai'], 3)}$, selang kepercayaan 95\\% (bootstrap blok) {ci_t}. "
            f"Asumsi kemandirian: {tex(asumsi['kemandirian'])}.{cochran} \\emph{{{tex(u['kesimpulan'])}}}")
    w.def_("teksPembandingan", "\n\n".join(paragraf) if paragraf else r"\emph{Tidak ada kelompok perangkat yang dapat dibandingkan pada periode ini.}")

    w.tabel("barisAlarm", [[r"\texttt{" + tex(a["device_id"]) + "}",
                            tex(datetime.fromtimestamp(float(a["t_epoch"]), tz=timezone.utc).strftime("%Y-%m-%d %H:%M:%S")),
                            r"\texttt{" + tex(a["jenis"]) + "}", tex(a["tingkat"]), tex(a["pesan_bersih"])]
                           for a in s["alarm_terbaru"]], 5)


def kerangka_kosong():
    return {
        "metadata": {"periode_awal": "0000-00-00T00:00:00Z", "periode_akhir": "0000-00-00T00:00:00Z",
                     "periode_akhir_efektif": "0000-00-00T00:00:00Z", "periode_belum_selesai": False, "versi_statistik": "0",
                     "python": "0", "numpy": "0", "scipy": "0", "versi_basis_data": "0", "sertakan_sintetis": False,
                     "kueri": [], "perangkat": [], "baris_inferensi": {}},
        "kesehatan_penerimaan": {"total": {"masuk": 0, "diterima": 0, "ditolak": 0, "duplikat": 0, "laju_penolakan": 0.0,
                                           "laju_duplikat": 0.0}, "per_perangkat": [], "alasan_penolakan": [], "gambar_ada": False},
        "ketersediaan": {"per_perangkat": [], "gambar_ada": False},
        "sebaran_inferensi": {"label": [], "gas": [], "klasifikasi": {}, "regresi": {}, "gambar_klasifikasi_ada": False,
                              "gambar_regresi_ada": False},
        "kelatenan": {"n": 0, "gambar_ada": False},
        "ota": {"jumlah_kampanye": 0, "total": {k: 0 for k in ("target", "berhasil", "gagal", "rollback", "berjalan", "mandek")},
                "kampanye": [], "lama_rerata_per_keadaan_s": {}, "n_per_keadaan": {}, "baris_diagram": [], "gambar_ada": False},
        "pembandingan": {"jumlah_pembandingan": 0, "alpha": 0.05, "penjarangan_tiap": 0, "panjang_blok_bootstrap": 0,
                         "ulangan_bootstrap": 0, "minimal_n_per_perangkat": 0, "uji": []},
        "alarm_terbaru": [],
    }


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--stat", default="hasil/stat.json")
    p.add_argument("--keluar", default="nilai.tex")
    p.add_argument("--contoh", action="store_true", help="tulis nilai nol untuk memeriksa tata letak templat")
    p.add_argument("--versi-gnuplot", default="--")
    p.add_argument("--versi-tex", default="--")
    a = p.parse_args()

    if a.contoh:
        s, hash_stat, waktu, sumber = kerangka_kosong(), "0" * 64, "0000-00-00T00:00:00Z", "kerangka kosong (contoh tata letak)"
    else:
        mentah = open(a.stat, "rb").read()
        s, hash_stat = json.loads(mentah), hashlib.sha256(mentah).hexdigest()
        waktu = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        sumber = a.stat
    w = Penulis()
    bangkit(s, w, waktu, a.versi_gnuplot, a.versi_tex, hash_stat)
    kepala = [
        "% DIBANGKITKAN OLEH tools/bangkit_nilai.py -- JANGAN DIEDIT MANUAL.",
        f"% sumber  : {sumber}",
        f"% periode : {s['metadata']['periode_awal']} .. {s['metadata']['periode_akhir']}",
        f"% sha256  : {hash_stat}",
    ]
    with open(a.keluar, "w", encoding="utf-8") as f:
        f.write("\n".join(kepala + w.baris) + "\n")


if __name__ == "__main__":
    main()
