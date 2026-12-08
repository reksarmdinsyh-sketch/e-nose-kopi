#!/usr/bin/env python3
"""Tahap 3 rantai laporan: hitung keenam kelompok statistik Tabel 12.1 dari
dat/kueri_*.tsv, tulis hasil/stat.json (satu-satunya sumber angka laporan)
dan berkas data gambar dat/*.dat (hanya kolom angka; label = indeks buatan
platform, bukan teks dari muatan perangkat).

Keluaran deterministik: tanpa penanda waktu pembangkitan, kunci terurut,
pembulatan tetap, benih bootstrap tetap → menjalankan dua kali atas periode
yang sama menghasilkan stat.json yang identik byte demi byte (T-REP-02).
"""
import argparse
import csv
import json
import math
import os
import platform
import sys
from collections import Counter, defaultdict

import numpy as np
import scipy
from scipy import stats as st

VERSI = "1.0.0"
BENIH = 20262027
STATE_KODE = {"OFFERED": 1, "DOWNLOADING": 2, "VERIFYING": 3, "READY_TO_BOOT": 4, "REBOOTING": 5,
              "SELF_TEST": 6, "CONFIRMED": 7, "FAILED": 8, "ROLLED_BACK": 9, "IDLE": 10}


def baca(d, nama):
    with open(os.path.join(d, f"kueri_{nama}.tsv"), encoding="utf-8", newline="") as f:
        r = csv.DictReader(f, delimiter="\t")
        return [{k: (None if v == "NA" else v) for k, v in b.items()} for b in r]


def bulat(x, n=6):
    if x is None or (isinstance(x, float) and not math.isfinite(x)):
        return None
    return round(float(x), n)


def tulis_dat(jalur, kepala, baris):
    with open(jalur, "w", encoding="utf-8") as f:
        f.write("# " + " ".join(kepala) + "\n")
        for b in baris:
            f.write(" ".join("NaN" if v is None else (f"{v:.6g}" if isinstance(v, float) else str(v)) for v in b) + "\n")
    return len(baris) > 0


# ---------------------------------------------------------------------------
def kesehatan(d, dat):
    jam = baca(d, "01_penerimaan_per_jam")
    per = baca(d, "02_penerimaan_per_perangkat")
    alasan = baca(d, "03_alasan_penolakan")
    tot = {k: sum(int(b[k]) for b in jam) for k in ("masuk", "diterima", "ditolak", "duplikat")}
    tot["laju_penolakan"] = bulat(tot["ditolak"] / tot["masuk"]) if tot["masuk"] else None
    tot["laju_duplikat"] = bulat(tot["duplikat"] / tot["masuk"]) if tot["masuk"] else None
    ada = tulis_dat(os.path.join(dat, "penerimaan_jam.dat"), ["jam_epoch", "masuk", "diterima", "ditolak", "duplikat"],
                    [[int(b["jam_epoch"]), int(b["masuk"]), int(b["diterima"]), int(b["ditolak"]), int(b["duplikat"])] for b in jam])
    pp = []
    for b in per:
        m = int(b["masuk"])
        pp.append({"device_id": b["device_id"], "jenis": b["jenis"], "masuk": m, "diterima": int(b["diterima"]),
                   "ditolak": int(b["ditolak"]), "duplikat": int(b["duplikat"]),
                   "laju_penolakan": bulat(int(b["ditolak"]) / m) if m else None})
    return {"total": tot, "per_perangkat": pp, "jumlah_jam": len(jam),
            "alasan_penolakan": [{"alasan": b["alasan"], "jumlah": int(b["jumlah"])} for b in alasan],
            "gambar_ada": ada}


