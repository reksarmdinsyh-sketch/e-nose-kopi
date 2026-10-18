-- ============================================================
-- schema_v2.sql — Skema v2 mengikuti handbook Kelas A (docs/05).
-- Sumber kebenaran: docs/05-analisis-handbook-kelas-a.md §3–4
-- (menyesuaikan Instruksi CBP §17 tentang format dataset).
--
-- PERINGATAN: file ini MENGHAPUS tabel lama (v1) beserta isinya.
-- Tidak masalah: data lama hanyalah data uji dummy B3.
--
-- Cara menjalankan:
--   1) MySQL Workbench → File → Open SQL Script… → pilih file ini → ⚡ Execute
--   2) refresh panel SCHEMAS → tabel baru harus muncul.
-- ============================================================

CREATE DATABASE IF NOT EXISTS enose_kopi
  CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE USER IF NOT EXISTS 'enose'@'localhost' IDENTIFIED BY 'enose123';
GRANT ALL PRIVILEGES ON enose_kopi.* TO 'enose'@'localhost';
FLUSH PRIVILEGES;

USE enose_kopi;

-- --- Bersih-bersih v1 (urutan: anak dulu, induk belakangan) -----------------
DROP TABLE IF EXISTS fw_history;
DROP TABLE IF EXISTS predictions;
DROP TABLE IF EXISTS telemetry;
DROP TABLE IF EXISTS samples;
DROP TABLE IF EXISTS sessions;
DROP TABLE IF EXISTS measurements;
DROP TABLE IF EXISTS devices;

