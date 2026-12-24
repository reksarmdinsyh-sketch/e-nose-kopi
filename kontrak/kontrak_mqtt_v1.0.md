# Kontrak Topik dan Muatan MQTT — v1.0 (DIBEKUKAN 15 Desember 2026)

| Butir | Isi |
|---|---|
| Status | **BERLAKU — v1.0 dibekukan 15 Desember 2026 (sesi I1)**. Disusun 5C, jawaban dan persetujuan 5A tercatat di §11. Perubahan berikutnya hanya lewat §9. |
| Dasar | Panduan Penugasan IoT 5A & 5C, Lampiran A dan Bagian 9 |
| Pengusul 5C | Reksa Putra Armediansyah (Kelompok 7) |
| Penyetuju 5A | Yusuf (Kelompok 7 kelas 5A) |
| Tenant kelompok | `kel-07` (Kelompok 7; ditetapkan internal karena dosen tidak menentukan; dipakai 5A sejak 11 Des 2026) |
| Perangkat | `g07-b01` = papan Kelompok 7, device 1 |

Nilai yang masih bertanda **(usulan)** adalah angka yang diajukan 5C dan tidak
ditolak 5A saat pembekuan, sehingga ikut berlaku. Sejak pembekuan, perubahan
hanya lewat usulan tertulis (§9).

---

## 1. Pola topik

```
iot5/{tenant}/{device_id}/{kategori}/{subtopik}
```

| Komponen | Bentuk | Aturan |
|---|---|---|
| `iot5` | tetap | Awalan seluruh mata kuliah. |
| `{tenant}` | `^[a-z0-9-]{1,32}$` | Pengenal kelompok/pasangan kelompok. Ditetapkan dosen pada M1. |
| `{device_id}` | `^[a-z0-9-]{3,32}$` | Unik per papan, tidak dipakai ulang. Bentuk: `g{NN}-b{NN}` (grup, board). Kelompok 7: `g07-b01`. |
| `{kategori}` | `telemetry` \| `event` \| `ota` \| `state` | Tidak ada kategori lain tanpa usulan perubahan. |
| `{subtopik}` | lihat §2 | Tetap per kategori. |

## 2. Daftar topik

| Topik | Penerbit | QoS | Retained | Laju maksimum |
|---|---|---|---|---|
| `telemetry/inference` | 5A | 1 | tidak | 1 pesan/detik **(usulan)** |
| `telemetry/raw` | 5A | 0 | tidak | 10 pesan/detik **(usulan)**, ditegakkan di perangkat |
| `telemetry/health` | 5A | 1 | tidak | 1 pesan/menit **(usulan)** |
| `event/alarm` | 5A | 1 | tidak | dipicu kejadian, jeda minimum 10 detik per `jenis` **(usulan)** |
| `ota/status` | 5A | 1 | tidak | dipicu transisi keadaan |
| `ota/ack` | 5A | 1 | tidak | satu per potongan (tanpa pengumpulan pada v1.0) |
| `ota/offer` | 5C | 1 | tidak | dipicu kampanye |
| `ota/chunk` | 5C | 1 | tidak | 20 potongan/detik per perangkat **(usulan)** |
| `state/online` | 5A | 1 | **ya** | saat sambung dan putus |

Konsekuensi QoS yang wajib ditangani (Bagian 9.3 panduan):

- `telemetry/raw` QoS 0 → platform **tidak** memakai deret ini untuk statistik resmi.
- QoS 1 → duplikat mungkin terjadi → platform membuang duplikat berdasarkan
  pasangan `(device_id, msg_id)` dengan batasan keunikan **di basis data**.
- `state/online` retained → saat perangkat dihentikan permanen, pesan retained
  wajib dibersihkan (terbitkan muatan kosong retained ke topik itu).

## 3. Medan bersama

Muatan berformat JSON UTF-8, objek tunggal, ukuran maksimum **4096 byte (usulan)**.

