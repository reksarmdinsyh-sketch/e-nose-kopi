# Kontrak Manifes dan Protokol OTA — v1.0 (DIBEKUKAN 15 Desember 2026)

| Butir | Isi |
|---|---|
| Status | **BERLAKU — v1.0 dibekukan 15 Desember 2026 (sesi I1)**. Ketetapan 5A di §11. |
| Dasar | Panduan Penugasan IoT 5A & 5C, Bagian 10 dan Lampiran B |
| Topik | `iot5/{tenant}/{device_id}/ota/{offer,chunk,status,ack}` |

Pembaruan dikirim **seluruhnya lewat MQTT** (manifes di `ota/offer`, biner di
`ota/chunk`). Tidak ada unduhan HTTP. Integritas diverifikasi dengan **SHA-256**.

---

## 1. Alur

```
5C: unggah biner ke registri ──► buat kampanye ──► terbitkan manifes ke ota/offer
5A:                                                  IDLE → OFFERED (periksa manifes)
5A:                                                  → DOWNLOADING (hapus slot pasif)
5C: melihat DOWNLOADING di ota/status ──► terbitkan potongan ota/chunk (laju dibatasi)
5A: tulis potongan ke offset seq × chunk_size_byte, kirim ota/ack per potongan
5C: kirim ulang potongan yang belum di-ack / ack gagal (maks. 3 putaran)
5A: → VERIFYING (SHA-256 seluruh biner) → READY_TO_BOOT → REBOOTING
5A: → SELF_TEST → CONFIRMED            (berhasil)
                → ROLLED_BACK → CONFIRMED(alasan rollback_selesai)   (gagal sesudah boot)
5A: → FAILED → IDLE                    (gagal sebelum boot; slot aktif tidak disentuh)
```

## 2. Manifes (`ota/offer`, diterbitkan 5C, QoS 1, tidak retained)

```json
{
  "schema_version": "1.0",
  "campaign_id": "ota-20270115-01",
  "device_id": "g07-b01",
  "ts": "2027-01-15T08:30:00Z",
  "fw_version": "1.2.0",
  "fw_version_code": 10200,
  "fw_sha256": "<64 heksadesimal>",
  "fw_size_byte": 1048576,
  "fw_crc32": 3735928559,
  "chunk_size_byte": 2048,
  "chunk_count": 512,
  "chunk_encoding": "base64",
  "min_fw_version_code": 0,
  "allow_downgrade": false,
  "timeout_unduh_s": 300,
  "timeout_self_test_s": 90,
  "catatan": "teks pendek dari registri, sudah dibersihkan"
}
```

| Medan | Pemeriksaan wajib di perangkat (5A) | Alasan gagal |
|---|---|---|
| `campaign_id` | Disimpan dan diulang di setiap `ota/status` dan `ota/ack`. | — |
| `fw_version_code` | Harus > versi berjalan, kecuali `allow_downgrade = true`. | `versi_turun` |
| `fw_sha256` | Dicocokkan setelah seluruh potongan tertulis, sebelum slot ditandai dapat di-boot. | `hash_tidak_cocok` |
| `fw_crc32` | **Pelengkap, bukan pengganti SHA-256.** CRC32 IEEE seluruh biner (bilangan bulat), untuk pustaka yang meminta CRC di awal, mis. `esp-hal-ota` (`ota_begin(size, crc)`). Pemeriksaan yang menentukan tetap `fw_sha256`. | — |
| `fw_size_byte` | Harus muat di slot pasif (papan 5A: **≤ 4.194.304 byte**); slot pasif tidak dihapus bila tidak muat. Registri 5C menolak unggahan yang lebih besar. | `ukuran_melebihi_slot` |
| `chunk_count` | Jumlah potongan diterima harus tepat sama sebelum tenggat. | `unduh_tidak_lengkap` |
| `min_fw_version_code` | Versi berjalan tidak boleh lebih rendah. | `manifes_tidak_sah` |
| `timeout_unduh_s` | Pewaktu mulai saat masuk DOWNLOADING. | `unduh_tidak_lengkap` |
| `timeout_self_test_s` | Pewaktu mulai saat masuk SELF_TEST; habis → ROLLED_BACK. | `self_test_timeout` |

