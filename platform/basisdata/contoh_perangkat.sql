-- contoh_perangkat.sql — pendaftaran perangkat Kelompok 7. Perangkat 'tiruan'
-- dipakai penerbit tiruan dan simulator OTA; datanya bertanda synthetic dan
-- tidak masuk laporan akhir.
INSERT INTO perangkat (device_id, tenant, jenis, keterangan) VALUES
  ('g07-b02', 'kel-07', 'fisik',  'ESP32-S3 Kelompok 7 (5A), device 2 / batch 2'),
  ('t07-b01', 'kel-07', 'tiruan', 'penerbit tiruan (synthetic)'),
  ('t07-b02', 'kel-07', 'tiruan', 'penerbit tiruan (synthetic)'),
  ('t07-b03', 'kel-07', 'tiruan', 'penerbit tiruan regresi (synthetic)'),
  ('t07-ota', 'kel-07', 'tiruan', 'simulator klien OTA (synthetic)')
ON DUPLICATE KEY UPDATE tenant = VALUES(tenant), jenis = VALUES(jenis), keterangan = VALUES(keterangan);
