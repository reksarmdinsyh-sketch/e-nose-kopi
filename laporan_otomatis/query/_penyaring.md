Parameter setiap kueri (diisi tools/agregasi.py lewat pymysql, bukan disambung
sebagai teks):
  %(awal)s     awal periode (UTC, inklusif)
  %(akhir)s    akhir periode (UTC, eksklusif)
  %(sintetis)s 0 = data sintetis DIKECUALIKAN (bawaan laporan akhir), 1 = disertakan
               (hanya untuk uji rantai; PDF lalu diberi tanda DATA SINTETIS)

Penyaring sintetis: baris muatan memakai kolom synthetic; tabel tanpa kolom itu
(penghitung, surat mati, kampanye) disaring lewat perangkat.jenis = 'tiruan'
atau ota_kampanye.sintetis.
