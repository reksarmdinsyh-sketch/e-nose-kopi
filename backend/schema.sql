-- ============================================================
-- schema.sql — Skema database E-Nose Kopi (Kelas C)
-- Sumber kebenaran: docs/04-kontrak-data.md (bagian 5).
--
-- Cara menjalankan (lihat langkah B1 di chat):
--   1) MySQL Workbench → File → Open SQL Script… → pilih file ini → ⚡ Execute
--   2) atau CLI: mysql -u root -p < schema.sql
-- File ini AMAN dijalankan ulang (IF NOT EXISTS) — tidak menghapus data.
-- ============================================================

-- --- Database: satu per proyek ---------------------------------------------
CREATE DATABASE IF NOT EXISTS enose_kopi
  CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

-- --- User aplikasi (backend TIDAK boleh login sebagai root) ----------------
-- Alasan: kalau kredensial backend bocor, kerusakannya terbatas pada
-- database ini saja. Untuk tahap laptop cukup password sederhana;
-- WAJIB diganti saat deploy ke Azure.
CREATE USER IF NOT EXISTS 'enose'@'localhost' IDENTIFIED BY 'enose123';
GRANT ALL PRIVILEGES ON enose_kopi.* TO 'enose'@'localhost';
FLUSH PRIVILEGES;

USE enose_kopi;

-- --- devices: registry 5 alat ----------------------------------------------
-- Baris dibuat otomatis oleh backend saat pesan `status` pertama masuk.
CREATE TABLE IF NOT EXISTS devices (
  id          VARCHAR(20) PRIMARY KEY,           -- 'ENose_1' .. 'ENose_5'
  fw_version  VARCHAR(20) NULL,                  -- dikenal dari payload status
  is_online   TINYINT(1) NOT NULL DEFAULT 0,     -- dari retained status + LWT
  last_seen   DATETIME NULL,
  created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- --- sessions: satu baris per sesi sampling (target ±180) ------------------
CREATE TABLE IF NOT EXISTS sessions (
  id              INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name            VARCHAR(40) NOT NULL UNIQUE,   -- 'Kel1_A_R1_ENose_1' (dibuat alat Kelas A)
  device_id       VARCHAR(20) NOT NULL,
  label           VARCHAR(20) NOT NULL,          -- label sampel: 'A'..'E'
  kelompok        TINYINT UNSIGNED NOT NULL,     -- 1..18
  run_no          TINYINT UNSIGNED NOT NULL,     -- 1..10
  started_at      DATETIME NOT NULL,             -- dari payload ts_start
  ended_at        DATETIME NULL,                 -- diisi saat session/stop
  duration_s      SMALLINT UNSIGNED NOT NULL,    -- rencana: 300
  rate_hz         DECIMAL(5,2) NOT NULL,         -- mis. 4.00
  expected_count  INT UNSIGNED NULL,             -- klaim dari session/stop
  actual_count    INT UNSIGNED NOT NULL DEFAULT 0,-- hitungan nyata backend
  status          ENUM('active','done','aborted') NOT NULL DEFAULT 'active',
  fw_version      VARCHAR(20) NULL,
  created_at      DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_sessions_device FOREIGN KEY (device_id) REFERENCES devices(id),
  INDEX idx_sessions_label (label),
  INDEX idx_sessions_kelompok (kelompok)
);
-- Catatan: `label` (A..E) adalah label SAMPEL dari dosen; nama kelas model
-- ('arabika', dst.) hidup di tabel predictions. Pemetaan A↔kelas ditentukan
-- kemudian bersama Kelas A/dosen — sengaja tidak di-hardcode di sini.

-- --- samples: deret mentah per sesi (±216 rb baris total) -------------------
CREATE TABLE IF NOT EXISTS samples (
  id          BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  session_id  INT UNSIGNED NOT NULL,
  t_ms        INT UNSIGNED NOT NULL,       -- milidetik relatif ke mulai sesi
  mq3         SMALLINT UNSIGNED NOT NULL,  -- ADC mentah 0..4095 (urutan kanal
  mq6         SMALLINT UNSIGNED NOT NULL,  -- terkunci sesuai kontrak bagian 1)
  mq7         SMALLINT UNSIGNED NOT NULL,
  mq135       SMALLINT UNSIGNED NOT NULL,
  tgs2600     SMALLINT UNSIGNED NOT NULL,
  tgs2602     SMALLINT UNSIGNED NOT NULL,
  tgs2611     SMALLINT UNSIGNED NOT NULL,
  tgs2620     SMALLINT UNSIGNED NOT NULL,
  CONSTRAINT fk_samples_session FOREIGN KEY (session_id)
    REFERENCES sessions(id) ON DELETE CASCADE,
  INDEX idx_samples_session_t (session_id, t_ms)
  -- Indeks ini yang membuat "ambil semua titik satu sesi, urut waktu" tetap
  -- cepat walau tabel ratusan ribu baris.
);

-- --- predictions: telemetri operasional (bahan evaluasi) --------------------
CREATE TABLE IF NOT EXISTS predictions (
  id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  device_id     VARCHAR(20) NOT NULL,
  session_id    INT UNSIGNED NULL,         -- NULL bila di luar sesi sampling
  ts            DATETIME NOT NULL,         -- dari payload ts
  fw_version    VARCHAR(20) NULL,
  model_version VARCHAR(30) NULL,          -- mis. 'coffee-clf-v3'
  prediction    VARCHAR(30) NOT NULL,      -- nama kelas dari model
  confidence    FLOAT NOT NULL,            -- 0.0 .. 1.0
  created_at    DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_pred_device FOREIGN KEY (device_id) REFERENCES devices(id),
  CONSTRAINT fk_pred_session FOREIGN KEY (session_id)
    REFERENCES sessions(id) ON DELETE SET NULL,
  INDEX idx_pred_device_ts (device_id, ts),
  INDEX idx_pred_session (session_id)
);

-- --- fw_history (dicadangkan untuk R2/OTA) ----------------------------------
-- Jejak audit OTA: "ENose_1 naik 1.0.0 → 1.0.1, kapan, berhasil?" — bahan
-- bagus untuk laporan OTA-mu.
CREATE TABLE IF NOT EXISTS fw_history (
  id        INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  device_id VARCHAR(20) NOT NULL,
  from_ver  VARCHAR(20) NULL,
  to_ver    VARCHAR(20) NOT NULL,
  ts        DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  result    ENUM('success','failed') NULL,
  CONSTRAINT fk_fw_device FOREIGN KEY (device_id) REFERENCES devices(id)
);
