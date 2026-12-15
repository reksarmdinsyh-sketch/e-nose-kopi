-- 002: jejak proses ulang surat mati (POST /api/surat-mati/proses-ulang).
-- Idempoten di MySQL 8 dan MariaDB (MySQL 8 tidak punya ADD COLUMN IF NOT EXISTS).
SET @ada := (SELECT COUNT(*) FROM information_schema.COLUMNS
             WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'surat_mati' AND COLUMN_NAME = 'hasil_proses_ulang');
SET @q := IF(@ada = 0,
  'ALTER TABLE surat_mati ADD COLUMN diproses_ulang_pada DATETIME(3) NULL, ADD COLUMN hasil_proses_ulang VARCHAR(32) NULL',
  'DO 0');
PREPARE l FROM @q;
EXECUTE l;
DEALLOCATE PREPARE l;
INSERT IGNORE INTO versi_skema_db (versi, keterangan) VALUES (2, '002_surat_mati_proses_ulang');