# ---------------------------------------------------------------------------
def ketersediaan(d, dat, awal, akhir, peta):
    ev = defaultdict(list)
    for b in baca(d, "04_kejadian_online"):
        status = "online" if b["status"] == "online" else ("hilang_kontak" if b["alasan"] == "will" else "offline_terkendali")
        ev[b["device_id"]].append((float(b["t_epoch"]), status, b["sebelum_periode"] == "1"))
    hasil = []
    gbr = []
    LURING = ("offline_terkendali", "hilang_kontak")
    for dev in sorted(peta):
        kej = sorted(ev.get(dev, []))
        sebelum = [x for x in kej if x[2]]
        cur = sebelum[-1][1] if sebelum else "tidak_diketahui"
        t = awal
        dur = Counter()
        episode = []  # (lama_s, jenis)
        mulai, jenis = (awal, cur) if cur in LURING else (None, None)
        for tt, s, _ in (x for x in kej if not x[2]):
            dur[cur] += tt - t
            if cur in LURING and s == "online":
                episode.append((tt - mulai, jenis))
                mulai = jenis = None
            elif cur not in LURING and s in LURING:
                mulai, jenis = tt, s
            cur, t = s, tt
        dur[cur] += akhir - t
        terpotong = cur in LURING
        if terpotong:
            episode.append((akhir - mulai, jenis))
        dikenal = dur["online"] + dur["offline_terkendali"] + dur["hilang_kontak"]
        prop = bulat(dur["online"] / dikenal) if dikenal > 0 else None
        lama = [e[0] for e in episode]
        hasil.append({
            "device_id": dev, "indeks": peta[dev],
            "proporsi_daring": prop, "cakupan_pengamatan": bulat(dikenal / (akhir - awal)),
            "detik_daring": bulat(dur["online"], 1), "detik_luring_terberitahu": bulat(dur["offline_terkendali"], 1),
            "detik_hilang_kontak": bulat(dur["hilang_kontak"], 1), "detik_tidak_diketahui": bulat(dur["tidak_diketahui"], 1),
            "episode_luring": len(episode),
            "episode_hilang_kontak": sum(1 for e in episode if e[1] == "hilang_kontak"),
            "lama_luring_rerata_s": bulat(float(np.mean(lama)), 1) if lama else None,
            "lama_luring_maks_s": bulat(max(lama), 1) if lama else None,
            "episode_terakhir_terpotong_periode": terpotong,
        })
        if prop is not None:
            gbr.append([peta[dev], prop])
    ada = tulis_dat(os.path.join(dat, "ketersediaan.dat"), ["indeks", "proporsi_daring"], gbr)
    return {"per_perangkat": hasil, "gambar_ada": ada}


# ---------------------------------------------------------------------------
def teks_p(p):
    return "< 0.0001" if p < 1e-4 else f"{p:.4g}"


def penjarangan(xs, k):
    return xs[::k]


def cramers_v(tabel):
    tabel = tabel[:, tabel.sum(axis=0) > 0]
    tabel = tabel[tabel.sum(axis=1) > 0]
    if tabel.shape[0] < 2 or tabel.shape[1] < 2:
        return None, None
    chi2, p, dof, harap = st.chi2_contingency(tabel, correction=False)
    n = tabel.sum()
    v = math.sqrt(chi2 / (n * (min(tabel.shape) - 1)))
    return (chi2, p, dof, harap, n), v


def bootstrap_blok(seri_per_dev, fungsi, blok, B, rng):
    """CI 95 % persentil dengan bootstrap blok bergerak per perangkat
    (mempertahankan sebagian autokorelasi dalam blok)."""
    nilai = []
    for _ in range(B):
        sampel = []
        for xs in seri_per_dev:
            n = len(xs)
            if n == 0:
                sampel.append([])
                continue
            b = min(blok, n)
            awal = rng.integers(0, n - b + 1, size=math.ceil(n / b))
            s = [xs[i + j] for i in awal for j in range(b)][:n]
            sampel.append(s)
        v = fungsi(sampel)
        if v is not None and math.isfinite(v):
            nilai.append(v)
    if len(nilai) < B * 0.5:
        return None
    return [bulat(np.percentile(nilai, 2.5)), bulat(np.percentile(nilai, 97.5))]


