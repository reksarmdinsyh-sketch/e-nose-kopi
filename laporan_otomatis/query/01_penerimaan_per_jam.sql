-- Kesehatan penerimaan per jam (Tabel 12.1 kelompok 1). Satuan: jumlah pesan.
SELECT UNIX_TIMESTAMP(pp.jam) AS jam_epoch,
       CAST(SUM(pp.masuk) AS SIGNED)    AS masuk,
       CAST(SUM(pp.diterima) AS SIGNED) AS diterima,
       CAST(SUM(pp.ditolak) AS SIGNED)  AS ditolak,
       CAST(SUM(pp.duplikat) AS SIGNED) AS duplikat
FROM penghitung_penerimaan pp
LEFT JOIN perangkat p ON p.device_id = pp.device_id
WHERE pp.jam >= %(awal)s AND pp.jam + INTERVAL 1 HOUR <= %(akhir)s   -- hanya jam UTUH di dalam periode
  AND (%(sintetis)s = 1 OR p.jenis IS NULL OR p.jenis <> 'tiruan')
GROUP BY pp.jam
ORDER BY pp.jam;
