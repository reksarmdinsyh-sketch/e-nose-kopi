import { Download } from "lucide-react";
import { downloadCsv } from "../../lib/csv";
import { downloadJson } from "../../lib/json";
import { exportStamp } from "../../lib/download";
import { formatDateTime } from "../../lib/format";

// ExportButtons — dua tombol unduh untuk menu Riwayat:
//   CSV  → tabel datar, untuk dianalisis di Excel
//   JSON → struktur lengkap + metadata, untuk konsumsi program/API
// Fase 8: isi tombol ini diganti memanggil backend Rust
//         (GET /api/riwayat.csv dan GET /api/riwayat.json).
export default function ExportButtons({ rows = [] }) {
  // Dibuat di dalam handler supaya cap waktu = saat tombol DIKLIK
  const makeBase = () => `riwayat-enose-kopi-${exportStamp()}`;

  // Kolom mengikuti bentuk baris log INFERENSI (bukan rekaman sensor —
  // data sensor ada di modal detail Data Library, dengan ekspornya sendiri).
  const columns = [
    { label: "Waktu", value: (r) => formatDateTime(new Date(r.ts)) },
    { label: "Device", value: (r) => r.device_id },
    { label: "Prediksi", value: (r) => r.prediction },
    { label: "Confidence (%)", value: (r) => Math.round(r.confidence * 100) },
    { label: "Warmed", value: (r) => (r.warmed_up ? "YA" : "TIDAK") },
    { label: "Fitur dalam rentang", value: (r) => (r.features_in_range ? "YA" : "TIDAK") },
    { label: "Sesi rekaman", value: (r) => r.measurement_name ?? "" },
  ];

  const handleCsv = () => downloadCsv(`${makeBase()}.csv`, rows, columns);

  const handleJson = () =>
    downloadJson(`${makeBase()}.json`, {
      meta: {
        aplikasi: "E-Nose Kopi Dashboard",
        diekspor_pada: new Date().toISOString(),
        jumlah_baris: rows.length,
        sumber: "log inferensi asli dari MySQL via backend REST",
      },
      data: rows,
    });

  const btn =
    "inline-flex items-center gap-1.5 rounded-lg border border-stone-200 bg-white px-3 py-1.5 text-xs font-medium text-stone-600 transition hover:bg-stone-50";

  return (
    <div className="flex items-center gap-2">
      <button onClick={handleCsv} className={btn}>
        <Download size={14} /> CSV
      </button>
      <button onClick={handleJson} className={btn}>
        <Download size={14} /> JSON
      </button>
    </div>
  );
}
