import { useState } from "react";
import { RefreshCw } from "lucide-react";
import Section from "../components/common/Section";
import MeasurementTable from "../components/library/MeasurementTable";
import MeasurementModal from "../components/library/MeasurementModal";
import { api, usePoll } from "../data/api";

// Halaman DATA LIBRARY — versi LIVE (B6): daftar rekaman dari MySQL via
// backend Rust, auto-refresh 10 detik + tombol refresh manual.
//
// Dua sumber data dipoll berdampingan:
//   measurements — baris tabel (metadata rekaman)
//   predictions  — bahan menghitung bendera kualitas per rekaman
//     (degraded kalau ada prediksi dengan warmed_up/feature_in_range = false)
export default function LibraryPage() {
  const meas = usePoll(() => api.measurements(200), 10000);
  const pred = usePoll(() => api.predictions("DAQ03", 300), 10000);
  // B9: skor akurasi global (chip di atas tabel) — disegarkan tiap 15 dtk DAN
  // setiap kali admin memasang stempel dari modal.
  const acc = usePoll(() => api.accuracy(), 15000);
  const [detail, setDetail] = useState(null); // rekaman yang dibuka modalnya

  // Set nama-nama sesi yang sudah distempel → lencana ✔ kecil di tabel.
  const verifiedNames = new Set(acc.data?.names ?? []);

  // Peta measurement_name → "ok" | "degraded" | null (belum ada prediksi)
  const qualityOf = (name) => {
    const mine = (pred.data ?? []).filter((p) => p.measurement_name === name);
    if (mine.length === 0) return null;
    return mine.some((p) => p.warmed_up === false || p.features_in_range === false)
      ? "degraded"
      : "ok";
  };

  return (
    <div className="grid gap-5">
      <Section
        title="Rekaman Tersimpan"
        subtitle={
          meas.error
            ? `gagal mengambil data: ${meas.error.message}`
            : meas.lastFetch
              ? `live dari MySQL · diperbarui ${meas.lastFetch.toLocaleTimeString("id-ID")} (tiap 10 dtk)`
              : "memuat…"
        }
        actions={
          <div className="flex items-center gap-2">
            {/* B9: chip skor akurasi agregat "x/y benar (z%)" */}
            {acc.data && acc.data.total > 0 && (
              <span className="rounded-full bg-emerald-100 px-3 py-1.5 text-xs font-bold text-emerald-800">
                ✔ terverifikasi: {acc.data.match}/{acc.data.total} cocok ({acc.data.pct}%)
              </span>
            )}
            <button
              onClick={() => { meas.refresh(); acc.refresh(); }}
              className="inline-flex items-center gap-1.5 rounded-lg border border-stone-200 px-3 py-1.5 text-xs font-medium text-stone-600 transition hover:bg-stone-100"
            >
              <RefreshCw size={13} className={meas.loading ? "animate-spin" : ""} /> Refresh
            </button>
          </div>
        }
      >
        {meas.loading && !meas.data && (
          <p className="py-6 text-center text-sm text-stone-400">memuat rekaman…</p>
        )}
        {meas.data && (
          <MeasurementTable
            rows={meas.data}
            qualityOf={qualityOf}
            onDetail={setDetail}
            verifiedOf={(name) => verifiedNames.has(name)} // B9: ✔ di tabel
          />
        )}
      </Section>

      {detail && (
        <MeasurementModal
          m={detail}
          preds={pred.data ?? []}
          onClose={() => setDetail(null)}
          onVerified={acc.refresh} // B9: stempel dipasang → skor segar lagi
        />
      )}
    </div>
  );
}
