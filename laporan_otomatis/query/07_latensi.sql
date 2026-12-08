-- Kelatenan ujung ke ujung (kelompok 4): waktu terima platform − ts perangkat,
-- dalam milidetik. HANYA baris ts_sync = 1 (jam perangkat tersinkron).
SELECT device_id, TIMESTAMPDIFF(MICROSECOND, ts_perangkat, ts_terima) / 1000.0 AS latensi_ms
FROM telemetri_inferensi
WHERE ts_efektif >= %(awal)s AND ts_efektif < %(akhir)s
  AND ts_sync = TRUE
  AND (%(sintetis)s = 1 OR synthetic = FALSE)
ORDER BY id;
