-- skema.sql — skema KUMULATIF (hasil menerapkan seluruh migrasi/ berurutan).
-- Jangan diedit langsung: ubah lewat berkas migrasi baru, lalu salin ulang.

-- =====================================================================
-- 001_skema_awal.sql — skema basis data platform IoT5 Kelas 5C (kontrak v1.0)
-- MySQL 8 / MariaDB 10.6+. Idempoten (CREATE TABLE IF NOT EXISTS).
--
-- Prinsip rancangan (Bagian 11.3 panduan):
--   * Tabel telemetri bervolume tinggi DIPISAH dari tabel kejadian.
--   * Setiap tabel muatan menyimpan schema_version, mode, synthetic apa
--     adanya, karena ketiganya dipakai menyaring data saat pelaporan.
--   * Deduplikasi QoS 1 ditegakkan oleh BASIS DATA: UNIQUE (device_id, msg_id).
--     Dua proses ingestion yang berjalan bersamaan tetap tidak bisa
--     menyimpan pesan yang sama dua kali (pemeriksaan di kode saja tidak
--     aman terhadap race condition).
--   * ts_efektif = ts perangkat bila ts_sync = 1, selain itu waktu terima
--     platform (Lampiran A.2). Semua kueri berjendela waktu memakai kolom ini.
--
-- Alasan setiap indeks ditulis di sampingnya.
-- =====================================================================