def sebaran_dan_pembandingan(d, dat, peta, k_jarang, blok, B, min_n, alpha):
    kls = baca(d, "05_inferensi_klasifikasi")
    reg = baca(d, "06_inferensi_regresi")
    rng = np.random.default_rng(BENIH)
    hasil = {"klasifikasi": {}, "regresi": {}, "label": [], "gas": []}

    # ----- sebaran klasifikasi
    label = sorted({b["label"] for b in kls})
    hasil["label"] = [{"kode": f"L{i + 1}", "label": l} for i, l in enumerate(label)]
    per_dev = defaultdict(Counter)
    for b in kls:
        per_dev[b["device_id"]][b["label"]] += 1
    baris = []
    for dev in sorted(per_dev):
        n = sum(per_dev[dev].values())
        hasil["klasifikasi"][dev] = {"n": n, "indeks": peta.get(dev),
                                     "frekuensi": {l: per_dev[dev][l] for l in label},
                                     "proporsi": {l: bulat(per_dev[dev][l] / n, 4) for l in label}}
        baris.append([peta.get(dev, 0)] + [per_dev[dev][l] / n for l in label])
    ada_k = tulis_dat(os.path.join(dat, "sebaran_klasifikasi.dat"), ["indeks"] + [f"L{i + 1}" for i in range(len(label))], baris)

    # ----- sebaran regresi
    nilai = defaultdict(lambda: defaultdict(list))
    seri_reg = defaultdict(list)
    for b in reg:
        v = json.loads(b["nilai_json"]) if b["nilai_json"] else {}
        for g, x in v.items():
            nilai[b["device_id"]][g].append(float(x))
        seri_reg[(b["device_id"], b["fw_version"], b["mode"])].append(v)
    gas = sorted({g for dv in nilai.values() for g in dv})
    hasil["gas"] = [{"kode": f"G{i + 1}", "gas": g} for i, g in enumerate(gas)]
    baris = []
    for dev in sorted(nilai):
        hasil["regresi"][dev] = {}
        for j, g in enumerate(gas):
            xs = np.array(nilai[dev][g])
            if len(xs) == 0:
                continue
            q = np.percentile(xs, [0, 25, 50, 75, 100])
            hasil["regresi"][dev][g] = {"n": int(len(xs)), "min": bulat(q[0], 4), "q1": bulat(q[1], 4), "median": bulat(q[2], 4),
                                        "q3": bulat(q[3], 4), "maks": bulat(q[4], 4), "rerata": bulat(xs.mean(), 4),
                                        "simpangan_baku": bulat(xs.std(ddof=1), 4) if len(xs) > 1 else None}
            x = peta.get(dev, 0) + (j - (len(gas) - 1) / 2) * 0.25
            baris.append([x, j + 1, q[0], q[1], q[2], q[3], q[4]])
    ada_r = tulis_dat(os.path.join(dat, "sebaran_regresi.dat"), ["x", "gas", "min", "q1", "median", "q3", "maks"], baris)

    # ----- kelompok 6: pembandingan antarperangkat yang menjalankan firmware & mode sama
    uji = []
    kel = defaultdict(lambda: defaultdict(list))
    for b in kls:
        kel[(b["fw_version"], b["mode"])][b["device_id"]].append(b["label"])
    for (fw, mode), devs in sorted(kel.items()):
        jarang = {dv: penjarangan(xs, k_jarang) for dv, xs in sorted(devs.items())}
        cukup = {dv: xs for dv, xs in jarang.items() if len(xs) >= min_n}
        item = {"jenis": "klasifikasi", "fw_version": fw, "mode": mode, "perangkat": sorted(cukup),
                "n_per_perangkat": {dv: len(xs) for dv, xs in jarang.items()}}
        if len(cukup) < 2:
            item["status"] = f"tidak diuji: kurang dari 2 perangkat dengan ≥ {min_n} pengamatan setelah penjarangan"
            uji.append(item)
            continue
        lab = sorted({l for xs in cukup.values() for l in xs})
        seri = list(cukup.values())

        def tabel_dari(ss):
            return np.array([[Counter(xs)[l] for l in lab] for xs in ss], dtype=float)

        r, v = cramers_v(tabel_dari(seri))
        if r is None:
            item["status"] = "tidak diuji: tabel kontingensi kurang dari 2×2 (semua perangkat memberi label yang sama)"
            uji.append(item)
            continue
        chi2, p, dof, harap, n = r
        persen_harap_kecil = float((harap < 5).mean())
        # Diagnostik ketergantungan: proporsi label berturutan sama vs harapan bila saling bebas.
        diag = {}
        for dv, xs in devs.items():
            if len(xs) > 2:
                cnt = Counter(xs)
                harapan = sum((c / len(xs)) ** 2 for c in cnt.values())
                sama_asli = np.mean([xs[i] == xs[i + 1] for i in range(len(xs) - 1)])
                xj = jarang[dv]
                sama_jarang = np.mean([xj[i] == xj[i + 1] for i in range(len(xj) - 1)]) if len(xj) > 2 else None
                diag[dv] = {"berturutan_sama_asli": bulat(sama_asli, 4), "berturutan_sama_setelah_jarang": bulat(sama_jarang, 4),
                            "harapan_bila_bebas": bulat(harapan, 4)}
        ci = bootstrap_blok(seri, lambda ss: cramers_v(tabel_dari(ss))[1], blok, B, rng)
        item.update({
            "status": "diuji",
            "uji": "chi-kuadrat independensi (perangkat × label)",
            "h0": f"Sebaran label hasil inferensi sama pada semua perangkat yang menjalankan firmware {fw} dalam mode {mode}.",
            "h1": "Sebaran label berbeda pada sekurang-kurangnya satu perangkat.",
            "statistik": bulat(chi2, 4), "derajat_bebas": int(dof), "n": int(n), "p": float(f"{p:.4g}"),
            "ukuran_efek": {"nama": "Cramer V", "nilai": bulat(v, 4), "ci95_bootstrap_blok": ci},
            "asumsi": {
                "frekuensi_harapan_kurang_5_persen_sel": bulat(persen_harap_kecil, 4),
                "aturan_cochran_terpenuhi": persen_harap_kecil <= 0.2 and float(harap.min()) >= 1,
                "kemandirian": f"tidak terpenuhi pada deret asli (deret waktu berkorelasi); dikurangi dengan penjarangan tiap {k_jarang} pengamatan dan CI bootstrap blok panjang {blok}; ketergantungan sisa tetap mungkin",
                "diagnostik_ketergantungan": diag,
            },
        })
        uji.append(item)

    kelr = defaultdict(lambda: defaultdict(list))
    for (dev, fw, mode), vs in seri_reg.items():
        for g in gas:
            kelr[(fw, mode, g)][dev] = [v[g] for v in vs if g in v]
    for (fw, mode, g), devs in sorted(kelr.items()):
        jarang = {dv: penjarangan(xs, k_jarang) for dv, xs in sorted(devs.items())}
        cukup = {dv: xs for dv, xs in jarang.items() if len(xs) >= min_n}
        item = {"jenis": "regresi", "gas": g, "fw_version": fw, "mode": mode, "perangkat": sorted(cukup),
                "n_per_perangkat": {dv: len(xs) for dv, xs in jarang.items()}}
        if len(cukup) < 2:
            item["status"] = f"tidak diuji: kurang dari 2 perangkat dengan ≥ {min_n} pengamatan setelah penjarangan"
            uji.append(item)
            continue
        seri = list(cukup.values())

        def eps2(ss):
            ss = [s for s in ss if len(s) > 0]
            if len(ss) < 2:
                return None
            h, _ = st.kruskal(*ss)
            n = sum(len(s) for s in ss)
            return (h - len(ss) + 1) / (n - len(ss))

        h, p = st.kruskal(*seri)
        n = sum(len(s) for s in seri)
        item.update({
            "status": "diuji", "uji": "Kruskal-Wallis",
            "h0": f"Sebaran konsentrasi {g} hasil inferensi sama pada semua perangkat yang menjalankan firmware {fw} dalam mode {mode}.",
            "h1": "Sebaran berbeda pada sekurang-kurangnya satu perangkat.",
            "statistik": bulat(h, 4), "derajat_bebas": len(seri) - 1, "n": n, "p": float(f"{p:.4g}"),
            "ukuran_efek": {"nama": "epsilon kuadrat", "nilai": bulat(eps2(seri), 4),
                            "ci95_bootstrap_blok": bootstrap_blok(seri, eps2, blok, B, rng)},
            "asumsi": {"kemandirian": f"tidak terpenuhi pada deret asli; penjarangan tiap {k_jarang} pengamatan dan CI bootstrap blok panjang {blok}",
                       "bentuk_sebaran": "Kruskal-Wallis tidak mengasumsikan normalitas; menguji perbedaan sebaran (dominansi stokastik)"},
        })
        uji.append(item)

    m = sum(1 for u in uji if u["status"] == "diuji")
    for u in uji:
        if u["status"] != "diuji":
            continue
        u["p_bonferroni"] = float(f"{min(1.0, u['p'] * m):.4g}")
        u["alpha"] = alpha
        if u["p_bonferroni"] < alpha:
            u["kesimpulan"] = (f"Data menunjukkan perbedaan sebaran antarperangkat (p terkoreksi {teks_p(u['p_bonferroni'])} < {alpha}). "
                               f"Besarnya perbedaan dinilai dari ukuran efek, bukan dari nilai p.")
        else:
            u["kesimpulan"] = (f"Data tidak cukup untuk mendeteksi perbedaan sebaran antarperangkat (p terkoreksi {teks_p(u['p_bonferroni'])} ≥ {alpha}). "
                               f"Ini BUKAN bukti bahwa sebarannya sama.")
    return hasil, {"jumlah_pembandingan": m, "koreksi": "Bonferroni", "alpha": alpha,
                   "penjarangan_tiap": k_jarang, "panjang_blok_bootstrap": blok, "ulangan_bootstrap": B,
                   "benih": BENIH, "minimal_n_per_perangkat": min_n, "uji": uji}, ada_k, ada_r


