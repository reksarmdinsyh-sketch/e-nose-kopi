-- Rincian alasan penolakan (surat mati) dalam periode.
SELECT sm.alasan, COUNT(*) AS jumlah
FROM surat_mati sm
LEFT JOIN perangkat p ON p.device_id = sm.device_id
WHERE sm.ts_terima >= %(awal)s AND sm.ts_terima < %(akhir)s
  AND (%(sintetis)s = 1 OR p.jenis IS NULL OR p.jenis <> 'tiruan')
GROUP BY sm.alasan
ORDER BY jumlah DESC, sm.alasan;
