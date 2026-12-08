-- Kampanye OTA (kelompok 5): satu baris per (kampanye, perangkat).
SELECT k.campaign_id, f.fw_version, COALESCE(k.skenario_uji, '') AS skenario_uji, k.status,
       kp.device_id, kp.hasil, COALESCE(kp.alasan, '') AS alasan, CAST(kp.mandek AS SIGNED) AS mandek,
       UNIX_TIMESTAMP(k.dibuat_pada) AS dibuat_epoch
FROM ota_kampanye k
JOIN firmware f ON f.id = k.firmware_id
JOIN ota_kampanye_perangkat kp ON kp.campaign_id = k.campaign_id
WHERE k.dibuat_pada >= %(awal)s AND k.dibuat_pada < %(akhir)s
  AND (%(sintetis)s = 1 OR k.sintetis = FALSE)
ORDER BY k.dibuat_pada, kp.device_id;