# ---------------------------------------------------------------------------
def latensi(d, dat):
    xs = np.array(sorted(float(b["latensi_ms"]) for b in baca(d, "07_latensi")))
    if len(xs) == 0:
        tulis_dat(os.path.join(dat, "latensi_cdf.dat"), ["latensi_ms", "proporsi"], [])
        tulis_dat(os.path.join(dat, "latensi_p95.dat"), ["latensi_ms", "y"], [])
        return {"n": 0, "gambar_ada": False}
    q = np.percentile(xs, [50, 95])
    n = len(xs)
    idx = np.unique(np.linspace(0, n - 1, min(n, 1000)).astype(int))
    tulis_dat(os.path.join(dat, "latensi_cdf.dat"), ["latensi_ms", "proporsi"], [[xs[i], (i + 1) / n] for i in idx])
    tulis_dat(os.path.join(dat, "latensi_p95.dat"), ["latensi_ms", "y"], [[q[1], 0.0], [q[1], 1.0]])
    return {"n": int(n), "median_ms": bulat(q[0], 3), "p95_ms": bulat(q[1], 3), "maks_ms": bulat(xs.max(), 3),
            "min_ms": bulat(xs.min(), 3), "jumlah_negatif": int((xs < 0).sum()),
            "catatan": "hanya baris ts_sync = true; nilai negatif menandakan selisih jam perangkat-platform",
            "gambar_ada": True}


