# Bukti server 15 Desember 2026 (VM Azure `enose-vm`, MySQL 8.0.46)

| Berkas | Uji | Hasil |
|---|---|---|
| `uji_volume_db.log` | T-DB-03: 200.000 baris inferensi sintetis, 13 kueri × jendela 1 jam / 24 jam / 7 hari | LULUS — jendela 1 jam ≤ 25 ms (indeks waktu), 24 jam ≤ 291 ms, 7 hari ≤ 5,2 s (pindai penuh, rencana termurah saat hampir seluruh tabel terpakai); dasbor D3 ≤ 23 ms |

Disalin dari keluaran terminal VM (`python3 platform/alat_uji/uji_volume.py --n 200000`).

Kejadian lain hari ini (tanpa berkas): papan 5A `g07-b01` tersambung dengan sandi baru;
1.372 pesan inferensi yang ditolak karena titik di `label` diproses ulang dari surat mati
setelah pola label dilonggarkan (`POST /api/surat-mati/proses-ulang`): 1.372 diterima, 0 tetap ditolak.
