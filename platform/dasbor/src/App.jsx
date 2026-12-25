import { useState } from "react";
import Header from "./components/layout/Header";
import Sidebar, { MobileTabs } from "./components/layout/Sidebar";
import PerangkatPage from "./pages/PerangkatPage";
import InferensiPage from "./pages/InferensiPage";
import OtaPage from "./pages/OtaPage";
import PenerimaanPage from "./pages/PenerimaanPage";
import AlarmPage from "./pages/AlarmPage";
import LaporanPage from "./pages/LaporanPage";

// Dasbor pemantauan platform IoT5 Kelas 5C (Bagian 11.4 panduan):
//   Perangkat  → D1 tiga keadaan, D2 versi firmware dari telemetri
//   Inferensi  → D3 deret hasil inferensi + penyaring rentang waktu
//   OTA        → D4 kemajuan kampanye per perangkat + registri
//   Penerimaan → D5 penghitung kesehatan penerimaan + surat mati
//   Alarm      → D6 alarm aktif dan riwayatnya
//   Laporan    → unduh laporan otomatis PDF (rantai Bagian 12) untuk periode pilihan
// Dasbor adalah alat operasional, BUKAN sumber angka laporan.
const HALAMAN = {
  perangkat: PerangkatPage,
  inferensi: InferensiPage,
  ota: OtaPage,
  penerimaan: PenerimaanPage,
  alarm: AlarmPage,
  laporan: LaporanPage,
};

export default function App() {
  const [page, setPage] = useState("perangkat");
  const Halaman = HALAMAN[page];
  return (
    <div className="min-h-screen lg:p-5">
      <div className="mx-auto flex min-h-screen max-w-[1560px] bg-[#FBFAFF] shadow-2xl shadow-[#5141B5]/20 lg:min-h-[calc(100vh-2.5rem)] lg:rounded-[28px]">
        <div className="hidden shrink-0 rounded-l-[28px] border-r border-[#EDEAF9] bg-[#F5F3FF] lg:block">
          <Sidebar page={page} onNavigate={setPage} />
        </div>
        <div className="min-w-0 flex-1 pb-8">
          <Header page={page} onNavigate={setPage} />
          <div className="mt-4"><MobileTabs page={page} onNavigate={setPage} /></div>
          <main className="px-4 pt-2 md:px-7">
            <Halaman onNavigate={setPage} />
          </main>
        </div>
      </div>
    </div>
  );
}
