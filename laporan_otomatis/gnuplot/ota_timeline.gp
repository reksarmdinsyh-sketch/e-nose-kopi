# MASUKAN: dat/ota_timeline.dat
# Kolom: 1 baris (kampanye, perangkat)  2 t_mulai (s)  3 t_selesai (s)  4 kode keadaan
# Kode: 1 OFFERED 2 DOWNLOADING 3 VERIFYING 4 READY_TO_BOOT 5 REBOOTING 6 SELF_TEST
#       7 CONFIRMED 8 FAILED 9 ROLLED_BACK 10 IDLE   (nama baku kontrak OTA)
load "gnuplot/umum.gp"
set output "gbr/ota_timeline.pdf"
set terminal pdfcairo enhanced font "Helvetica,9" size 14cm,9cm

nama = "OFFERED DOWNLOADING VERIFYING READY_TO_BOOT REBOOTING SELF_TEST CONFIRMED FAILED ROLLED_BACK IDLE"
set linetype 1  lc rgb "#9DB4CF"
set linetype 2  lc rgb "#265C91"
set linetype 3  lc rgb "#6FA3D2"
set linetype 4  lc rgb "#B9D3EA"
set linetype 5  lc rgb "#7F7F7F"
set linetype 6  lc rgb "#D9A441"
set linetype 7  lc rgb "#185636"
set linetype 8  lc rgb "#842020"
set linetype 9  lc rgb "#E07B39"
set linetype 10 lc rgb "#BBBBBB"

set xlabel "Waktu sejak kampanye dibuat (s)"
set ylabel "Baris (lihat tabel peta)"
set yrange [0.3:*] reverse
set ytics 1
set xrange [0:*]
unset grid
set grid xtics lc rgb "#E5E5E5"
set style fill solid 0.9 noborder
set key outside right top vertical

# Batang = lama di suatu keadaan; titik = keadaan akhir yang dilaporkan.
plot "dat/ota_timeline.dat" using (($2+$3)/2):1:(($3-$2)/2):(0.32):4 with boxxyerror lc variable notitle, \
     ""                     using ($2==$3 ? $2 : NaN):1:4 with points pt 7 ps 0.8 lc variable notitle, \
     for [k=1:10] NaN with boxes lc k title word(nama, k) noenhanced
