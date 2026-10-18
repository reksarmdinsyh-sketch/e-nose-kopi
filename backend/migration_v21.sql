-- ============================================================
-- migration_v21.sql — Migrasi inkremental ke Skema v2.1 (B5).
-- Sumber kebenaran kontrak: docs/09-b5-kontrak-v21-publisher.md
--
-- !!! ATURAN PAKAI (pelajaran insiden 27-Sep) !!!
--   * schema_v2.sql = DROP semua tabel. JANGAN dijalankan ulang.
--   * FILE INILAH yang dijalankan untuk upgrade: ia hanya MENAMBAH
--     kolom/key, TIDAK menghapus apa pun. Data lama aman.
--   * Jalankan TEPAT SEKALI: MySQL Workbench → Open SQL Script → ⚡.
--     Kalau suatu hari tidak sengaja kepencet dua kali, MySQL menjawab
--     "Duplicate column name ..." — itu BUKAN bencana, cuma tanda
--     bahwa migrasi sudah pernah jalan. Abaikan.
-- ============================================================

USE enose_kopi;

-- --- LANGKAH 0: bersihkan duplikat inferensi SEBELUM pasang kunci unik ------
-- (pelajaran 27-Sep: baris inferensi ganda yang sudah telanjur ada membuat
-- ALTER … ADD UNIQUE KEY gagal dengan Error 1062. DELETE ini idempoten:
-- aman meski tidak ada duplikat — 0 rows affected.)
DELETE p2 FROM predictions p2
JOIN predictions p1
  ON  p1.device_id        =  p2.device_id
  AND p1.measurement_name <=> p2.measurement_name
  AND p1.seq              <=> p2.seq
  AND p1.ts               =  p2.ts
  AND p1.prediction       =  p2.prediction
  AND p1.id < p2.id;

-- --- samples: bendera kualitas dari batch (berlaku utk semua baris batch) ---
-- warmed_up        : sensor sudah melewati masa pemanasan? (modul: wajib flag)
-- features_in_range: fitur masih di rentang data latih model?
-- Keduanya NULL untuk data lama (payload v2.0 tidak membawa kualitas).
ALTER TABLE samples
  ADD COLUMN warmed_up         TINYINT(1) NULL AFTER dht_age_s,
  ADD COLUMN features_in_range TINYINT(1) NULL AFTER warmed_up;

-- --- predictions: versi skema + kualitas + gembok anti-duplikat -------------
-- schema_ver: jejak evolusi kontrak ("2.1", dst).
-- UNIQUE (device_id, measurement_name, seq): QoS 1 = at-least-once ⇒ pesan
-- inferensi yang dikirim ulang broker HARUS terserap diam-diam, bukan
-- menjadi baris ganda seperti kejadian 27-Sep. (measurement_name/seq NULL
-- dikecualikan MySQL dari uniqueness — inferensi operasional tanpa rekaman
-- dan payload v2.0 lawas tidak terhalang.)
ALTER TABLE predictions
  ADD COLUMN schema_ver        VARCHAR(10) NULL AFTER seq,
  ADD COLUMN warmed_up         TINYINT(1) NULL AFTER schema_ver,
  ADD COLUMN features_in_range TINYINT(1) NULL AFTER warmed_up,
  ADD UNIQUE KEY uq_pred_dedup (device_id, measurement_name, seq);
