// Ui.jsx — komponen kecil bersama: lencana, kartu angka, pesan galat, tabel,
// tombol, dan kelas input. Gaya: kartu putih membulat, aksen ungu 5C.
import { ArrowUpRight } from "lucide-react";

const WARNA = {
  hijau: "bg-emerald-50 text-emerald-600",
  merah: "bg-rose-50 text-rose-600",
  kuning: "bg-yellow-50 text-yellow-700",
  biru: "bg-sky-50 text-sky-600",
  abu: "bg-slate-100 text-slate-500",
  ungu: "bg-violet-50 text-violet-600",
};

// Kelas input/select bersama.
export const kelasInput =
  "rounded-full border border-[#E7E4F6] bg-white px-3.5 py-2 text-sm text-[#16142B] outline-none transition focus:border-[#7C6CF0] focus:ring-4 focus:ring-[#7C6CF0]/10";

// Tombol pil penyaring (rentang waktu, jendela).
export function Pil({ aktif, children, ...p }) {
  return (
    <button {...p}
      className={`rounded-full px-3.5 py-1.5 text-xs font-semibold transition ${
        aktif ? "bg-[#6553D6] text-white shadow-sm shadow-[#7C6CF0]/30" : "border border-[#E7E4F6] bg-white text-[#5B5875] hover:border-[#7C6CF0]/40"
      } ${p.className ?? ""}`}>
      {children}
    </button>
  );
}

export function Lencana({ warna = "abu", children, title }) {
  return (
    <span title={title} className={`ml-1 inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-semibold first:ml-0 ${WARNA[warna] ?? WARNA.abu}`}>
      {children}
    </span>
  );
}

// Kartu angka (KPI): judul + tombol panah bundar, angka besar, lencana + keterangan.
//   lencana: teks pil kecil di bawah angka; nada: hijau | merah | ungu | abu | kuning
export function Kartu({ label, nilai, satuan, sub, lencana, nada = "ungu", ikon: Ikon, onClick }) {
  return (
    <div className="flex flex-col rounded-2xl border border-[#ECEAF7] bg-white p-4 transition hover:shadow-lg hover:shadow-[#7C6CF0]/5">
      <div className="flex min-h-8 items-center justify-between gap-2">
        <div className="flex items-center gap-2 text-[15px] font-semibold text-[#16142B]">
          {Ikon && <Ikon size={16} className="shrink-0 text-[#7C6CF0]" />}
          {label}
        </div>
        {onClick && (
          <button type="button" onClick={onClick} aria-label={`Buka ${label}`}
            className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full border border-[#E7E4F6] text-[#16142B] hover:bg-[#F4F2FF]">
            <ArrowUpRight size={16} />
          </button>
        )}
      </div>
      <div className="mt-3 text-[28px] font-bold leading-none tracking-tight text-[#16142B]">
        {nilai}
        {satuan && <span className="ml-1 text-lg font-semibold text-[#A9A6C0]">{satuan}</span>}
      </div>
      {(lencana || sub) && (
        <div className="mt-3 flex flex-wrap items-center gap-2 text-xs text-[#7D7A96]">
          {lencana && <span className={`rounded-md px-1.5 py-0.5 font-semibold ${WARNA[nada] ?? WARNA.ungu}`}>{lencana}</span>}
          {sub}
        </div>
      )}
    </div>
  );
}

// Bar progres membulat (gaya "saving goals").
export function Progres({ nilai = 0, total = 100, label }) {
  const pct = total ? Math.min(100, Math.round((100 * nilai) / total)) : 0;
  return (
    <div className="flex w-full min-w-40 items-center gap-2">
      <div className="h-3 flex-1 overflow-hidden rounded-full bg-[#EEEBFF]">
        <div className="h-full rounded-full bg-[#7C6CF0] transition-all" style={{ width: `${pct}%` }} />
      </div>
      <span className="text-xs font-semibold tabular-nums text-[#5B5875]">{label ?? `${pct}%`}</span>
    </div>
  );
}

export function Galat({ error }) {
  if (!error) return null;
  return <div className="rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-sm text-rose-700">{String(error.message ?? error)}</div>;
}

export function Tabel({ kolom, children, kosong = "Belum ada data." }) {
  const ada = Array.isArray(children) ? children.length > 0 : !!children;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-left text-sm">
        <thead>
          <tr className="text-[11px] uppercase tracking-wider text-[#6553D6]">
            {kolom.map((k, i) => (
              <th key={`${k}-${i}`}
                className={`whitespace-nowrap bg-[#F6F4FF] px-3 py-2.5 font-semibold first:rounded-l-xl last:rounded-r-xl`}>{k}</th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-[#F1EFF9] text-[#2B2840]">
          {ada ? children : (
            <tr><td colSpan={kolom.length} className="px-3 py-8 text-center text-[#A9A6C0]">{kosong}</td></tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

export const Sel = ({ children, mono, className = "" }) => (
  <td className={`whitespace-nowrap px-3 py-2.5 ${mono ? "font-mono text-xs" : ""} ${className}`}>{children}</td>
);

export function Tombol({ children, varian = "utama", ...p }) {
  const gaya = varian === "utama"
    ? "bg-[#6553D6] text-white shadow-sm shadow-[#7C6CF0]/30 hover:bg-[#5141B5] disabled:bg-[#E4E0F7] disabled:text-[#7D7A96] disabled:shadow-none"
    : varian === "bahaya"
      ? "border border-rose-200 bg-white text-rose-600 hover:bg-rose-50"
      : "border border-[#E7E4F6] bg-white text-[#2B2840] hover:bg-[#F6F4FF]";
  return <button {...p} className={`rounded-full px-4 py-2 text-sm font-semibold transition ${gaya} ${p.className ?? ""}`}>{children}</button>;
}
