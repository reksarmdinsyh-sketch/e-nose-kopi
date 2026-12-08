-- Halaman metadata: baris inferensi yang masuk perhitungan dan yang dikecualikan.
SELECT
  CAST(SUM((synthetic = FALSE OR %(sintetis)s = 1) AND di_luar_rentang = FALSE) AS SIGNED) AS dipakai,
  CAST(SUM(synthetic = TRUE AND %(sintetis)s = 0) AS SIGNED)                         AS dikecualikan_sintetis,
  CAST(SUM((synthetic = FALSE OR %(sintetis)s = 1) AND di_luar_rentang = TRUE) AS SIGNED) AS dikecualikan_rentang,
  COUNT(*)                                                                             AS total
FROM telemetri_inferensi
WHERE ts_efektif >= %(awal)s AND ts_efektif < %(akhir)s;
