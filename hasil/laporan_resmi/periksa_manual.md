# T-STA-02 — hitungan manual vs laporan

- Periode: 2026-12-17T15:00:00Z – 2026-12-19T16:00:00Z
- Data sintetis disertakan: tidak
- PDF diperiksa: `laporan_20261219.pdf`
- Hitungan manual: pustaka standar Python saja, dari `dat/kueri_*.tsv` dan `dat/*.dat`; persentil = interpolasi linear antar-titik terurut.

| Butir | Hitungan manual | stat.json | nilai.tex | Ada di PDF | Hasil |
|---|---|---|---|---|---|
| pesan masuk (Σ penerimaan_jam.dat) | 14.605 | 14605.0 | 14.605 | ya | cocok |
| pesan diterima | 14.243 | 14243.0 | 14.243 | ya | cocok |
| pesan ditolak | 0 | 0.0 | 0 | ya | cocok |
| pesan duplikat | 362 | 362.0 | 362 | ya | cocok |
| laju penolakan (%) | 0,00 | 0.0 | 0,00 | - | cocok |
| laju duplikat (%) | 2,48 | 2.4786 | 2,48 | - | cocok |
| jumlah jam utuh | 5 | 5.0 | - | - | cocok |
| latensi n | 10.018 | 10018.0 | 10.018 | ya | cocok |
| latensi median (ms) | 1.069,00 | 1069.0 | 1.069,00 | ya | cocok |
| latensi p95 (ms) | 1.821,00 | 1821.0 | 1.821,00 | ya | cocok |
| latensi maks (ms) | 30.611,00 | 30611.0 | 30.611,00 | ya | cocok |
| latensi negatif | 0 | 0.0 | 0 | ya | cocok |
| n klasifikasi g07-b01 | 10.714 | 10714.0 | - | - | cocok |
|   frekuensi g07-b01 ace-0.1 | 1.336 | 1336.0 | - | - | cocok |
|   frekuensi g07-b01 ace-0.1-eth-0.3 | 1.338 | 1338.0 | - | - | cocok |
|   frekuensi g07-b01 ace-0.3 | 1.341 | 1341.0 | - | - | cocok |
|   frekuensi g07-b01 ace-1-eth-0.1 | 2.675 | 2675.0 | - | - | cocok |
|   frekuensi g07-b01 eth-0.1 | 1.340 | 1340.0 | - | - | cocok |
|   frekuensi g07-b01 eth-1 | 2.684 | 2684.0 | - | - | cocok |
|   proporsi .dat g07-b01 ace-0.1 | 0,124697 | 0.124697 | - | - | cocok |
|   proporsi .dat g07-b01 ace-0.1-eth-0.3 | 0,124883 | 0.124883 | - | - | cocok |
|   proporsi .dat g07-b01 ace-0.3 | 0,125163 | 0.125163 | - | - | cocok |
|   proporsi .dat g07-b01 ace-1-eth-0.1 | 0,249673 | 0.249673 | - | - | cocok |
|   proporsi .dat g07-b01 eth-0.1 | 0,125070 | 0.12507 | - | - | cocok |
|   proporsi .dat g07-b01 eth-1 | 0,250513 | 0.250513 | - | - | cocok |
| baris inferensi total | 10.714 | 10714.0 | 10.714 | ya | cocok |
| proporsi daring g07-b01 (dari detik, dibulatkan 0,1 s) | 0,0669 | 0.066871 | - | - | cocok |
|   = nilai di ketersediaan.dat | 0,066871 | 0.066871 | - | - | cocok |

**Kesimpulan:** 28 dari 28 butir cocok — LULUS.
