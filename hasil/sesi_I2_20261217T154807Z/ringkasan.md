# Sesi integrasi I2 — g07-b01

- Jendela rekaman (UTC): 2026-12-17T15:48:07Z – 2026-12-17T16:19:07Z (31.0 menit)
- Rekaman mentah: `rekaman.jsonl` (SHA-256 `c6a3a1b2e296d3c17668bb039d57d1f9bf51d85f24eecf26789ae363208ff3f8`)
- Pencatat tersambung 1 kali, terputus 1 kali
- Keadaan perangkat di platform saat selesai: online, firmware 1.1.1

| Topik | QoS | Terlihat di broker | msg_id unik | Ulangan msg_id | Tersimpan di DB | Ditolak (surat mati) | Selisih* |
|---|---|---|---|---|---|---|---|
| `telemetry/inference` | 1 | 1843 | 1841 | 2 | 1846 | 0 (0) | -5 |
| `telemetry/raw` | 0 | 0 | 0 | 0 | 0 | 0 (0) | 0 |
| `telemetry/health` | 1 | 31 | 31 | 0 | 31 | 0 (0) | 0 |
| `event/alarm` | 1 | 0 | 0 | 0 | 0 | 0 (0) | 0 |
| `state/online` | 1 | 0 | 0 | 0 | 0 | 0 (0) | 0 |
| `ota/status` | 1 | 0 | 0 | 0 | 0 | 0 (0) | 0 |
| `ota/ack` | 1 | 0 | 0 | 0 | 0 | 0 (0) | 0 |

*Selisih = terlihat − ulangan msg_id − tersimpan − ditolak. Nilai 0 berarti setiap pesan yang tiba di broker
tercatat tepat satu kali (disimpan atau ditolak beralasan). Nilai positif: pesan tiba di broker tetapi tidak
tercatat (mis. platform sempat putus); nilai negatif: platform menerima pesan di luar jendela rekaman.

Pesan `telemetry/raw` memakai QoS 0: pesan yang hilang antara papan dan broker tidak terlihat oleh
pencatat maupun platform. Selisih itu hanya terlihat dengan membandingkan jumlah yang DITERBITKAN 5A
(diisi di berita acara).

Salinan *retained* yang diterima pencatat saat berlangganan (terbit sebelum jendela, tidak dihitung): `state/online` 1