| Medan | Tipe | Wajib di | Keterangan |
|---|---|---|---|
| `schema_version` | string | semua | `"1.0"`. Versi lain ditolak (`versi_tidak_dikenal`). |
| `device_id` | string | semua | Sama dengan komponen topik; beda → `id_tidak_cocok`. |
| `msg_id` | string `^[A-Za-z0-9._:-]{1,64}$` | semua | Unik per perangkat; kunci deduplikasi. Usulan: `{device_id}-{boot_count}-{penghitung}`. |
| `ts` | string ISO 8601 UTC berakhiran `Z` | semua | Mis. `2027-01-15T08:30:00Z` atau dengan milidetik `…08:30:00.123Z`. |
| `ts_sync` | boolean | semua | `false` bila jam belum sinkron. Platform memakai **waktu terima** untuk baris ini. |
| `uptime_ms` | integer ≥ 0 | semua | Lama hidup perangkat. |
| `synthetic` | boolean | semua | `true` hanya untuk penerbit tiruan/uji beban (perangkat `t07-*`). Dikecualikan dari statistik laporan akhir. Papan `g07-b01` selalu `false`, termasuk mode `replay` (D1 = rekaman sensor asli). |
| `fw_version` | string semver | semua kecuali `ota/status`, `ota/ack` | Versi firmware berjalan. Sumber butir D2 dasbor. |
| `mode` | `"replay"` \| `"live"` | semua kecuali `ota/status`, `ota/ack` | Mode operasi perangkat. |

> **Temuan untuk dibahas di M2 — ketidakkonsistenan panduan.**
> Lampiran A.2 menyatakan seluruh muatan wajib memuat sembilan medan, tetapi
> contoh `ota/status` pada Lampiran B.3 tidak memuat `fw_version`, `mode`, dan
> `synthetic`. Usulan 5C: `synthetic` tetap wajib di semua topik (tanpanya data
> uji OTA tidak bisa disaring dari laporan), sedangkan `fw_version` dan `mode`
> opsional pada `ota/status` dan `ota/ack` karena versi sudah ada di
> `fw_version_berjalan`.

## 4. Muatan per topik

Medan tambahan di bawah ini melengkapi §3. Skema mesin-baca yang dipakai
platform untuk validasi ada di `platform/skema/muatan_v1.0.json`; bila ada
perbedaan antara dokumen ini dan berkas skema, **berkas skema yang berlaku**
dan perbedaannya dicatat sebagai temuan.

### 4.1 `telemetry/inference`

| Medan | Tipe | Keterangan |
|---|---|---|
| `model_id` | string `^[A-Za-z0-9._-]{1,32}$` | Mis. `P2-v1`. |
| `model_sha256` | string 64 heksadesimal | Hash berkas bobot. |
| `tugas` | `"klasifikasi"` \| `"regresi"` | |
| `label` | string `^[a-z0-9._-]{1,32}$` atau `null` | `null` untuk regresi. Titik diizinkan untuk label campuran berkadar, mis. `ace-0.1-eth-0.3` (diubah 15 Des atas muatan nyata 5A). |
| `label_idx` | integer ≥ 0 atau `null` | |
| `skor` | array angka atau `null` | Rentang wajar 0–1 per elemen. |
| `nilai` | objek `{gas: angka}` atau `null` | Regresi; kunci gas `^[a-z0-9_]{1,24}$`. |
| `nilai_satuan` | `"ppm"` atau `null` | |
| `latensi_inferensi_us` | integer ≥ 0 | |
| `sumber_cuplikan` | string `^[A-Za-z0-9:_.-]{0,64}$` atau `null` | Mis. `D2:batch08:baris00000`; `null` untuk mode live. |

Aturan: `tugas = klasifikasi` → `label`, `label_idx`, `skor` terisi dan `nilai = null`;
`tugas = regresi` → kebalikannya.

### 4.2 `telemetry/raw`

`kanal` (array string `^s[0-9]{2}$`, tetap selama satu sesi; untuk D1 = `s01`–`s16`
urut naik, satu per sensor), `nilai_adc`
(array integer, panjang sama dengan `kanal`), `nilai_satuan` (`"LSB"`),
`resistansi_kohm` (array angka atau `null`), `suhu_c` (angka atau `null`),
`kelembapan_rh` (angka atau `null`).

### 4.3 `telemetry/health`

`heap_bebas_byte` (integer), `rssi_dbm` (integer), `reconnect_count` (integer),
`publish_gagal_count` (integer), `reset_reason` (string `^[A-Za-z0-9_]{1,32}$`),
`slot_aktif` (`"A"` \| `"B"`).

### 4.4 `event/alarm`

