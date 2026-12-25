import { Cpu, Activity, CloudUpload, Inbox, BellRing, FileText } from "lucide-react";

// Sidebar — navigasi lima halaman dasbor (butir D1–D6 Bagian 11.4).

// Daftar menu dipusatkan di sini, dipakai Sidebar (desktop) & MobileTabs (HP).
export const NAV_ITEMS = [
  { id: "perangkat", label: "Perangkat", icon: Cpu },
  { id: "inferensi", label: "Inferensi", icon: Activity },
  { id: "ota", label: "OTA", icon: CloudUpload },
  { id: "penerimaan", label: "Penerimaan", icon: Inbox },
  { id: "alarm", label: "Alarm", icon: BellRing },
  { id: "laporan", label: "Laporan", icon: FileText },
];

// Sidebar desktop (≥ layar md).
export default function Sidebar({ page, onNavigate }) {
  return (
    <aside className="sticky top-16 hidden h-[calc(100vh-4rem)] w-56 shrink-0 bg-[#1E1B3A] md:block">
      <nav className="flex flex-col gap-1 p-3">
        {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
          const active = page === id;
          return (
            <button
              key={id}
              onClick={() => onNavigate(id)}
              className={`flex items-center gap-3 rounded-lg px-3 py-2.5 text-left text-sm font-medium transition ${
                active
                  ? "bg-[#7C6CF0] font-semibold text-white shadow-sm"
                  : "text-[#C7C3E6] hover:bg-white/5 hover:text-white"
              }`}
            >
              <Icon size={18} />
              {label}
            </button>
          );
        })}
      </nav>
    </aside>
  );
}

// Versi layar kecil: tab pil horizontal tepat di bawah Header.
export function MobileTabs({ page, onNavigate }) {
  return (
    <nav className="flex gap-2 overflow-x-auto border-b border-stone-200 bg-white px-3 py-2 md:hidden">
      {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
        const active = page === id;
        return (
          <button
            key={id}
            onClick={() => onNavigate(id)}
            className={`flex items-center gap-1.5 whitespace-nowrap rounded-full px-3 py-1.5 text-xs font-medium transition ${
              active
                ? "bg-amber-600 text-white"
                : "border border-stone-200 text-stone-500"
            }`}
          >
            <Icon size={14} />
            {label}
          </button>
        );
      })}
    </nav>
  );
}
