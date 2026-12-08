// Section — wadah panel STANDAR untuk seluruh dashboard.
// Semua bagian (deteksi, sensor, grafik, riwayat) memakai komponen yang
// sama, jadi tampilan konsisten dan mudah diubah dari satu tempat.
//
// Props:
// - title    : judul panel
// - subtitle : keterangan kecil di bawah judul (opsional)
// - actions  : elemen di kanan header, mis. tombol Download (opsional)
// - children : isi panel
export default function Section({ title, subtitle, actions, children, className = "" }) {
  return (
    <section className={`rounded-xl border border-stone-200 bg-white shadow-sm ${className}`}>
      <header className="flex flex-wrap items-center justify-between gap-2 border-b border-stone-100 px-5 py-3">
        <div>
          <h2 className="text-sm font-semibold uppercase tracking-wide text-stone-700">{title}</h2>
          {subtitle && <p className="text-xs text-stone-400">{subtitle}</p>}
        </div>
        {actions}
      </header>
      <div className="p-5">{children}</div>
    </section>
  );
}
