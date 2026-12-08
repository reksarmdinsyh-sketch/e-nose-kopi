# Catatan Migrasi: E-Nose Kopi (skema lama) → Panduan IoT5 5A/5C

Proyek lama dibekukan pada tag `skema-lama-enose-kopi`. Tabel ini mencatat apa
yang dipakai ulang, apa yang diganti, dan alasannya mengacu ke panduan.

| Bagian | Skema lama | Sekarang | Alasan (panduan) |
|---|---|---|---|
| Domain data | e-nose kopi 8 sensor, high/low grade | dataset UCI D1–D3 (dikerjakan 5A); platform agnostik terhadap model | Bagian 4 |
| Topik | `enose/<id>/...` | `iot5/{tenant}/{device_id}/{kategori}/{subtopik}` | Lampiran A.1 |
| Muatan | schema `"2.1"`, tanpa `msg_id`/`synthetic`/`mode` | `schema_version "1.0"` + 9 medan wajib | Lampiran A.2 |
| Validasi | parse serde ad hoc; pesan rusak hanya di-log | JSON Schema terdeklarasi, V0–V8, **surat mati** dengan muatan utuh | 11.2, A.4 |
| Deduplikasi | per `seq` inferensi saja | `UNIQUE (device_id, msg_id)` di setiap tabel muatan | 9.3 |
| Penghitung | tidak ada | masuk/diterima/ditolak/duplikat per jam per perangkat | 11.2, D5 |
| Reconnect broker | langganan hanya sekali → backend "basi" setelah broker putus | langganan dipasang ulang setiap ConnAck + sesi persisten | 13.3 I6 |
| Keadaan perangkat | online/offline | daring / luring terberitahu / hilang kontak (wasiat) | 9.4, D1 |
| OTA | HTTP GET `.bin`, CRC32, state bebas | manifes di `ota/offer`, potongan base64 di `ota/chunk`, `ota/ack`, SHA-256, 10 keadaan baku, kirim ulang, deteksi mandek | 10, Lampiran B |
| Registri | paket + assign | registri berversi + kode versi monoton + kanal `uji` untuk `-failtest` + riwayat kampanye gagal | 10.3, 10.4 |
| Hak akses | satu akun broker, port 1883/18083 terbuka tanpa TLS | identitas terpisah ingestion/OTA, ACL per perangkat, TLS 8883 | 9.5, 17.2 |
| Endpoint tulis REST | terbuka | token admin | 17 |
| Laporan | PDF per sesi dari Rust (`printpdf`) | rantai kueri → stat.json → gnuplot → nilai.tex → pdflatex tanpa shell escape | 12, F3 |
| Firmware PlatformIO | dikerjakan 5C | **wilayah 5A** (Rust). Firmware lama hanya boleh dipakai sebagai alat uji | Tabel 1.1, 7 |

Yang dipakai ulang: VM + systemd, Mosquitto, MySQL/MariaDB, bahasa backend Rust
(rumqttc, sqlx, axum), kerangka dasbor React/Tailwind, konsep tulis ke partisi pasif.
