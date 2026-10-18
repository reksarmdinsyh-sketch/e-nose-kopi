-- ================================================================
-- migration_b9c_coffees_names.sql — LENGKAPI KATALOG 18 KOPI
-- (sumber kebenaran: tabel "DAFTAR KELOMPOK SIoT 5A x 5C", kolom KELAS 5A)
-- ================================================================
-- Aturan nomor yang disepakati admin: coffee_id SAMA dengan nomor kelompok
-- (C01 = kelompok 1, dst). Spesies akhir: 9 Arabica + 8 Robusta + 1 Excelsa.
-- Idempotent: boleh dijalankan berkali-kali; hanya memperbarui yang berubah.
-- Jalankan sekali di VM:
--   sudo mysql enose_kopi < ~/paket-s/migration_b9c_coffees_names.sql
-- ================================================================

INSERT INTO coffees (id, species, name) VALUES
  ('C01','Arabica','Arabica Mandheling (Sumatra)'),
  ('C02','Arabica','Arabica Java Preanger'),
  ('C03','Arabica','Arabica Aceh Gayo'),
  ('C04','Robusta','Robusta Dark Wine'),
  ('C05','Robusta','Robusta Toraja'),
  ('C06','Excelsa','Excelso Robusta Gold'),
  ('C07','Robusta','Robusta Argopuro'),
  ('C08','Robusta','Robusta Lampung (roasted beans)'),
  ('C09','Robusta','Robusta Temanggung'),
  ('C10','Arabica','Arabica Flores'),
  ('C11','Arabica','Arabica Ijen'),
  ('C12','Arabica','Arabica Cakrabuana Tasikmalaya'),
  ('C13','Robusta','Robusta Gayo (Aceh)'),
  ('C14','Arabica','Arabica Commercial Espresso Asli'),
  ('C15','Robusta','Robusta Sidikalang'),
  ('C16','Arabica','Arabica Kerinci Fullwash'),
  ('C17','Arabica','Arabica Kalosi Bonebone'),
  ('C18','Robusta','Robusta Bali Kintamani')
ON DUPLICATE KEY UPDATE species = VALUES(species), name = VALUES(name);
