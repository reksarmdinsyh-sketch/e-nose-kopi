-- Sepuluh alarm terakhir. HANYA pesan_bersih (daftar karakter diizinkan);
-- disandikan lagi untuk LaTeX di tools/bangkit_nilai.py (Bagian 11.5).
SELECT device_id, UNIX_TIMESTAMP(ts_efektif) AS t_epoch, jenis, tingkat, pesan_bersih
FROM kejadian_alarm
WHERE ts_efektif >= %(awal)s AND ts_efektif < %(akhir)s
  AND (%(sintetis)s = 1 OR synthetic = FALSE)
ORDER BY ts_efektif DESC, id DESC
LIMIT 10;