`fw_version_code` diusulkan = `MAJOR×10000 + MINOR×100 + PATCH` (mis. `1.2.0` → `10200`).

**Nilai yang diusulkan:** `chunk_size_byte = 2048` (usulan 5A; base64 ≈ 2,7 KB, ±3 KB per pesan),
laju 20 potongan/detik per perangkat, `timeout_unduh_s = 300`,
`timeout_self_test_s = 90` (usulan 5A: sambung Wi-Fi + MQTT setelah boot
butuh 30–40 s, sehingga 60 s terlalu mepet). Firmware 5A Kelompok 7 memakai penyangga MQTT
12288 byte (`MQTT_BUF_SIZE`, `firmware/src/main.rs` repo Coffee-Enose-IoT-Project),
jadi satu pesan potongan (±3 KB) diperkirakan muat; belum diuji di papan.

## 3. Potongan (`ota/chunk`, diterbitkan 5C, QoS 1)

```json
{
  "schema_version": "1.0",
  "campaign_id": "ota-20270115-01",
  "device_id": "g07-b01",
  "seq": 0,
  "total": 512,
  "data": "<base64>",
  "chunk_sha256": "<64 heksadesimal, hash byte mentah potongan ini>"
}
```

- `seq` mulai dari 0. Potongan terakhir boleh lebih pendek dari `chunk_size_byte`.
- Penulisan **wajib idempoten** (diuji pada T-OTA-07). Papan 5A memakai **cara 1 (offset)**
  (ketetapan §11). Dua cara yang sah:
  1. **Tulis ke offset `seq × chunk_size_byte`**: potongan ganda menimpa dirinya
     sendiri, potongan boleh tidak berurutan.
  2. **Terima berurutan** (untuk pustaka penulis berurutan seperti `esp-hal-ota`):
     perangkat menyimpan `seq_berikut`. `seq == seq_berikut` → tulis, perbarui
     SHA-256 berjalan, ack `diterima: true`. `seq < seq_berikut` → duplikat,
     **tidak ditulis ulang**, ack `diterima: true`. `seq > seq_berikut` → belum
     waktunya, tidak ditulis, ack `diterima: false`; server mengirim ulang
     potongan yang belum diterima secara berurutan pada putaran berikutnya.

## 4. Konfirmasi potongan (`ota/ack`, diterbitkan 5A, QoS 1)

```json
{
  "schema_version": "1.0",
  "device_id": "g07-b01",
  "msg_id": "g07-b01-ack-000123",
  "ts": "2027-01-15T08:30:01Z",
  "ts_sync": true,
  "uptime_ms": 123456,
  "synthetic": false,
  "campaign_id": "ota-20270115-01",
  "seq": 0,
  "diterima": true,
  "chunk_hash_cocok": true
}
```

v1.0: satu ack per potongan (tanpa pengumpulan). Server mengirim ulang potongan
yang belum di-ack atau yang `chunk_hash_cocok = false`, maksimum **3 putaran**
(usulan), dengan jeda 5 detik setelah setiap putaran.

## 5. Status (`ota/status`, diterbitkan 5A, QoS 1)

```json
{
  "schema_version": "1.0",
  "device_id": "g07-b01",
  "msg_id": "g07-b01-ota-000000001",
  "ts": "2027-01-15T08:30:00Z",
  "ts_sync": true,
  "uptime_ms": 0,
  "synthetic": false,
  "campaign_id": "ota-20270115-01",
  "state": "DOWNLOADING",
  "state_sebelumnya": "OFFERED",
  "alasan": null,
  "chunk_diterima": 0,
  "chunk_total": 512,
  "fw_version_berjalan": "1.1.0",
  "fw_version_sasaran": "1.2.0",
  "slot_aktif": "A",
  "slot_sasaran": "B"
}
```

`campaign_id` boleh `null` hanya pada `IDLE` saat boot. `chunk_diterima`
dilaporkan berkala selama DOWNLOADING (usulan: tiap 5 % atau tiap 5 detik).

### Nilai `state` dan `alasan` yang diizinkan

