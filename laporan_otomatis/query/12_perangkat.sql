-- Daftar perangkat terdaftar (metadata platform; sumber label gambar).
SELECT device_id, tenant, jenis
FROM perangkat
WHERE (%(sintetis)s = 1 OR jenis <> 'tiruan')
ORDER BY device_id;
