# MASUKAN: dat/latensi_cdf.dat
# Kolom: 1 kelatenan (ms)  2 proporsi kumulatif.  dat/latensi_p95.dat: dua titik garis tegak p95.
# CDF dihitung di tools/statistik.py, BUKAN di sini (angka laporan harus berasal dari stat.json).
load "gnuplot/umum.gp"
set output "gbr/latensi_cdf.pdf"

set xlabel "Kelatenan ujung ke ujung (ms)"
set ylabel "Proporsi kumulatif"
set yrange [0:1]
set key bottom right

plot "dat/latensi_cdf.dat" using 1:2 with steps ls 1 title "CDF empiris", \
     "dat/latensi_p95.dat" using 1:2 with lines ls 9 title "p95"
