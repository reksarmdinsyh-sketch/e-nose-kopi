# Matriks Pengujian Kelas 5C (Lampiran C.2 dan C.3)

**Status resmi** diisi LULUS/GAGAL/BELUM berdasarkan bukti di server bersama 5A.
Kolom **Uji lokal** mencatat hasil di lingkungan uji lokal dengan data sintetis
(`hasil/contoh_sandbox/`). Hasil itu menunjukkan kode siap diuji, tetapi
**bukan** pengganti bukti resmi.

| Kode | Yang diuji | Bukti resmi | Status resmi | Uji lokal (sintetis) |
|---|---|---|---|---|
| T-ING-01 | Bukan JSON → `json_tidak_sah` | `hasil/surat_mati_contoh.csv` | BELUM | LULUS — `contoh_sandbox/uji_penolakan.log` |
| T-ING-02 | Versi skema tidak dikenal → ditolak dan tercatat | `hasil/surat_mati_contoh.csv` | BELUM | LULUS |
| T-ING-03 | Medan wajib hilang → ditolak dengan nama medan | `hasil/surat_mati_contoh.csv` | BELUM | LULUS (`rincian=msg_id`) |
| T-ING-04 | `device_id` muatan ≠ topik → ditolak | `hasil/surat_mati_contoh.csv` | BELUM | LULUS |
| T-ING-05 | Muatan > batas → ditolak tanpa diproses sebagian | `hasil/surat_mati_contoh.csv` | BELUM | LULUS (5487 B > 4096 B) |
| T-MQTT-04 | Dedup QoS 1: baris = pesan unik, sesi diputus | `hasil/bukti_dedup.log` | BELUM | LULUS (300 = 300) |
| T-DB-01 | Batasan keunikan di basis data | `platform/basisdata/skema.sql` (`uq_*_dev_msg`) | BELUM | ada di skema |
| T-DB-02 | `mode`, `synthetic` tersimpan dan dipakai menyaring | `laporan_otomatis/query/*.sql` + `stat.json` | BELUM | penyaring ada di semua kueri |
| T-DB-03 | Kueri agregasi berjendela waktu atas volume data uji | `query/*.sql` + waktu eksekusi | BELUM | belum diukur dengan volume besar |
| T-DSH-01 | Tiga keadaan perangkat terbedakan | tangkapan dasbor + rekaman | BELUM | terlihat (daring/luring terberitahu/hilang kontak) |
| T-DSH-02 | Versi firmware di dasbor dari telemetri | tangkapan dasbor | BELUM | ya (`perangkat.fw_version` dari muatan) |
| T-DSH-03 | Kemajuan OTA per perangkat + deteksi mandek | tangkapan dasbor + rekaman | BELUM | LULUS — `sim_ota_08-mandek.log` |
| T-OTS-01 | Manifes lolos pemeriksaan perangkat | `hasil/registri_firmware.csv` | BELUM | lolos simulator; **perlu papan 5A** |
| T-OTS-02 | Jumlah potongan dan hash total konsisten | keluaran pemotong | BELUM | uji unit `potongan_tersusun_ulang_sama_dengan_hash_utuh` |
| T-OTS-03 | Riwayat kampanye gagal tercatat | `hasil/registri_firmware.csv` | BELUM | ya (6 kampanye gagal/rollback) |
| T-STA-01 | Enam kelompok statistik terisi dari data nyata | `hasil/stat.json` | BELUM | terisi dari data sintetis |
| T-STA-02 | Angka PDF cocok dengan hitungan manual atas `.dat` | perbandingan tertulis | BELUM | belum |
| T-STA-03 | Uji hipotesis lengkap (asumsi, efek, selang) | `dok/laporan.pdf` | BELUM | ya di laporan otomatis sintetis |
| T-REP-01 | Rantai laporan satu perintah | `laporan_otomatis/jalankan.sh` | BELUM | LULUS |
| T-REP-02 | Dua jalan atas periode sama → statistik sama | dua `stat.json` + hash | BELUM | LULUS (hash identik) |
| T-REP-03 | Halaman metadata lengkap | `hasil/laporan_*.pdf` | BELUM | ada |
| T-SEC-01 | Karakter khusus LaTeX tidak merusak PDF | log pembangkitan + PDF | BELUM | LULUS (ditolak pola / dibersihkan + disandikan) |
| T-SEC-02 | Pola perintah shell tidak dieksekusi | log pembangkitan | BELUM | LULUS (berkas penanda tidak tercipta) |
| T-SEC-03 | pdflatex tanpa shell escape | `laporan_otomatis/jalankan.sh` | BELUM | ya (`-no-shell-escape`, `openin_any=p`) |
| T-SEC-04 | Arsip dan riwayat commit bebas kredensial | keluaran pemindaian | **GAGAL** pada riwayat lama — lihat README §7 | rotasi rahasia wajib |

## Integrasi bersama (C.3)

| Kode | Yang diuji | Bukti | Status |
|---|---|---|---|
| I1 | Kontrak diperiksa silang, satu muatan contoh diurai | berita acara I1 | BELUM |
| I2 | Telemetri ≥ 30 menit, selisih dijelaskan dengan angka | berita acara I2 | BELUM |
| I3 | Kampanye OTA berhasil di papan | berita acara I3 | BELUM |
| I4 | Kampanye OTA gagal + rollback di papan | berita acara I4 | BELUM |
| I5 | Laporan PDF atas periode I2–I4, data sintetis tersaring | berita acara I5 + PDF | BELUM |
| I6 | Ketahanan: jaringan putus, broker mati, papan mati paksa | berita acara I6 | BELUM |
