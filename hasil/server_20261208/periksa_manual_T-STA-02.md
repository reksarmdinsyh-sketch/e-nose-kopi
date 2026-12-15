# T-STA-02 — hitungan manual vs laporan

- Periode: 2026-12-08T09:00:00Z – 2026-12-08T10:00:00Z
- Data sintetis disertakan: ya (BUKAN laporan resmi)
- PDF diperiksa: `laporan_20261208.pdf`
- Hitungan manual: pustaka standar Python saja, dari `dat/kueri_*.tsv` dan `dat/*.dat`; persentil = interpolasi linear antar-titik terurut.

| Butir | Hitungan manual | stat.json | nilai.tex | Ada di PDF | Hasil |
|---|---|---|---|---|---|
| pesan masuk (Σ penerimaan_jam.dat) | 4.568 | 4568.0 | 4.568 | ya | cocok |
| pesan diterima | 4.518 | 4518.0 | 4.518 | ya | cocok |
| pesan ditolak | 10 | 10.0 | 10 | ya | cocok |
| pesan duplikat | 40 | 40.0 | 40 | ya | cocok |
| laju penolakan (%) | 0,22 | 0.2189 | 0,22 | - | cocok |
| laju duplikat (%) | 0,88 | 0.8757 | 0,88 | - | cocok |
| jumlah jam utuh | 1 | 1.0 | - | - | cocok |
| latensi n | 2.100 | 2100.0 | 2.100 | ya | cocok |
| latensi median (ms) | 41,00 | 41.0 | 41,00 | ya | cocok |
| latensi p95 (ms) | 3.454,15 | 3454.15 | 3.454,15 | ya | cocok |
| latensi maks (ms) | 5.339,00 | 5339.0 | 5.339,00 | ya | cocok |
| latensi negatif | 0 | 0.0 | 0 | ya | cocok |
| n klasifikasi t07-b01 | 900 | 900.0 | - | - | cocok |
|   frekuensi t07-b01 amonia | 178 | 178.0 | - | - | cocok |
|   frekuensi t07-b01 asetaldehida | 138 | 138.0 | - | - | cocok |
|   frekuensi t07-b01 aseton | 157 | 157.0 | - | - | cocok |
|   frekuensi t07-b01 etanol | 129 | 129.0 | - | - | cocok |
|   frekuensi t07-b01 etilena | 149 | 149.0 | - | - | cocok |
|   frekuensi t07-b01 toluena | 149 | 149.0 | - | - | cocok |
| n klasifikasi t07-b02 | 1.200 | 1200.0 | - | - | cocok |
|   frekuensi t07-b02 amonia | 140 | 140.0 | - | - | cocok |
|   frekuensi t07-b02 asetaldehida | 150 | 150.0 | - | - | cocok |
|   frekuensi t07-b02 aseton | 141 | 141.0 | - | - | cocok |
|   frekuensi t07-b02 etanol | 467 | 467.0 | - | - | cocok |
|   frekuensi t07-b02 etilena | 147 | 147.0 | - | - | cocok |
|   frekuensi t07-b02 toluena | 155 | 155.0 | - | - | cocok |
|   proporsi .dat t07-b01 amonia | 0,197778 | 0.197778 | - | - | cocok |
|   proporsi .dat t07-b01 asetaldehida | 0,153333 | 0.153333 | - | - | cocok |
|   proporsi .dat t07-b01 aseton | 0,174444 | 0.174444 | - | - | cocok |
|   proporsi .dat t07-b01 etanol | 0,143333 | 0.143333 | - | - | cocok |
|   proporsi .dat t07-b01 etilena | 0,165556 | 0.165556 | - | - | cocok |
|   proporsi .dat t07-b01 toluena | 0,165556 | 0.165556 | - | - | cocok |
|   proporsi .dat t07-b02 amonia | 0,116667 | 0.116667 | - | - | cocok |
|   proporsi .dat t07-b02 asetaldehida | 0,125000 | 0.125 | - | - | cocok |
|   proporsi .dat t07-b02 aseton | 0,117500 | 0.1175 | - | - | cocok |
|   proporsi .dat t07-b02 etanol | 0,389167 | 0.389167 | - | - | cocok |
|   proporsi .dat t07-b02 etilena | 0,122500 | 0.1225 | - | - | cocok |
|   proporsi .dat t07-b02 toluena | 0,129167 | 0.129167 | - | - | cocok |
| baris inferensi total | 2.100 | 2100.0 | 2.100 | ya | cocok |
| proporsi daring t07-b01 (dari detik, dibulatkan 0,1 s) | 0,8015 | 0.801467 | - | - | cocok |
|   = nilai di ketersediaan.dat | 0,801467 | 0.801467 | - | - | cocok |
| proporsi daring t07-b02 (dari detik, dibulatkan 0,1 s) | 0,8015 | 0.801467 | - | - | cocok |
|   = nilai di ketersediaan.dat | 0,801467 | 0.801467 | - | - | cocok |
| proporsi daring t07-ota (dari detik, dibulatkan 0,1 s) | 0,1445 | 0.144483 | - | - | cocok |
|   = nilai di ketersediaan.dat | 0,144483 | 0.144483 | - | - | cocok |

**Kesimpulan:** 45 dari 45 butir cocok — LULUS.