`jenis` — nilai yang diizinkan **(usulan)**: `sensor_di_luar_rentang`,
`ambang_gas`, `pemanasan_belum_selesai`, `heap_rendah`, `publish_gagal_beruntun`,
`inferensi_lambat` (usulan 5A; `nilai_pemicu` = latensi inferensi µs, `ambang` = batas µs).
`tingkat` (`"info"` \| `"peringatan"` \| `"kritis"`), `nilai_pemicu` (angka),
`ambang` (angka), `pesan` (string maks. 160 karakter; **platform membersihkannya
dengan daftar karakter yang diizinkan sebelum ditampilkan**).

### 4.5 `state/online` (retained)

`status` (`"online"` \| `"offline"`), `alasan` (`"boot"` \| `"reconnect"` \|
`"shutdown"` \| `"will"`), `slot_aktif` (`"A"` \| `"B"`).

Tiga keadaan yang dibedakan platform:

| Keadaan di dasbor | Muatan terakhir |
|---|---|
| Daring | `status = online` |
| Luring terberitahu | `status = offline`, `alasan = shutdown` (diterbitkan perangkat sebelum putus) |
| Hilang kontak | `status = offline`, `alasan = will` (diterbitkan broker sebagai pesan wasiat) |

Catatan pesan wasiat: muatannya disusun saat perangkat menyambung, sehingga
`ts`-nya adalah waktu sambung. Platform memakai **waktu terima** untuk baris
dengan `alasan = will`. `msg_id` wasiat wajib baru setiap sambungan, mis.
`{device_id}-will-{boot_count}-{connect_count}`, agar tidak terbuang sebagai duplikat.

### 4.6 `ota/status`, `ota/ack`, `ota/offer`, `ota/chunk`

Diatur di `kontrak_ota_v1.0.md`.

## 5. Aturan validasi di sisi platform

Diperiksa berurutan; aturan pertama yang gagal menentukan alasan.

| Kode | Pemeriksaan | Alasan di surat mati |
|---|---|---|
| V6 | Ukuran > 4096 byte | `terlalu_besar` (tidak diproses sebagian) |
| V0 | Topik tidak cocok pola §1 atau subtopik tidak dikenal | `topik_tidak_dikenal` *(tambahan usulan 5C)* |
| V1 | Bukan JSON sah atau bukan objek | `json_tidak_sah` |
| V2 | `schema_version` tidak dikenal | `versi_tidak_dikenal` |
| V3 | Medan wajib hilang | `medan_hilang` + nama medan |
| V4 | Tipe tidak sesuai | `tipe_salah` + jalur medan |
| V4b | Nilai di luar himpunan/pola yang diizinkan (enum, pola teks) | `nilai_tidak_diizinkan` + jalur medan *(tambahan usulan 5C)* |
| V5 | `device_id` muatan ≠ `device_id` topik | `id_tidak_cocok` |
| V5b | `device_id` belum terdaftar di platform | `perangkat_tidak_terdaftar` *(tambahan usulan 5C)* |
| V7 | `(device_id, msg_id)` sudah ada | **bukan penolakan**: dibuang, dicatat di penghitung duplikat |
| V8 | Nilai numerik di luar rentang wajar (§6) | **disimpan**, ditandai `di_luar_rentang`, dikecualikan dari statistik |

Setiap penolakan disimpan utuh di tabel surat mati beserta alasan, rincian,
waktu terima, topik asal, dan versi skema yang diharapkan.

## 6. Rentang wajar untuk V8 (usulan)

| Medan | Rentang |
|---|---|
| `skor[*]` | 0 – 1 |
| `nilai.*` (ppm) | 0 – 100000 |
| `latensi_inferensi_us` | 0 – 10000000 |
| `nilai_adc[*]` | −32768 – 65535 |
| `resistansi_kohm[*]` | 0 – 100000 |
| `suhu_c` | −40 – 85 |
| `kelembapan_rh` | 0 – 100 |
| `rssi_dbm` | −120 – 0 |

## 7. Satuan

Seluruh satuan tertulis di nama medan (`_ms`, `_us`, `_byte`, `_dbm`, `_c`,
`_rh`, `_kohm`) atau di medan `nilai_satuan`. Waktu selalu UTC.

## 8. Keamanan

- Setiap perangkat punya kredensial MQTT sendiri; hak terbit/langganan dibatasi
  ACL ke `iot5/{tenant}/{device_id}/#`.
- Perangkat **tidak** punya hak terbit ke `ota/offer` dan `ota/chunk`; hanya
  identitas server OTA yang punya.
- Tidak ada kredensial di dalam muatan mana pun.
- TLS tidak dipakai pada v1.0 (keputusan bersama 11 Des 2026; keterbatasan dicatat di kontrak OTA §9).

