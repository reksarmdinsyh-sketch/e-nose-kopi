import { LayoutDashboard, Database, CloudUpload } from "lucide-react";

// ============================================================
// Sidebar — navigasi (B6): halaman SAMPLING dicabut sesuai fiksasi
// tugas — pengumpulan data latih adalah wilayah alat Kelas A, bukan
// cloud Kelas C. Yang tersisa: Dashboard (monitoring) & Library (rekaman).
// ============================================================

// Daftar menu dipusatkan di sini, dipakai Sidebar (desktop) & MobileTabs (HP).
export const NAV_ITEMS = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "library", label: "Data Library", icon: Database },
  { id: "ota", label: "OTA Firmware", icon: CloudUpload },
];

// Sidebar desktop (≥ layar md): kolom kiri "espresso gelap" (referensi
// desain hijau → tema kopi). top-16 = mulai pas di bawah Header.
export default function Sidebar({ page, onNavigate }) {
  return (
    <aside className="sticky top-16 hidden h-[calc(100vh-4rem)] w-56 shrink-0 bg-[#3A2114] md:block">
      <nav className="flex flex-col gap-1 p-3">
        {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
          const active = page === id;
          return (
            <button
              key={id}
              onClick={() => onNavigate(id)}
              className={`flex items-center gap-3 rounded-lg px-3 py-2.5 text-left text-sm font-medium transition ${
                active
                  ? "bg-[#C9792B] font-semibold text-[#2A160D] shadow-sm" // pill madu (halaman aktif)
                  : "text-[#C9B8A6] hover:bg-white/5 hover:text-[#FAF4EC]"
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