| state | Kapan | alasan |
|---|---|---|
| `IDLE` | boot, setelah kampanye selesai | `null`, `kampanye_selesai`, `kampanye_dibatalkan` |
| `OFFERED` | manifes diterima, sedang diperiksa | `null` |
| `DOWNLOADING` | pemeriksaan manifes lulus | `null` |
| `VERIFYING` | seluruh potongan diterima | `null` |
| `READY_TO_BOOT` | hash cocok, slot ditandai | `null` |
| `REBOOTING` | tepat sebelum restart | `null` |
| `SELF_TEST` | boot pertama dari slot baru | `null` |
| `CONFIRMED` | uji mandiri lulus | `null`, `rollback_selesai` |
| `FAILED` | gagal sebelum boot | `manifes_tidak_sah`, `versi_turun`, `ukuran_melebihi_slot`, `unduh_tidak_lengkap`, `hash_tidak_cocok`, `tulis_flash_gagal` |
| `ROLLED_BACK` | gagal sesudah boot | `self_test_gagal`, `self_test_timeout`, `boot_gagal_watchdog` |

## 6. Uji mandiri setelah boot (wajib sebelum CONFIRMED)

1. Satu pembacaan ADC berhasil dan berada di rentang wajar.
2. Satu vektor acuan yang ditanam di firmware menghasilkan keluaran acuan.
3. Wi-Fi + MQTT tersambung dan satu pesan berhasil diterbitkan.

## 7. Tata letak slot

Dua slot aplikasi (A/B) + `otadata`. Slot aktif tidak pernah ditimpa. Ukuran
partisi ditetapkan 5A dari lembar data papan dan dicatat di `firmware/partisi.csv`.

## 8. Tanggung jawab server OTA (5C)

- Registri: versi, `fw_version_code`, SHA-256, ukuran, tanggal unggah, catatan
  perubahan, kanal (`rilis` / `uji`). Firmware bertanda `-failtest` **hanya**
  boleh masuk kanal `uji` dan tidak bisa dipakai kampanye biasa.
- Membangkitkan manifes dari registri; memotong biner; menerbitkan potongan
  dengan pengendalian laju.
- Memantau `ota/status` dan `ota/ack`; menandai perangkat **mandek** bila
  melewati ambang: DOWNLOADING tanpa kemajuan (ack/status) > 60 s atau total
  > `timeout_unduh_s` + 30 s; SELF_TEST > `timeout_self_test_s` + 30 s;
  REBOOTING > `timeout_self_test_s` + 60 s; keadaan lain > 120 s.
- Mencatat riwayat lengkap setiap kampanye, termasuk yang gagal.

### Skenario uji yang dapat dibangkitkan server

Untuk T-OTA-02 dan T-OTA-07, kampanye dapat dibuat dengan `skenario_uji`:

| `skenario_uji` | Perilaku server | Untuk |
|---|---|---|
| `hash_salah` | `fw_sha256` di manifes sengaja dibalik satu digit | T-OTA-02 |
| `potongan_ganda` | setiap potongan dikirim dua kali dan urutan diacak | T-OTA-07 |
| `turun_versi` | manifes versi lebih rendah tetap dikirim (`allow_downgrade = false`) | T-OTA-06 |

Kampanye dengan `skenario_uji` hanya boleh memakai firmware kanal `uji` atau
perangkat bertanda `tiruan`, dan tercatat jelas di registri.

## 9. Keamanan jalur OTA

- Hak terbit ke `ota/offer` dan `ota/chunk` hanya untuk identitas server OTA (ACL broker).
- Hash SHA-256 seluruh biner diperiksa sebelum slot ditandai dapat di-boot.
- Nomor versi monoton; penurunan hanya dengan `allow_downgrade = true`.
- **TLS tidak dipakai pada v1.0** (keputusan bersama 5A–5C, 11 Des 2026): sertifikat
  dan konfigurasi TLS di kedua sisi tidak sempat dipasang dan diuji sebelum tenggat.
  Panduan mewajibkan TLS "bila broker menyediakannya". Risiko lalu lintas tanpa
  enkripsi dikurangi dengan akun per perangkat + ACL, dan dicatat sebagai
  keterbatasan di laporan kedua kelas.
