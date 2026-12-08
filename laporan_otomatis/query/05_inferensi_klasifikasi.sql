-- Sebaran hasil inferensi klasifikasi (kelompok 3) dan bahan uji pembandingan
-- (kelompok 6). Baris di_luar_rentang dikecualikan. Diurutkan waktu agar
-- penjarangan (thinning) di tahap statistik deterministik.
SELECT device_id, fw_version, mode, label, UNIX_TIMESTAMP(ts_efektif) AS t_epoch
FROM telemetri_inferensi
WHERE ts_efektif >= %(awal)s AND ts_efektif < %(akhir)s
  AND tugas = 'klasifikasi' AND di_luar_rentang = FALSE
  AND (%(sintetis)s = 1 OR synthetic = FALSE)
ORDER BY device_id, ts_efektif, id;
