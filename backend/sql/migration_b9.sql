-- ================================================================
-- migration_b9.sql — B9: VERIFIKASI SESI + DAFTAR 18 KOPI
-- ================================================================
-- Pengantar mentor (bacalah lebih lambat dari biasa, ini arsip abadi):
--
--   Dua warga baru masuk ke desa enose_kopi:
--
--   1) coffees = KATALOG RESMI 18 sampel kopi kelas (C01..C18).
--      Supaya measurements.coffee_id, predictions.coffee_id, dan koreksi
--      verifikasi B9 SEMUA menunjuk ke sumber label yang sama — bukan
--      teks bebas yang salah ketik. Yang sudah kita kenal = C08
--      (Robusta Anggur Pura, kelompok 7); baris lain STUB — nama kopi
--      jatah tiap kelompok dilengkapi nanti (cukup satu UPDATE di
--      Workbench, jurus yang sudah kalian kuasai 😉).
--      Catatan: name BOLEH NULL sementara — slot 18 kelompok uniknya
--      adalah kunci `id`, bukan nama. (Species benih di bawah ikuti peta
--      ITS 6 Arabica + 11 Robusta + 1 Excelsa — koreksi kalau daftar
--      resminya berbeda.)
--
--   2) session_verifications = STEMPEL "Verified" PER SESI SAMPLING.
--      BUKAN per-baris (300 baris per sesi akan lebar), tapi per
--      measurement. Menyimpan:
--        * pred_label/pred_conf/pred_rows  → snapshot tebakan dominan
--          model saat sesi diverifikasi (dipotret SEKALI, supaya
--          riwayat jujur walaupun model berubah versi kemudian).
--        * true_coffee_id + true_species   → kopi yang SEBENARNYA
--          (hasil koreksi dropdown 18; default = coffee_id sesi).
--        * verdict match/mismatch          → buku skor akurasi,
--          DIHITUNG BACKEND (bukan UI) supaya tidak bisa dimainkan
--          jempol.
--      Verifikasi ulang = MENIMPA (UPSERT). UNIQUE(measurement_name)
--      menjadikannya "satu stempel satu sesi", selamanya.
--
-- CARA JALANKAN (hanya sekali, di VM):
--   sudo mysql enose_kopi < ~/enose/backend/sql/migration_b9.sql
-- ================================================================

CREATE TABLE IF NOT EXISTS coffees (
  id       CHAR(3)      NOT NULL PRIMARY KEY,   -- 'C01'..'C18'
  species  VARCHAR(20)  NOT NULL,               -- 'Arabica'/'Robusta'/'Excelsa'
  name     VARCHAR(60)  NULL                    -- nama dagang; NULL = belum diisi
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE utf8mb4_unicode_ci;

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
ON DUPLICATE KEY UPDATE id = id;   -- idempotent: tertabrak dua kali? diam-diam saja.
-- (nama ± spesies final ada di migration_b9c_coffees_names.sql — begitulah
--  arsip kode museum dikoreksi: file historis dipertahankan, patch terpisah.)

CREATE TABLE IF NOT EXISTS session_verifications (
  id               INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  measurement_name VARCHAR(40)  NOT NULL,        -- FK ke sesi sampling
  pred_label       VARCHAR(30)  NULL,            -- tebakan dominan model (snapshot)
  pred_conf        FLOAT        NULL,            -- rata-rata confidence tebakan dominan
  pred_rows        INT UNSIGNED NOT NULL DEFAULT 0, -- banyak baris prediksi yang digabung
  true_coffee_id   CHAR(3)      NOT NULL,        -- C01..C18 (koreksi admin)
  true_species     VARCHAR(20)  NOT NULL,        -- derivasi dari coffees.species
  verdict          ENUM('match','mismatch') NOT NULL,  -- pred_label == true_species?
  verified_by      VARCHAR(40)  NOT NULL DEFAULT 'admin',
  verified_at      DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP,
  notes            VARCHAR(200) NULL,
  CONSTRAINT fk_sv_meas   FOREIGN KEY (measurement_name)
    REFERENCES measurements(name) ON DELETE CASCADE,
  CONSTRAINT fk_sv_coffee FOREIGN KEY (true_coffee_id) REFERENCES coffees(id),
  UNIQUE KEY uq_sv_meas (measurement_name),
  INDEX idx_sv_verdict (verdict)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE utf8mb4_unicode_ci;
