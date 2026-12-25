// Section — wadah panel standar: kartu putih membulat dengan judul, keterangan,
// dan aksi di kanan (mis. tautan unduh).
export default function Section({ title, subtitle, actions, children, className = "" }) {
  return (
    <section className={`rounded-2xl border border-[#ECEAF7] bg-white ${className}`}>
      <header className="flex flex-wrap items-start justify-between gap-2 px-5 pt-4">
        <div>
          <h2 className="text-[17px] font-semibold text-[#16142B]">{title}</h2>
          {subtitle && <p className="mt-0.5 text-xs text-[#7D7A96]">{subtitle}</p>}
        </div>
        {actions && <div className="flex items-center gap-2">{actions}</div>}
      </header>
      <div className="p-5 pt-4">{children}</div>
    </section>
  );
}
