# MASUKAN: dat/penerimaan_jam.dat
# Kolom: 1 jam_epoch (UTC)  2 masuk  3 diterima  4 ditolak  5 duplikat
load "gnuplot/umum.gp"
set output "gbr/penerimaan_jam.pdf"

# Rentang x dari data ± setengah jam, agar satu-dua titik tidak membuat sumbu kacau.
# (stats harus sebelum "set xdata time")
stats "dat/penerimaan_jam.dat" using 1 nooutput
x0 = STATS_min - 1800
x1 = STATS_max + 1800
langkah = 3600 * ceil((STATS_max - STATS_min + 3600) / 3600.0 / 8)
set xdata time
set timefmt "%s"
set format x "%d/%m\n%H:%M"
set xlabel "Jam (UTC)"
set ylabel "Pesan per jam"
set yrange [0:*]
set key top right
set xrange [x0:x1]
set xtics langkah

plot "dat/penerimaan_jam.dat" using 1:3 with linespoints ls 1 title "diterima", \
     ""                       using 1:4 with linespoints ls 2 title "ditolak", \
     ""                       using 1:5 with linespoints ls 3 title "duplikat dibuang"
