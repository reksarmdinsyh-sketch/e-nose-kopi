-- contoh_perangkat.sql — pendaftaran perangkat. Ganti tenant/device_id dengan
-- nilai yang ditetapkan dosen pada M1. Perangkat 'tiruan' dipakai penerbit
-- tiruan dan simulator OTA; datanya bertanda synthetic dan tidak masuk laporan.
INSERT INTO perangkat (device_id, tenant, jenis, keterangan) VALUES
  ('g01-b01', 'kel-01', 'fisik',  'papan ESP32-S3 kelompok 5A pasangan [ISI]'),
  ('t01-b01', 'kel-01', 'tiruan', 'penerbit tiruan (synthetic)'),
  ('t01-b02', 'kel-01', 'tiruan', 'penerbit tiruan (synthetic)'),
  ('t01-ota', 'kel-01', 'tiruan', 'simulator klien OTA (synthetic)')
ON DUPLICATE KEY UPDATE tenant = VALUES(tenant), jenis = VALUES(jenis), keterangan = VALUES(keterangan);
