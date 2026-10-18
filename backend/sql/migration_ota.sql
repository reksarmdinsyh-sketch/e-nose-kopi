-- migration_ota.sql — tabel-tabel jalur OTA (B8).
-- Jalankan: sudo mysql enose_kopi < /path/migration_ota.sql
-- Idempotent (CREATE IF NOT EXISTS) — aman dijalankan ulang.

-- Paket firmware yang diunggah admin (toko firmware).
CREATE TABLE IF NOT EXISTS ota_packages (
  id            BIGINT AUTO_INCREMENT PRIMARY KEY,
  fw_title      VARCHAR(64)  NOT NULL,
  fw_version    VARCHAR(32)  NOT NULL,
  notes         TEXT         NULL,
  size_bytes    BIGINT       NOT NULL,          -- pakai BIGINT agar cocok i64 Rust (jangan INT UNSIGNED — sqlx menolak decode)
  crc32         CHAR(8)      NOT NULL,          -- hex kecil: crc32 IEEE seluruh byte
  sha256        CHAR(64)     NOT NULL,          -- bonus validasi forensik
  file_name     VARCHAR(160) NOT NULL,          -- nama berkas di OTA_DIR
  uploaded_at   DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uk_ota_title_ver (fw_title, fw_version)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE utf8mb4_unicode_ci;

-- Satu penugasan aktif per alat.
CREATE TABLE IF NOT EXISTS ota_assignments (
  device_id     VARCHAR(32)  NOT NULL,
  package_id    BIGINT       NOT NULL,
  assigned_by   VARCHAR(32)  NOT NULL DEFAULT 'admin',
  assigned_at   DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP,
  state         VARCHAR(16)  NOT NULL DEFAULT 'pending', -- pending|downloading|verifying|rebooting|success|skipped|failed
  progress_pct  TINYINT      NOT NULL DEFAULT 0,
  state_detail  VARCHAR(255) NULL,                        -- alasan gagal dsb.
  updated_at    DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (device_id),
  CONSTRAINT fk_ota_assign_pkg FOREIGN KEY (package_id) REFERENCES ota_packages(id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE utf8mb4_unicode_ci;
