-- Sebaran hasil inferensi regresi (kelompok 3): nilai per gas (ppm).
SELECT device_id, fw_version, mode, CAST(nilai AS CHAR) AS nilai_json, UNIX_TIMESTAMP(ts_efektif) AS t_epoch
FROM telemetri_inferensi
WHERE ts_efektif >= %(awal)s AND ts_efektif < %(akhir)s
  AND tugas = 'regresi' AND di_luar_rentang = FALSE
  AND (%(sintetis)s = 1 OR synthetic = FALSE)
ORDER BY device_id, ts_efektif, id;
