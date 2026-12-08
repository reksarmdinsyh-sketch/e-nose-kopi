-- Ketersediaan perangkat (kelompok 2): seluruh kejadian state/online dalam
-- periode, DITAMBAH kejadian terakhir sebelum periode sebagai keadaan awal.
SELECT k.device_id, UNIX_TIMESTAMP(k.ts_efektif) AS t_epoch, k.status, k.alasan, 0 AS sebelum_periode
FROM kejadian_online k
JOIN perangkat p ON p.device_id = k.device_id
WHERE k.ts_efektif >= %(awal)s AND k.ts_efektif < %(akhir)s
  AND (%(sintetis)s = 1 OR k.synthetic = FALSE)
UNION ALL
SELECT k.device_id, UNIX_TIMESTAMP(k.ts_efektif), k.status, k.alasan, 1
FROM kejadian_online k
JOIN (SELECT device_id, MAX(id) AS mid FROM kejadian_online
      WHERE ts_efektif < %(awal)s AND (%(sintetis)s = 1 OR synthetic = FALSE)
      GROUP BY device_id) x ON x.mid = k.id
ORDER BY device_id, t_epoch;
