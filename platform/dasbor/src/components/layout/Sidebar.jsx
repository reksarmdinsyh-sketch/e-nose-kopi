import { Activity, BellRing, BookOpen, CloudUpload, Cpu, FileText, Inbox, RadioTower } from "lucide-react";

// Sidebar — navigasi halaman dasbor (butir D1–D6 Bagian 11.4) + laporan.

// Daftar menu dipusatkan di sini, dipakai Sidebar (desktop), MobileTabs (HP), dan Header.
export const NAV_ITEMS = [
  { id: "perangkat", label: "Perangkat", icon: Cpu, judul: "Perangkat", ket: "Keadaan daring/luring dan versi firmware dari telemetri (D1, D2)" },
  { id: "inferensi", label: "Inferensi", icon: Activity, judul: "Inferensi", ket: "Deret hasil inferensi e-nose dengan penyaring rentang waktu (D3)" },
  { id: "ota", label: "OTA", icon: CloudUpload, judul: "Pembaruan OTA", ket: "Kemajuan kampanye per perangkat, registri, dan pembuatan kampanye (D4)" },
  { id: "penerimaan", label: "Penerimaan", icon: Inbox, judul: "Kesehatan penerimaan", ket: "Penghitung masuk, diterima, ditolak, duplikat, dan surat mati (D5)" },
  { id: "alarm", label: "Alarm", icon: BellRing, judul: "Alarm", ket: "Alarm aktif dan riwayatnya (D6)" },
  { id: "laporan", label: "Laporan", icon: FileText, judul: "Laporan", ket: "Bangkitkan dan unduh laporan otomatis PDF untuk periode pilihan" },
];

const REPO = "https://github.com/reksarmdinsyh-sketch/e-nose-kopi/tree/penyesuaian-panduan-iot5";

export function Logo() {
  return (
    <div className="flex items-center gap-2.5">
      <div className="flex h-10 w-10 items-center justify-center rounded-full bg-[#16142B] text-[#B7ACFF]">
        <RadioTower size={20} />
      </div>
      <div className="leading-tight">
        <div className="text-[17px] font-bold text-[#16142B]">E-Nose IoT5</div>
        <div className="text-[11px] font-medium text-[#7D7A96]">Kelas 5C · Kelompok 17</div>
      </div>
    </div>
  );
}

// Sidebar desktop (≥ layar lg).
export default function Sidebar({ page, onNavigate }) {
  return (
    <aside className="sticky top-0 hidden w-60 shrink-0 flex-col self-start overflow-y-auto px-4 py-6 lg:flex lg:h-screen">
      <div className="px-2"><Logo /></div>
      <nav className="mt-9 flex flex-col gap-1">
        {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
          const active = page === id;
          return (
            <button key={id} onClick={() => onNavigate(id)}
              className={`flex items-center gap-3 rounded-xl px-3.5 py-2.5 text-left text-sm transition ${
                active
                  ? "bg-[#6553D6] font-semibold text-white shadow-md shadow-[#7C6CF0]/30"
                  : "font-medium text-[#5B5875] hover:bg-white hover:text-[#16142B]"
              }`}>
              <Icon size={18} />
              {label}
            </button>
          );
        })}
      </nav>
      <div className="mt-auto space-y-3">
        <a href={REPO} target="_blank" rel="noreferrer"
          className="flex items-center gap-3 rounded-xl px-3.5 py-2.5 text-sm font-medium text-[#5B5875] hover:bg-white hover:text-[#16142B]">
          <BookOpen size={18} /> Kode &amp; dokumen
        </a>
        <div className="rounded-2xl bg-gradient-to-br from-[#6553D6] to-[#5141B5] p-4 text-white">
          <div className="text-xs font-medium text-white/90">Kontrak MQTT/OTA</div>
          <div className="mt-0.5 text-lg font-bold">v1.0</div>
          <div className="mt-2 text-[11px] leading-snug text-white/90">Platform Kelompok 17C untuk papan e-nose kopi Kelompok 7A.</div>
        </div>
      </div>
    </aside>
  );
}

// Versi layar kecil: tab pil horizontal di bawah Header.
export function MobileTabs({ page, onNavigate }) {
  return (
    <nav className="flex gap-2 overflow-x-auto px-4 pb-1 lg:hidden">
      {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
        const active = page === id;
        return (
          <button key={id} onClick={() => onNavigate(id)}
            className={`flex items-center gap-1.5 whitespace-nowrap rounded-full px-3.5 py-1.5 text-xs font-semibold transition ${
              active ? "bg-[#6553D6] text-white" : "border border-[#E7E4F6] bg-white text-[#5B5875]"
            }`}>
            <Icon size={14} />
            {label}
          </button>
        );
      })}
    </nav>
  );
}
