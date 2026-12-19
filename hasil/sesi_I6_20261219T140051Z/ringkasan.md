# Sesi integrasi I6 — g07-b01

- Jendela rekaman (UTC): 2026-12-19T14:00:51Z – 2026-12-19T14:15:51Z (15.0 menit)
- Rekaman mentah: `rekaman.jsonl` (SHA-256 `787c19e86e96cc4a26fcf5b2b5522ad1c5be4397672be39928a35ec96d093dc8`)
- Pencatat tersambung 1 kali, terputus 1 kali
- Keadaan perangkat di platform saat selesai: online, firmware 1.1.1

| Topik | QoS | Terlihat di broker | msg_id unik | Ulangan msg_id | Tersimpan di DB | Ditolak (surat mati) | Selisih* |
|---|---|---|---|---|---|---|---|
| `telemetry/inference` | 1 | 582 | 582 | 0 | 587 | 0 (0) | -5 |
| `telemetry/raw` | 0 | 0 | 0 | 0 | 0 | 0 (0) | 0 |
| `telemetry/health` | 1 | 11 | 11 | 0 | 11 | 0 (0) | 0 |
| `event/alarm` | 1 | 2 | 2 | 0 | 2 | 0 (0) | 0 |
| `state/online` | 1 | 8 | 6 | 2 | 6 | 0 (0) | 0 |
| `ota/status` | 1 | 4 | 4 | 0 | 4 | 0 (0) | 0 |
| `ota/ack` | 1 | 0 | 0 | 0 | 0 | 0 (0) | 0 |

*Selisih = terlihat − ulangan msg_id − tersimpan − ditolak. Nilai 0 berarti setiap pesan yang tiba di broker
tercatat tepat satu kali (disimpan atau ditolak beralasan). Nilai positif: pesan tiba di broker tetapi tidak
tercatat (mis. platform sempat putus); nilai negatif: platform menerima pesan di luar jendela rekaman.

Pesan `telemetry/raw` memakai QoS 0: pesan yang hilang antara papan dan broker tidak terlihat oleh
pencatat maupun platform. Selisih itu hanya terlihat dengan membandingkan jumlah yang DITERBITKAN 5A
(diisi di berita acara).

Salinan *retained* yang diterima pencatat saat berlangganan (terbit sebelum jendela, tidak dihitung): `state/online` 1
