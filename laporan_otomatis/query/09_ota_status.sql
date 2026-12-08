-- Rekaman ota/status kampanye dalam periode (lama per keadaan + diagram waktu).
SELECT s.campaign_id, s.device_id, s.state, UNIX_TIMESTAMP(s.ts_efektif) AS t_epoch
FROM ota_status_log s
JOIN ota_kampanye k ON k.campaign_id = s.campaign_id
WHERE k.dibuat_pada >= %(awal)s AND k.dibuat_pada < %(akhir)s
  AND (%(sintetis)s = 1 OR k.sintetis = FALSE)
ORDER BY s.campaign_id, s.device_id, s.ts_efektif, s.id;
