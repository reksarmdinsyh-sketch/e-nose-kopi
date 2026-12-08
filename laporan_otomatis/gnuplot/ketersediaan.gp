# MASUKAN: dat/ketersediaan.dat
# Kolom: 1 indeks perangkat (P1, P2, ... lihat tabel peta perangkat)  2 proporsi waktu daring
load "gnuplot/umum.gp"
set output "gbr/ketersediaan.pdf"

set style fill pattern 2 border lc rgb "#265C91"
set boxwidth 0.6
set yrange [0:1.05]
set offsets 0.6, 0.6, 0, 0
set xtics 1 format "P%g"
set xlabel "Perangkat"
set ylabel "Proporsi waktu daring"

plot "dat/ketersediaan.dat" using 1:2 with boxes ls 1 notitle
