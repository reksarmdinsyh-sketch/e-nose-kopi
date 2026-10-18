import { useState } from "react";
import Header from "./components/layout/Header";
import Sidebar, { MobileTabs } from "./components/layout/Sidebar";
import DashboardPage from "./pages/DashboardPage";
import LibraryPage from "./pages/LibraryPage";
import OtaPage from "./pages/OtaPage";

// App — cangkang aplikasi: Header + Sidebar + 3 halaman.
//
// Navigasi memakai useState sederhana, BUKAN react-router:
// untuk 3 halaman tanpa URL yang perlu di-share, router hanya menambah
// dependensi. Kalau nanti butuh (mis. link langsung ke sebuah sesi),
// migrasinya mudah karena tiap halaman sudah menjadi komponen terpisah.
export default function App() {
  const [page, setPage] = useState("dashboard");

  return (
    <div className="min-h-screen">
      <Header />
      <MobileTabs page={page} onNavigate={setPage} />
      <div className="flex">
        <Sidebar page={page} onNavigate={setPage} />
        <main className="mx-auto w-full max-w-6xl p-4 pb-10 md:px-6">
          {page === "dashboard" && <DashboardPage />}
          {page === "library" && <LibraryPage />}
          {page === "ota" && <OtaPage />}
        </main>
      </div>
    </div>
  );
}
