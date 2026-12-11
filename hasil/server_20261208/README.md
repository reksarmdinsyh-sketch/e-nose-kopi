# Bukti uji di server platform (VM Azure `enose-vm`) — 8 Desember 2026

Dijalankan di server yang dipakai bersama 5A: platform `iot5-platform` 1.0.0
(commit `f05e558`, lalu `77c9436`), MySQL 8.0.46, Mosquitto 2.0.18, port REST 8081.
Broker belum memakai TLS dan ACL (butir terbuka).

**Semua data di sini SINTETIS**: dibangkitkan penerbit tiruan (`t07-b01`, `t07-b02`),
uji penolakan/dedup, dan simulator klien OTA (`t07-ota`). Semua muatan bertanda
`"synthetic": true` dan perangkatnya berjenis `tiruan`. Papan 5A (saat itu `g07-b02`, kemudian direvisi menjadi `g07-b01`) belum
mengirim data. Bukti ini membuktikan perilaku **platform 5C** di server sungguhan;
skenario T-OTA-01..07 yang dinilai tetap harus diulang dengan papan 5A.

| Berkas | Uji | Hasil |
|---|---|---|
| `uji_penolakan.log` | T-ING-01..05, T-SEC-01/02 + 4 kasus tambahan | 12/12 LULUS |
| `bukti_dedup.log` | T-MQTT-04: 300 pesan unik, 40 duplikat, 1 pemutusan paksa | 300 baris = 300 pesan unik, LULUS |
| `sim_ota_*.log`, `sim_ota_ringkasan.log` | 8 kampanye OTA lewat simulator klien | 8/8 LULUS |
| `registri_firmware.csv` | T-OTS-03: riwayat registri termasuk kampanye gagal | 9 firmware, 8 kampanye |
| `penerbit_tiruan_konsol.txt` | 2 perangkat tiruan × 900 inferensi (15 menit) | — |
| `laporan/` | uji rantai `jalankan.sh 2026-12-08T09:00:00Z 2026-12-08T10:00:00Z --sertakan-sintetis` | PDF 7 halaman, error=0, T-SEC-02 aman |

Catatan pembacaan `laporan/laporan_20261208.pdf`:
- Kelatenan p95 ≈ 3,5 s dan maksimum ≈ 5,3 s berasal dari pesan uji dedup yang
  tertahan selama pemutusan paksa dan penyambungan ulang (disengaja).
- Diagram kotak regresi kosong karena penerbit tiruan hanya mengirim klasifikasi.
- Uji pembandingan (Cramér V) dihitung atas data acak penerbit tiruan; tidak
  bermakna sebagai hasil, hanya membuktikan jalur uji statistik berjalan.