-- --- devices: registry alat DAQ01..DAQ05 ------------------------------------
CREATE TABLE devices (
  id          VARCHAR(10) PRIMARY KEY,           -- 'DAQ01' .. 'DAQ05'
  fw_version  VARCHAR(20) NULL,                  -- dari payload status
  last_ip     VARCHAR(45) NULL,                  -- berguna saat debug/OTA
  is_online   TINYINT(1) NOT NULL DEFAULT 0,     -- retained status + LWT
  last_seen   DATETIME NULL,
  created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- --- measurements: satu baris per REKAMAN (pengganti tabel `sessions`) ------
-- name = Measurement_ID kanonik §16: 'DAQnn_Bnn_Cnn_Ann_Mnn' (UNIQUE).
-- Kolom mengikuti metadata induk §17.3 agar export measurement_metadata.csv
-- (B4b) tinggal SELECT, bukan sulap.
CREATE TABLE measurements (
  id              INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name            VARCHAR(40) NOT NULL UNIQUE,   -- Measurement_ID
  daq_id          VARCHAR(10) NOT NULL,
  batch_id        VARCHAR(8)  NULL,              -- 'B01'..'B04'
  group_no        TINYINT UNSIGNED NULL,         -- kelompok 1..18
  coffee_id       VARCHAR(8)  NULL,              -- 'C01'..'C18' / 'R00'
  aliquot_id      VARCHAR(8)  NULL,              -- 'A01'..'A04'
  species         VARCHAR(20) NULL,              -- 'Arabica' / 'Robusta'
  bean_state      VARCHAR(20) NULL,              -- 'ground' / 'whole'
  mass_g          DECIMAL(5,2) NULL,             -- aliquot 10 g
  room_t_c        FLOAT NULL,                    -- suhu ruang saat rekam
  room_rh_pct     FLOAT NULL,                    -- kelembapan ruang
  warmup_min      SMALLINT UNSIGNED NULL,
  heating_s       SMALLINT UNSIGNED NOT NULL DEFAULT 300,  -- §16: pemanasan
  duration_s      SMALLINT UNSIGNED NOT NULL DEFAULT 500,  -- §16: rekam 500 s
  fs_hz           DECIMAL(4,2) NOT NULL DEFAULT 1.00,      -- §16: 1 Hz
  pga_fsr_v       VARCHAR(10) NULL,              -- FSR ADS1115, mis. '±4.096'
  divider_ratio   VARCHAR(10) NULL,              -- pembagi tegangan, mis. '1/2'
  protocol_ver    VARCHAR(10) NULL,
  operator        VARCHAR(40) NULL,
  qc_flag         ENUM('OK','SUSPECT','REJECT') NOT NULL DEFAULT 'OK',
  notes           TEXT NULL,
  started_at      DATETIME NOT NULL,             -- dari payload ts_start
  ended_at        DATETIME NULL,                 -- diisi saat measurement/stop
  expected_count  INT UNSIGNED NULL,             -- klaim dari payload stop
  actual_count    INT UNSIGNED NOT NULL DEFAULT 0, -- hitungan nyata backend
  status          ENUM('active','done','aborted') NOT NULL DEFAULT 'active',
  fw_version      VARCHAR(20) NULL,
  sha256          CHAR(64) NULL,                 -- diisi exporter (checksums.txt)
  created_at      DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_meas_device FOREIGN KEY (daq_id) REFERENCES devices(id),
  INDEX idx_meas_coffee (coffee_id),
  INDEX idx_meas_batch  (batch_id),
  INDEX idx_meas_qc     (qc_flag)
);

-- --- samples: deret mentah 1 Hz per rekaman ---------------------------------
-- ADS1115 16-bit → nilai SIGNED (-32768..32767). Volt disimpan juga supaya
-- CSV §17.4 tinggal baca; dihitung backend bila alat tidak mengirim `v`.
-- UNIQUE (measurement_id, t_s) = proteksi duplikat (reliability T-17):
-- paket samples yang dikirim ulang firmware tidak menambah baris ganda.
CREATE TABLE samples (
  id             BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  measurement_id INT UNSIGNED NOT NULL,
  t_s            DECIMAL(6,3) NOT NULL,     -- detik relatif ke mulai rekam
  ts             DATETIME(3) NULL,          -- waktu absolut = started_at + t_s
  mq3_raw        SMALLINT NOT NULL,         -- kanal mentah, URUTAN TERKUNCI:
  mq6_raw        SMALLINT NOT NULL,         -- mq3, mq6, mq7, mq135,
  mq7_raw        SMALLINT NOT NULL,         -- tgs2600, tgs2602, tgs2611, tgs2620
  mq135_raw      SMALLINT NOT NULL,
  tgs2600_raw    SMALLINT NOT NULL,
  tgs2602_raw    SMALLINT NOT NULL,
  tgs2611_raw    SMALLINT NOT NULL,
  tgs2620_raw    SMALLINT NOT NULL,
  mq3_v          FLOAT NULL,
  mq6_v          FLOAT NULL,
  mq7_v          FLOAT NULL,
  mq135_v        FLOAT NULL,
  tgs2600_v      FLOAT NULL,
  tgs2602_v      FLOAT NULL,
  tgs2611_v      FLOAT NULL,
  tgs2620_v      FLOAT NULL,
  temp_c         FLOAT NULL,                -- DHT22 (dibagikan per batch sampel)
  rh_pct         FLOAT NULL,
  dht_age_s      FLOAT NULL,
  CONSTRAINT fk_samples_meas FOREIGN KEY (measurement_id)
    REFERENCES measurements(id) ON DELETE CASCADE,
  UNIQUE KEY uq_samples_meas_t (measurement_id, t_s)
);

-- --- predictions: hasil inferensi on-device (topik `inference`) --------------
CREATE TABLE predictions (
  id               BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  device_id        VARCHAR(10) NOT NULL,
  measurement_name VARCHAR(40) NULL,         -- NULL = inferensi di luar rekaman
  ts               DATETIME NOT NULL,
  coffee_id        VARCHAR(8) NULL,
  batch_id         VARCHAR(8) NULL,
  aliquot_id       VARCHAR(8) NULL,
  prediction       VARCHAR(30) NOT NULL,     -- 'Arabica' / 'Robusta'
  confidence       FLOAT NOT NULL,           -- 0.0 .. 1.0
  temperature      FLOAT NULL,
  humidity         FLOAT NULL,
  inference_time_ms INT UNSIGNED NULL,       -- §27.1 wajib dilaporkan alat
  model_version    VARCHAR(30) NULL,         -- mis. 'MLP-v3'
  fw_version       VARCHAR(20) NULL,
  seq              INT UNSIGNED NULL,        -- deteksi paket hilang (T-16)
  created_at       DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_pred_device FOREIGN KEY (device_id) REFERENCES devices(id),
  CONSTRAINT fk_pred_meas FOREIGN KEY (measurement_name)
    REFERENCES measurements(name) ON DELETE SET NULL,
  INDEX idx_pred_device_ts (device_id, ts),
  INDEX idx_pred_meas (measurement_name)
);

-- --- telemetry: kanal ringan (T/RH + kesehatan; BUKAN prediksi) --------------
CREATE TABLE telemetry (
  id         BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  device_id  VARCHAR(10) NOT NULL,
  ts         DATETIME NOT NULL,
  temp_c     FLOAT NULL,
  rh_pct     FLOAT NULL,
  fw_version VARCHAR(20) NULL,
  seq        INT UNSIGNED NULL,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_tlm_device FOREIGN KEY (device_id) REFERENCES devices(id),
  INDEX idx_tlm_device_ts (device_id, ts)
);

-- --- fw_history (dicadangkan untuk R2/OTA) ------------------------------------
CREATE TABLE fw_history (
  id        INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  device_id VARCHAR(10) NOT NULL,
  from_ver  VARCHAR(20) NULL,
  to_ver    VARCHAR(20) NOT NULL,
  ts        DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  result    ENUM('success','failed') NULL,
  CONSTRAINT fk_fw_device FOREIGN KEY (device_id) REFERENCES devices(id)
);
