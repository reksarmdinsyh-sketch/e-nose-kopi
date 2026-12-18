# T-STA-02 — hitungan manual vs laporan

- Periode: 2026-12-17T15:00:00Z – 2026-12-17T17:00:00Z
- Data sintetis disertakan: tidak
- PDF diperiksa: `laporan_20261217.pdf`
- Hitungan manual: pustaka standar Python saja, dari `dat/kueri_*.tsv` dan `dat/*.dat`; persentil = interpolasi linear antar-titik terurut.

| Butir | Hitungan manual | stat.json | nilai.tex | Ada di PDF | Hasil |
|---|---|---|---|---|---|
| pesan masuk (Σ penerimaan_jam.dat) | 2.966 | 2966.0 | 2.966 | ya | cocok |
| pesan diterima | 2.963 | 2963.0 | 2.963 | ya | cocok |
| pesan ditolak | 0 | 0.0 | 0 | ya | cocok |
| pesan duplikat | 3 | 3.0 | 3 | ya | cocok |
| laju penolakan (%) | 0,00 | 0.0 | 0,00 | - | cocok |
| laju duplikat (%) | 0,10 | 0.1011 | 0,10 | - | cocok |
| jumlah jam utuh | 2 | 2.0 | - | - | cocok |
| latensi n | 2.359 | 2359.0 | 2.359 | ya | cocok |
| latensi median (ms) | 1.058,00 | 1058.0 | 1.058,00 | ya | cocok |
| latensi p95 (ms) | 1.763,00 | 1763.0 | 1.763,00 | ya | cocok |
| latensi maks (ms) | 5.484,00 | 5484.0 | 5.484,00 | ya | cocok |
| latensi negatif | 0 | 0.0 | 0 | ya | cocok |
| n klasifikasi g07-b01 | 2.904 | 2904.0 | - | - | cocok |
|   frekuensi g07-b01 ace-0.1 | 362 | 362.0 | - | - | cocok |
|   frekuensi g07-b01 ace-0.1-eth-0.3 | 362 | 362.0 | - | - | cocok |
|   frekuensi g07-b01 ace-0.3 | 364 | 364.0 | - | - | cocok |
|   frekuensi g07-b01 ace-1-eth-0.1 | 725 | 725.0 | - | - | cocok |
|   frekuensi g07-b01 eth-0.1 | 363 | 363.0 | - | - | cocok |
|   frekuensi g07-b01 eth-1 | 728 | 728.0 | - | - | cocok |
|   proporsi .dat g07-b01 ace-0.1 | 0,124656 | 0.124656 | - | - | cocok |
|   proporsi .dat g07-b01 ace-0.1-eth-0.3 | 0,124656 | 0.124656 | - | - | cocok |
|   proporsi .dat g07-b01 ace-0.3 | 0,125344 | 0.125344 | - | - | cocok |
|   proporsi .dat g07-b01 ace-1-eth-0.1 | 0,249656 | 0.249656 | - | - | cocok |
|   proporsi .dat g07-b01 eth-0.1 | 0,125000 | 0.125 | - | - | cocok |
|   proporsi .dat g07-b01 eth-1 | 0,250689 | 0.250689 | - | - | cocok |
| baris inferensi total | 2.904 | 2904.0 | 2.904 | ya | cocok |
| proporsi daring g07-b01 (dari detik, dibulatkan 0,1 s) | 0,6206 | 0.620586 | - | - | cocok |
|   = nilai di ketersediaan.dat | 0,620586 | 0.620586 | - | - | cocok |

**Kesimpulan:** 28 dari 28 butir cocok — LULUS.
