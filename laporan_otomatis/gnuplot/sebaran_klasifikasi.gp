# MASUKAN: dat/sebaran_klasifikasi.dat
# Kolom: 1 indeks perangkat  2.. proporsi label L1, L2, ... (peta label di tabel laporan)
load "gnuplot/umum.gp"
set output "gbr/sebaran_klasifikasi.pdf"

stats "dat/sebaran_klasifikasi.dat" nooutput
ncol = STATS_columns

set style data histograms
set style histogram rowstacked
set style fill pattern border -1
set boxwidth 0.6
set yrange [0:1]
set key outside right top vertical
set xlabel "Perangkat"
set ylabel "Proporsi label"

# Label sumbu dan legenda dibangkitkan dari indeks (P%d, L%d), bukan dari teks muatan.
plot for [i=2:ncol] "dat/sebaran_klasifikasi.dat" using i:xtic(sprintf("P%d", int(column(1)))) \
     title sprintf("L%d", i-1) fs pattern (i-2)%8 lc rgb "#265C91"
