# MASUKAN: dat/sebaran_regresi.dat
# Kolom: 1 x (indeks perangkat ± geser per gas)  2 indeks gas  3 min  4 Q1  5 median  6 Q3  7 maks
load "gnuplot/umum.gp"
set output "gbr/sebaran_regresi.pdf"

set boxwidth 0.2
set style fill empty
set offsets 0.6, 0.6, 0, 0
set xtics 1 format "P%g"
set yrange [0:*]
set xlabel "Perangkat (kotak kiri→kanan = G1, G2, ...)"
set ylabel "Konsentrasi (ppm)"
set key top right

plot "dat/sebaran_regresi.dat" using 1:4:3:7:6 with candlesticks whiskerbars 0.5 ls 1 title "min, Q1, Q3, maks", \
     ""                        using 1:5:5:5:5 with candlesticks lt -1 lw 2 title "median"