## 9. Prosedur perubahan

1. Usulan tertulis berisi: medan/topik yang berubah, alasan, versi baru, masa transisi.
2. Disetujui perwakilan kedua kelas, dicatat di §10.
3. Selama masa transisi platform menerima versi lama dan baru; versi lain tetap ditolak.

## 10. Riwayat versi

| Versi | Tanggal | Disetujui oleh | Perubahan |
|---|---|---|---|
| 1.0-draf | 2 Des 2026 | 5C: Kelompok 7 | Draf usulan 5C dari Lampiran A panduan. |
| 1.0-draf | 11 Des 2026 | 5A: Yusuf / 5C: Kelompok 7 | Nilai §5 disepakati: alarm `inferensi_lambat`, JSON ≤ 4096 B, tanpa TLS. |
| 1.0-draf | 15 Des 2026 | 5C: Kelompok 7 | Pola `label` diberi titik (`^[a-z0-9._-]{1,32}$`) atas muatan nyata 5A; 1.372 pesan surat mati diproses ulang. |
| **1.0** | **15 Des 2026** | 5A: Yusuf / 5C: Kelompok 7 | **Dibekukan (I1)**: ketetapan §11. |
| 1.0 + A1 | 17 Des 2026 | 5C: Kelompok 7 / 5A: Yusuf (disetujui lewat Laporan Gabungan, 24 Des 2026) | Amandemen operasional: alamat broker (lihat di bawah). |

### Amandemen operasional A1 — 17 Desember 2026: alamat broker

| Butir | Isi |
|---|---|
| Yang berubah | **Alamat broker saja**: `85.211.192.117:1883` → **`caboose.proxy.rlwy.net:13537`** (TCP proxy Railway ke Mosquitto port 1883). Dasbor: `https://e-nose-kopi-production.up.railway.app` |
| Yang tidak berubah | Topik, nama medan, satuan, tipe, QoS, laju, ACL per perangkat, tanpa TLS — kontrak tetap **v1.0** (`schema_version` tetap `"1.0"`) |
| Alasan | Langganan *Azure for Students* tempat VM berjalan dinonaktifkan 17 Des 2026 (kredit habis), VM tidak dapat dinyalakan. Platform dipindah ke Railway (trial, region Southeast Asia/Singapura): satu kontainer berisi Mosquitto + platform (`deploy/railway/`), MySQL sebagai layanan Railway |
| Masa transisi | Tidak ada: broker lama tidak dapat dijangkau sama sekali |
| Akun | Akun `g07-b01` dibuat ulang dengan sandi baru (dikirim lewat DM pribadi, dicocokkan dengan sidik jari SHA-256) |
| Disetujui | 5C: Kelompok 7 / 5A: Yusuf Febri Andrian, dinyatakan dalam Laporan Akhir Gabungan 5A–5C (Bagian 4.3), ditandatangani 24 Des 2026 |


## 11. Ketetapan pembekuan (I1, 15 Desember 2026)

Jawaban 5A atas butir terbuka, dicatat apa adanya:

| Butir | Ketetapan |
|---|---|
| Tugas model | **P1, klasifikasi 12 kelas gas** pada dataset D1 (UCI *Gas sensor array under flow modulation*). `tugas = "klasifikasi"`, `model_id = "P1-v1"`, `nilai` dan `nilai_satuan` selalu `null`. Label = nama kelas D1, mis. `ace-0.1`, `ace-0.1-eth-0.3`, `eth-1`. |
| Masukan model | 432 fitur, urutan sama dengan kolom `features.csv` D1: `S1_max`…`S16_max` (16), `S1_r1_Alf`…`S16_r13_Alf` (208), `S1_r1_Ahf`…`S16_r13_Ahf` (208). |
| Kanal `telemetry/raw` | 16 sensor `s01`–`s16` urut naik. **Mode `replay` tidak menerbitkan `telemetry/raw`** (hanya hasil inferensi). Bila kelak ada mode `live`, daftar kanal mengikuti ketentuan dosen dan dikabarkan 5A sebelum dipakai (perubahan lewat §9). |
| `synthetic` | Papan `g07-b01` selalu `false`; D1 rekaman sensor asli yang diputar ulang (`mode = "replay"`). `true` hanya untuk perangkat tiruan `t07-*` dari skrip uji. |
| OTA | Lihat kontrak OTA §11. |