- Tanda tangan asimetris tidak diwajibkan pada v1.0 (nilai tambah bila diterapkan).

## 10. Riwayat versi

| Versi | Tanggal | Disetujui oleh | Perubahan |
|---|---|---|---|
| 1.0-draf | 2 Des 2026 | 5C: Kelompok 7 | Draf usulan 5C dari Lampiran B panduan. |
| 1.0-draf | 11 Des 2026 | 5A: Yusuf / 5C: Kelompok 7 | `chunk_size_byte` 2048, satu ack per potongan, `timeout_unduh_s` 300, `timeout_self_test_s` 90, tanpa TLS. |
| **1.0** | **15 Des 2026** | 5A: Yusuf / 5C: Kelompok 7 | **Dibekukan (I1)**: ketetapan §11. |
| 1.0 + A2 | 19 Des 2026 | 5A: Yusuf (permintaan) / 5C: Kelompok 7 | Amandemen A2 (§12): laju 5 potongan/s, jeda antarputaran 15 s, maksimum 6 putaran, `timeout_unduh_s` 600 untuk kampanye uji. |

## 11. Ketetapan pembekuan (I1, 15 Desember 2026)

| Butir | Ketetapan |
|---|---|
| Potongan | `chunk_size_byte = 2048`, `chunk_encoding = "base64"`, `seq` mulai 0, potongan terakhir boleh lebih pendek. `chunk_sha256` dihitung atas byte asli **sebelum** base64. |
| Cara tulis | **Offset**: papan menulis potongan ke offset `seq × 2048` pada slot OTA yang tidak aktif; potongan ganda tidak merusak hasil. Sesuai teks Lampiran B.2, tanpa penyimpangan. |
| Ack | Satu `ota/ack` QoS 1 per potongan. Bila `diterima` atau `chunk_hash_cocok` bernilai `false`, server mengirim ulang potongan itu, paling banyak 3 putaran. |
| Verifikasi akhir | `fw_sha256` menentukan; `fw_crc32` opsional (tetap dikirim server). |
| Ukuran maksimum | 4.194.304 byte (ukuran slot OTA papan); batas registri 5C diselaraskan (`BATAS_FIRMWARE_BYTE`). |
| Waktu | `timeout_unduh_s` 300, `timeout_self_test_s` 90 (WiFi + MQTT butuh 30–40 s setelah boot). |

## 12. Amandemen A2 (19 Desember 2026, 22:10 WIB)

Diminta 5A setelah kampanye `ota-20261219-04` macet: MQTT papan putus dua kali (±8 s) karena jaringan, dan 11 potongan (seq 400–410) tidak pernah sampai dalam 3 putaran.

| Butir | Sebelum (v1.0) | Sesudah (A2) | Cara diterapkan |
|---|---|---|---|
| Laju kirim | 6 potongan/s (`OTA_LAJU_CHUNK_PER_S`, I3) | **5 potongan/s** | variabel lingkungan Railway |
| Jeda setelah tiap putaran | 5 s | **15 s** | `OTA_JEDA_PUTARAN_S` |
| Putaran maksimum | 3 | **6** | `OTA_MAKS_PUTARAN` |
| `timeout_unduh_s` | 300 | **600** untuk kampanye uji | parameter kampanye (`--timeout-unduh 600`) |

Permintaan 5A untuk mengirim ulang hanya selama papan online belum diterapkan, karena butuh perubahan kode server. Sebagai gantinya dipakai putaran yang lebih banyak dengan jeda yang lebih panjang. Saran 5C ke 5A: pakai `clean_session=false` dengan client id tetap, supaya broker menyimpan potongan QoS 1 selama putus singkat.

Berlaku untuk kampanye `ota-20261219-06` (T-OTA-05) dan `ota-20261219-07` (T-OTA-07). Persetujuan 5A: dinyatakan dalam Laporan Akhir Gabungan 5A–5C (Bagian 4.3), ditandatangani Yusuf Febri Andrian dan Mohammad Eka Jauhar Ismail, 24 Des 2026 (`dok/Laporan_Gabungan_IoT_7A_17C.pdf`).

