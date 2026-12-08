// Ui.jsx — komponen kecil bersama: lencana, kartu angka, pesan galat, tabel.

const WARNA = {
  hijau: "bg-emerald-50 text-emerald-700 ring-emerald-200",
  merah: "bg-red-50 text-red-700 ring-red-200",
  kuning: "bg-amber-50 text-amber-800 ring-amber-200",
  biru: "bg-sky-50 text-sky-700 ring-sky-200",
  abu: "bg-stone-100 text-stone-600 ring-stone-200",
  ungu: "bg-violet-50 text-violet-700 ring-violet-200",
};

export function Lencana({ warna = "abu", children, title }) {
  return (
    <span title={title} className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium ring-1 ring-inset ${WARNA[warna]}`}>
      {children}
    </span>
  );
}

export function Kartu({ label, nilai, sub, warna }) {
  return (
    <div className="rounded-xl border border-stone-200 bg-white p-4 shadow-sm">
      <div className="text-xs font-medium uppercase tracking-wide text-stone-500">{label}</div>
      <div className={`mt-1 text-2xl font-bold ${warna ?? "text-stone-900"}`}>{nilai}</div>
      {sub && <div className="mt-0.5 text-xs text-stone-500">{sub}</div>}
    </div>
  );
}

export function Galat({ error }) {
  if (!error) return null;
  return <div className="rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700">{String(error.message ?? error)}</div>;
}

export function Tabel({ kolom, children, kosong = "Belum ada data." }) {
  const ada = Array.isArray(children) ? children.length > 0 : !!children;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-left text-sm">
        <thead>
          <tr className="border-b border-stone-200 text-xs uppercase tracking-wide text-stone-500">
            {kolom.map((k) => (
              <th key={k} className="whitespace-nowrap px-3 py-2 font-medium">{k}</th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-stone-100">
          {ada ? children : (
            <tr><td colSpan={kolom.length} className="px-3 py-6 text-center text-stone-400">{kosong}</td></tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

export const Sel = ({ children, mono, className = "" }) => (
  <td className={`whitespace-nowrap px-3 py-2 ${mono ? "font-mono text-xs" : ""} ${className}`}>{children}</td>
);

export function Tombol({ children, varian = "utama", ...p }) {
  const gaya = varian === "utama"
    ? "bg-amber-700 text-white hover:bg-amber-800 disabled:bg-stone-300"
    : varian === "bahaya"
      ? "border border-red-300 text-red-700 hover:bg-red-50"
      : "border border-stone-300 text-stone-700 hover:bg-stone-50";
  return <button {...p} className={`rounded-lg px-3 py-1.5 text-sm font-medium transition ${gaya} ${p.className ?? ""}`}>{children}</button>;
}
