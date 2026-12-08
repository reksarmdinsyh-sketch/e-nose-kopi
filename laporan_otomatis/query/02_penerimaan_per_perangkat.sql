-- Kesehatan penerimaan per perangkat. device_id '-' = topik tak terurai.
SELECT pp.device_id,
       COALESCE(p.jenis, 'tak_terdaftar') AS jenis,
       CAST(SUM(pp.masuk) AS SIGNED)    AS masuk,
       CAST(SUM(pp.diterima) AS SIGNED) AS diterima,
       CAST(SUM(pp.ditolak) AS SIGNED)  AS ditolak,
       CAST(SUM(pp.duplikat) AS SIGNED) AS duplikat
FROM penghitung_penerimaan pp
LEFT JOIN perangkat p ON p.device_id = pp.device_id
WHERE pp.jam >= %(awal)s AND pp.jam + INTERVAL 1 HOUR <= %(akhir)s   -- hanya jam UTUH di dalam periode
  AND (%(sintetis)s = 1 OR p.jenis IS NULL OR p.jenis <> 'tiruan')
GROUP BY pp.device_id, p.jenis
ORDER BY pp.device_id;