-- ---------------------------------------------------------------------
-- Perangkat terdaftar (D1, D2). Pesan dari device_id yang tidak ada di
-- sini ditolak ke surat mati dengan alasan perangkat_tidak_terdaftar.
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS perangkat (
  device_id            VARCHAR(32)  NOT NULL PRIMARY KEY,
  tenant               VARCHAR(32)  NOT NULL,
  jenis                ENUM('fisik','tiruan') NOT NULL DEFAULT 'fisik',
  keterangan           VARCHAR(120) NULL,
  didaftarkan_pada     DATETIME(3)  NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
  terakhir_terlihat    DATETIME(3)  NULL,
  -- D2: versi firmware diambil dari TELEMETRI, bukan dari catatan unggahan.
  fw_version           VARCHAR(40)  NULL,
  fw_dilaporkan_pada   DATETIME(3)  NULL,
  mode_terakhir        ENUM('replay','live') NULL,
  slot_aktif           ENUM('A','B') NULL,
  -- D1: tiga keadaan + belum_diketahui (belum pernah ada state/online).
  status_online        ENUM('online','offline_terkendali','hilang_kontak','belum_diketahui')
                       NOT NULL DEFAULT 'belum_diketahui',
  status_alasan        VARCHAR(16)  NULL,
  status_sejak         DATETIME(3)  NULL,
  INDEX idx_perangkat_tenant (tenant)              -- daftar perangkat per kelompok
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- TELEMETRI (volume tinggi)
-- Kolom inti diulang di setiap tabel muatan agar setiap baris dapat
-- disaring tanpa join (synthetic, mode, schema_version, di_luar_rentang).
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS telemetri_inferensi (
  id                   BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  device_id            VARCHAR(32)  NOT NULL,
  tenant               VARCHAR(32)  NOT NULL,
  msg_id               VARCHAR(64)  NOT NULL,
  schema_version       VARCHAR(8)   NOT NULL,
  ts_perangkat         DATETIME(3)  NOT NULL,
  ts_sync              BOOLEAN      NOT NULL,
  ts_terima            DATETIME(3)  NOT NULL,
  ts_efektif           DATETIME(3)  NOT NULL,
  uptime_ms            BIGINT UNSIGNED NOT NULL,
  fw_version           VARCHAR(40)  NOT NULL,
  mode                 ENUM('replay','live') NOT NULL,
  synthetic            BOOLEAN      NOT NULL,
  di_luar_rentang      BOOLEAN      NOT NULL DEFAULT FALSE,
  catatan_rentang      VARCHAR(255) NULL,
  model_id             VARCHAR(32)  NOT NULL,
  model_sha256         CHAR(64)     NOT NULL,
  tugas                ENUM('klasifikasi','regresi') NOT NULL,
  label                VARCHAR(32)  NULL,
  label_idx            INT UNSIGNED NULL,
  skor                 JSON         NULL,
  nilai                JSON         NULL,
  nilai_satuan         VARCHAR(8)   NULL,
  latensi_inferensi_us BIGINT UNSIGNED NOT NULL,
  sumber_cuplikan      VARCHAR(64)  NULL,
  UNIQUE KEY uq_inf_dev_msg (device_id, msg_id),            -- deduplikasi QoS 1 (V7)
  INDEX idx_inf_dev_ts (device_id, ts_efektif),             -- D3: deret per perangkat + rentang waktu
  INDEX idx_inf_ts_saring (ts_efektif, synthetic, mode)     -- laporan: periode + penyaring
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS telemetri_raw (
  id                   BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  device_id            VARCHAR(32)  NOT NULL,
  tenant               VARCHAR(32)  NOT NULL,
  msg_id               VARCHAR(64)  NOT NULL,
  schema_version       VARCHAR(8)   NOT NULL,
  ts_perangkat         DATETIME(3)  NOT NULL,
  ts_sync              BOOLEAN      NOT NULL,
  ts_terima            DATETIME(3)  NOT NULL,
  ts_efektif           DATETIME(3)  NOT NULL,
  uptime_ms            BIGINT UNSIGNED NOT NULL,
  fw_version           VARCHAR(40)  NOT NULL,
  mode                 ENUM('replay','live') NOT NULL,
  synthetic            BOOLEAN      NOT NULL,
  di_luar_rentang      BOOLEAN      NOT NULL DEFAULT FALSE,
  catatan_rentang      VARCHAR(255) NULL,
  kanal                JSON         NOT NULL,
  nilai_adc            JSON         NOT NULL,
  nilai_satuan         VARCHAR(8)   NOT NULL,
  resistansi_kohm      JSON         NULL,
  suhu_c               DOUBLE       NULL,
  kelembapan_rh        DOUBLE       NULL,
  UNIQUE KEY uq_raw_dev_msg (device_id, msg_id),            -- deduplikasi
  INDEX idx_raw_dev_ts (device_id, ts_efektif)              -- penelusuran per perangkat
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS telemetri_health (
  id                   BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  device_id            VARCHAR(32)  NOT NULL,
  tenant               VARCHAR(32)  NOT NULL,
  msg_id               VARCHAR(64)  NOT NULL,
  schema_version       VARCHAR(8)   NOT NULL,
  ts_perangkat         DATETIME(3)  NOT NULL,
  ts_sync              BOOLEAN      NOT NULL,
  ts_terima            DATETIME(3)  NOT NULL,
  ts_efektif           DATETIME(3)  NOT NULL,
  uptime_ms            BIGINT UNSIGNED NOT NULL,
  fw_version           VARCHAR(40)  NOT NULL,
  mode                 ENUM('replay','live') NOT NULL,
  synthetic            BOOLEAN      NOT NULL,
  di_luar_rentang      BOOLEAN      NOT NULL DEFAULT FALSE,
  catatan_rentang      VARCHAR(255) NULL,
  heap_bebas_byte      BIGINT UNSIGNED NOT NULL,
  rssi_dbm             INT          NOT NULL,
  reconnect_count      INT UNSIGNED NOT NULL,
  publish_gagal_count  INT UNSIGNED NOT NULL,
  reset_reason         VARCHAR(32)  NOT NULL,
  slot_aktif           ENUM('A','B') NOT NULL,
  UNIQUE KEY uq_hlt_dev_msg (device_id, msg_id),            -- deduplikasi
  INDEX idx_hlt_dev_ts (device_id, ts_efektif)              -- dasbor: kesehatan terakhir per perangkat
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- KEJADIAN (volume rendah)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS kejadian_alarm (
  id                   BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  device_id            VARCHAR(32)  NOT NULL,
  tenant               VARCHAR(32)  NOT NULL,
  msg_id               VARCHAR(64)  NOT NULL,
  schema_version       VARCHAR(8)   NOT NULL,
  ts_perangkat         DATETIME(3)  NOT NULL,
  ts_sync              BOOLEAN      NOT NULL,
  ts_terima            DATETIME(3)  NOT NULL,
  ts_efektif           DATETIME(3)  NOT NULL,
  uptime_ms            BIGINT UNSIGNED NOT NULL,
  fw_version           VARCHAR(40)  NOT NULL,
  mode                 ENUM('replay','live') NOT NULL,
  synthetic            BOOLEAN      NOT NULL,
  jenis                VARCHAR(32)  NOT NULL,
  tingkat              ENUM('info','peringatan','kritis') NOT NULL,
  nilai_pemicu         DOUBLE       NULL,
  ambang               DOUBLE       NULL,
  pesan_asli           VARCHAR(640) NOT NULL,   -- disimpan apa adanya (bukti)
  pesan_bersih         VARCHAR(160) NOT NULL,   -- hasil daftar-karakter-diizinkan; HANYA ini yang ditampilkan
  diakui_pada          DATETIME(3)  NULL,       -- D6: alarm aktif = belum diakui dan masih di jendela aktif
  UNIQUE KEY uq_alm_dev_msg (device_id, msg_id),            -- alarm ganda QoS 1 bukan dua catatan
  INDEX idx_alm_ts (ts_efektif),                            -- D6: riwayat alarm terbaru
  INDEX idx_alm_aktif (diakui_pada, ts_efektif)             -- D6: daftar alarm aktif
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS kejadian_online (
  id                   BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  device_id            VARCHAR(32)  NOT NULL,
  tenant               VARCHAR(32)  NOT NULL,
  msg_id               VARCHAR(64)  NOT NULL,
  schema_version       VARCHAR(8)   NOT NULL,
  ts_perangkat         DATETIME(3)  NOT NULL,
  ts_sync              BOOLEAN      NOT NULL,
  ts_terima            DATETIME(3)  NOT NULL,
  ts_efektif           DATETIME(3)  NOT NULL,   -- alasan=will → selalu ts_terima
  uptime_ms            BIGINT UNSIGNED NOT NULL,
  fw_version           VARCHAR(40)  NOT NULL,
  mode                 ENUM('replay','live') NOT NULL,
  synthetic            BOOLEAN      NOT NULL,
  status               ENUM('online','offline') NOT NULL,
  alasan               ENUM('boot','reconnect','shutdown','will') NOT NULL,
  slot_aktif           ENUM('A','B') NOT NULL,
  UNIQUE KEY uq_onl_dev_msg (device_id, msg_id),            -- retained terkirim ulang saat platform restart
  INDEX idx_onl_dev_ts (device_id, ts_efektif)              -- statistik ketersediaan per perangkat
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- SURAT MATI: setiap muatan yang ditolak disimpan UTUH beserta alasannya.
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS surat_mati (
  id                      BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  ts_terima               DATETIME(3)  NOT NULL,
  topik                   VARCHAR(255) NOT NULL,
  tenant                  VARCHAR(32)  NULL,     -- NULL bila topik tak terurai
  device_id               VARCHAR(32)  NULL,
  alasan                  VARCHAR(32)  NOT NULL, -- json_tidak_sah, versi_tidak_dikenal, ...
  rincian                 VARCHAR(500) NULL,     -- nama medan / jalur / pesan validator
  versi_skema_diharapkan  VARCHAR(8)   NOT NULL,
  ukuran_byte             INT UNSIGNED NOT NULL,
  muatan_utuh             MEDIUMBLOB   NOT NULL, -- byte apa adanya, termasuk yang bukan UTF-8
  diproses_ulang_pada     DATETIME(3)  NULL,     -- 002: proses ulang dengan skema yang berlaku kemudian
  hasil_proses_ulang      VARCHAR(32)  NULL,     -- diterima / duplikat / alasan tolak baru
  INDEX idx_sm_ts (ts_terima),                   -- laporan: penolakan per periode
  INDEX idx_sm_alasan (alasan, ts_terima)        -- D5 + sesi integrasi: kelompokkan per alasan
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- PENGHITUNG PENERIMAAN per jam per perangkat (D5, statistik kelompok 1).
-- masuk = diterima + ditolak + duplikat (empat penghitung).
-- device_id '-' dipakai untuk pesan yang device_id-nya tidak dapat diurai.
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS penghitung_penerimaan (
  jam        DATETIME     NOT NULL,           -- dibulatkan ke bawah ke jam UTC
  device_id  VARCHAR(32)  NOT NULL,
  masuk      INT UNSIGNED NOT NULL DEFAULT 0,
  diterima   INT UNSIGNED NOT NULL DEFAULT 0,
  ditolak    INT UNSIGNED NOT NULL DEFAULT 0,
  duplikat   INT UNSIGNED NOT NULL DEFAULT 0,
  PRIMARY KEY (jam, device_id)                -- UPSERT per jam; kueri periode memakai awalan jam
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- OTA: registri firmware, kampanye, dan rekaman status/ack.
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS firmware (
  id                 BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  fw_version         VARCHAR(40)  NOT NULL,
  fw_version_code    INT UNSIGNED NOT NULL,
  kanal              ENUM('rilis','uji') NOT NULL DEFAULT 'rilis',  -- -failtest hanya boleh 'uji'
  sha256             CHAR(64)     NOT NULL,
  ukuran_byte        BIGINT UNSIGNED NOT NULL,
  nama_berkas        VARCHAR(160) NOT NULL,
  catatan_perubahan  VARCHAR(500) NULL,
  diunggah_oleh      VARCHAR(40)  NOT NULL DEFAULT 'admin',
  diunggah_pada      DATETIME(3)  NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
  UNIQUE KEY uq_fw_version (fw_version),     -- satu versi satu biner
  INDEX idx_fw_code (fw_version_code)        -- pemeriksaan monoton saat membuat kampanye
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS ota_kampanye (
  campaign_id          VARCHAR(48)  NOT NULL PRIMARY KEY,
  firmware_id          BIGINT UNSIGNED NOT NULL,
  dibuat_pada          DATETIME(3)  NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
  dibuat_oleh          VARCHAR(40)  NOT NULL DEFAULT 'admin',
  chunk_size_byte      INT UNSIGNED NOT NULL,
  chunk_count          INT UNSIGNED NOT NULL,
  timeout_unduh_s      INT UNSIGNED NOT NULL,
  timeout_self_test_s  INT UNSIGNED NOT NULL,
  allow_downgrade      BOOLEAN      NOT NULL DEFAULT FALSE,
  min_fw_version_code  INT UNSIGNED NOT NULL DEFAULT 0,
  skenario_uji         ENUM('hash_salah','potongan_ganda','turun_versi') NULL,
  sintetis             BOOLEAN      NOT NULL DEFAULT FALSE,  -- ada perangkat tiruan → dikecualikan dari laporan
  status               ENUM('berjalan','selesai','dibatalkan') NOT NULL DEFAULT 'berjalan',
  selesai_pada         DATETIME(3)  NULL,
  CONSTRAINT fk_kampanye_fw FOREIGN KEY (firmware_id) REFERENCES firmware(id),
  INDEX idx_kampanye_waktu (dibuat_pada)     -- laporan: kampanye per periode
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS ota_kampanye_perangkat (
  campaign_id       VARCHAR(48)  NOT NULL,
  device_id         VARCHAR(32)  NOT NULL,
  state             VARCHAR(16)  NOT NULL DEFAULT 'DITAWARKAN',  -- DITAWARKAN = manifes terkirim, belum ada status
  state_sejak       DATETIME(3)  NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
  alasan            VARCHAR(32)  NULL,
  chunk_diterima    INT UNSIGNED NOT NULL DEFAULT 0,  -- dari ack unik
  chunk_total       INT UNSIGNED NOT NULL,
  chunk_terkirim    INT UNSIGNED NOT NULL DEFAULT 0,  -- termasuk kirim ulang
  putaran_kirim     INT UNSIGNED NOT NULL DEFAULT 0,
  kemajuan_terakhir DATETIME(3)  NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
  fw_sebelum        VARCHAR(40)  NULL,
  fw_sesudah        VARCHAR(40)  NULL,
  hasil             ENUM('berjalan','berhasil','gagal','rollback') NOT NULL DEFAULT 'berjalan',
  mandek            BOOLEAN      NOT NULL DEFAULT FALSE,
  mandek_sejak      DATETIME(3)  NULL,
  selesai_pada      DATETIME(3)  NULL,
  PRIMARY KEY (campaign_id, device_id),
  CONSTRAINT fk_kp_kampanye FOREIGN KEY (campaign_id) REFERENCES ota_kampanye(campaign_id),
  INDEX idx_kp_berjalan (hasil, state_sejak)   -- pemindai mandek hanya melihat yang berjalan
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS ota_status_log (
  id                   BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  device_id            VARCHAR(32)  NOT NULL,
  tenant               VARCHAR(32)  NOT NULL,
  msg_id               VARCHAR(64)  NOT NULL,
  schema_version       VARCHAR(8)   NOT NULL,
  ts_perangkat         DATETIME(3)  NOT NULL,
  ts_sync              BOOLEAN      NOT NULL,
  ts_terima            DATETIME(3)  NOT NULL,
  ts_efektif           DATETIME(3)  NOT NULL,
  uptime_ms            BIGINT UNSIGNED NOT NULL,
  synthetic            BOOLEAN      NOT NULL,
  campaign_id          VARCHAR(48)  NULL,
  state                VARCHAR(16)  NOT NULL,
  state_sebelumnya     VARCHAR(16)  NULL,
  alasan               VARCHAR(32)  NULL,
  chunk_diterima       INT UNSIGNED NOT NULL,
  chunk_total          INT UNSIGNED NOT NULL,
  fw_version_berjalan  VARCHAR(40)  NOT NULL,
  fw_version_sasaran   VARCHAR(40)  NULL,
  slot_aktif           ENUM('A','B') NOT NULL,
  slot_sasaran         ENUM('A','B') NULL,
  UNIQUE KEY uq_ots_dev_msg (device_id, msg_id),            -- deduplikasi
  INDEX idx_ots_kampanye (campaign_id, device_id, ts_efektif) -- rekonstruksi riwayat + diagram waktu
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS ota_ack_log (
  id                   BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  device_id            VARCHAR(32)  NOT NULL,
  tenant               VARCHAR(32)  NOT NULL,
  msg_id               VARCHAR(64)  NOT NULL,
  schema_version       VARCHAR(8)   NOT NULL,
  ts_terima            DATETIME(3)  NOT NULL,
  synthetic            BOOLEAN      NOT NULL,
  campaign_id          VARCHAR(48)  NOT NULL,
  seq                  INT UNSIGNED NOT NULL,
  diterima             BOOLEAN      NOT NULL,
  chunk_hash_cocok     BOOLEAN      NOT NULL,
  UNIQUE KEY uq_ack_dev_msg (device_id, msg_id),            -- deduplikasi
  INDEX idx_ack_kampanye (campaign_id, device_id, seq)      -- hitung potongan unik yang sudah di-ack
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Catatan versi skema basis data.
CREATE TABLE IF NOT EXISTS versi_skema_db (
  versi        INT UNSIGNED NOT NULL PRIMARY KEY,
  diterapkan   DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP,
  keterangan   VARCHAR(200) NOT NULL
) ENGINE=InnoDB;
INSERT IGNORE INTO versi_skema_db (versi, keterangan) VALUES (1, '001_skema_awal: kontrak MQTT/OTA v1.0');
INSERT IGNORE INTO versi_skema_db (versi, keterangan) VALUES (2, '002_surat_mati_proses_ulang');
