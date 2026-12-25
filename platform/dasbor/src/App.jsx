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
    <div className="min-h-screen">
      <Header />
      <MobileTabs page={page} onNavigate={setPage} />
      <div className="flex">
        <Sidebar page={page} onNavigate={setPage} />
        <main className="mx-auto w-full min-w-0 max-w-7xl p-4 pb-10 md:px-6">
          <Halaman />
        </main>
      </div>
    </div>
  );
}