# ---------------------------------------------------------------------------
def ota(d, dat):
    baris = baca(d, "08_ota_kampanye")
    st_log = baca(d, "09_ota_status")
    kamp = {}
    for b in baris:
        k = kamp.setdefault(b["campaign_id"], {"campaign_id": b["campaign_id"], "fw_version": b["fw_version"],
                                               "skenario_uji": b["skenario_uji"] or None, "status": b["status"],
                                               "target": 0, "berhasil": 0, "gagal": 0, "rollback": 0, "berjalan": 0,
                                               "mandek": 0, "alasan": Counter(), "_t0": float(b["dibuat_epoch"])})
        k["target"] += 1
        k[b["hasil"]] += 1
        k["mandek"] += int(b["mandek"])
        if b["alasan"]:
            k["alasan"][b["alasan"]] += 1
    lama = defaultdict(list)
    per_pasang = defaultdict(list)
    for b in st_log:
        per_pasang[(b["campaign_id"], b["device_id"])].append((float(b["t_epoch"]), b["state"]))
    garis = []
    y = 0
    for (cid, dev), xs in sorted(per_pasang.items()):
        t0 = kamp[cid]["_t0"] if cid in kamp else xs[0][0]
        y += 1
        for (ta, sa), (tb, _) in zip(xs, xs[1:]):
            if sa not in ("CONFIRMED", "FAILED", "IDLE"):
                lama[sa].append(tb - ta)
            if tb > ta:
                garis.append([y, ta - t0, tb - t0, STATE_KODE.get(sa, 0)])
        ta, sa = xs[-1]
        garis.append([y, ta - t0, ta - t0, STATE_KODE.get(sa, 0)])
    ada = tulis_dat(os.path.join(dat, "ota_timeline.dat"), ["baris", "t_mulai_s", "t_selesai_s", "kode_keadaan"], garis)
    daftar = []
    for k in kamp.values():
        k.pop("_t0")
        k["alasan"] = dict(sorted(k["alasan"].items()))
        daftar.append(k)
    tot = {x: sum(k[x] for k in daftar) for x in ("target", "berhasil", "gagal", "rollback", "berjalan", "mandek")}
    return {"kampanye": daftar, "total": tot, "jumlah_kampanye": len(daftar),
            "lama_rerata_per_keadaan_s": {s: bulat(float(np.mean(v)), 2) for s, v in sorted(lama.items())},
            "n_per_keadaan": {s: len(v) for s, v in sorted(lama.items())},
            "baris_diagram": [{"baris": i + 1, "campaign_id": c, "device_id": dv} for i, (c, dv) in enumerate(sorted(per_pasang))],
            "gambar_ada": ada}


# ---------------------------------------------------------------------------
def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--masukan", default="dat")
    p.add_argument("--keluar", default="hasil/stat.json")
    p.add_argument("--penjarangan", type=int, default=10, help="ambil tiap k pengamatan untuk uji (mengurangi autokorelasi)")
    p.add_argument("--blok", type=int, default=10, help="panjang blok bootstrap")
    p.add_argument("--bootstrap", type=int, default=1000)
    p.add_argument("--min-n", type=int, default=20)
    p.add_argument("--alpha", type=float, default=0.05)
    a = p.parse_args()

    man = json.load(open(os.path.join(a.masukan, "kueri_manifes.json"), encoding="utf-8"))
    from datetime import datetime, timezone

    def ep(s):
        return datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc).timestamp()

    awal, akhir = ep(man["periode_awal"]), ep(man["periode_akhir_efektif"])
    perangkat = baca(a.masukan, "12_perangkat")
    peta = {b["device_id"]: i + 1 for i, b in enumerate(perangkat)}
    jb = baca(a.masukan, "10_jumlah_baris")[0]

    seb, pemb, ada_k, ada_r = sebaran_dan_pembandingan(a.masukan, a.masukan, peta, a.penjarangan, a.blok, a.bootstrap, a.min_n, a.alpha)
    hasil = {
        "metadata": {
            "periode_awal": man["periode_awal"], "periode_akhir": man["periode_akhir"],
            "periode_akhir_efektif": man["periode_akhir_efektif"], "periode_belum_selesai": man["periode_belum_selesai"],
            "sertakan_sintetis": man["sertakan_sintetis"],
            "versi_statistik": VERSI, "python": platform.python_version(), "numpy": np.__version__, "scipy": scipy.__version__,
            "versi_basis_data": man["versi_basis_data"],
            "kueri": man["kueri"],
            "baris_inferensi": {k: int(float(v or 0)) for k, v in jb.items()},
            "perangkat": [{"indeks": peta[b["device_id"]], "device_id": b["device_id"], "jenis": b["jenis"], "tenant": b["tenant"]}
                          for b in perangkat],
        },
        "kesehatan_penerimaan": kesehatan(a.masukan, a.masukan),
        "ketersediaan": ketersediaan(a.masukan, a.masukan, awal, akhir, peta),
        "sebaran_inferensi": {**seb, "gambar_klasifikasi_ada": ada_k, "gambar_regresi_ada": ada_r},
        "kelatenan": latensi(a.masukan, a.masukan),
        "ota": ota(a.masukan, a.masukan),
        "pembandingan": pemb,
        "alarm_terbaru": baca(a.masukan, "11_alarm_terbaru"),
    }
    os.makedirs(os.path.dirname(a.keluar) or ".", exist_ok=True)
    with open(a.keluar, "w", encoding="utf-8") as f:
        json.dump(hasil, f, indent=1, sort_keys=True, ensure_ascii=False)
        f.write("\n")
    print(f"stat.json: {hasil['metadata']['baris_inferensi']}, {pemb['jumlah_pembandingan']} uji", file=sys.stderr)


if __name__ == "__main__":
    main()
