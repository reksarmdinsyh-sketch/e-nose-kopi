import ConfidenceGauge from "./ConfidenceGauge";
import { QualityBadge } from "../library/MeasurementTable";
import { formatRelative, formatTime } from "../../lib/format";

// DetectionPanel — PANEL HERO dashboard (B6b: LIVE dari /api/predictions).
// Menjawab: kopi apa terdeteksi terakhir, seberapa yakin, dan PENTING —
// apakah datanya layak dipercaya (bendera kualitas Kontrak v2.1).
//
// Keputusan bersama: panel "Top-3 probabilitas" disembunyikan — model &
// kontrak hanya melaporkan Top-1; menampilkan angka kelas lain = mengarang.
// Kursi kanannya diganti status kualitas, yang jujur dan lebih bermakna.
export default function DetectionPanel({ data }) {
  if (!data) {
    return (
      <div className="flex h-32 animate-pulse items-center justify-center rounded-lg bg-stone-50 text-sm text-stone-400">
        Menunggu inferensi dari alat… (jalankan publisher / alat)
      </div>
    );
  }

  const { prediction, confidence, ts, device_id, measurement_name } = data;
  const degraded = data.warmed_up === false || data.features_in_range === false;
  const adaBendera = data.warmed_up != null || data.features_in_range != null;

  return (
    <div className="flex flex-col gap-6 md:flex-row md:items-center">
      {/* Kiri: jawaban utama */}
      <div className="flex-1">
        <p className="text-xs font-medium uppercase tracking-widest text-stone-400">
          Kopi terdeteksi
        </p>
        <p className="mt-1 text-4xl font-extrabold uppercase tracking-tight text-amber-900 md:text-5xl">
          {prediction}
        </p>
        <p className="mt-3 text-xs text-stone-400">
          {device_id}
          {measurement_name ? ` · ${measurement_name}` : ""} · {formatRelative(ts)} · pukul{" "}
          {formatTime(new Date(ts))}
        </p>
      </div>

      {/* Tengah: cincin confidence */}
      <ConfidenceGauge value={confidence} />

      {/* Kanan: kualitas data (pengganti Top-3 — jujur sesuai kontrak) */}
      <div className="flex-1 md:max-w-xs">
        <p className="mb-2.5 text-xs font-medium uppercase tracking-widest text-stone-400">
          Kualitas data
        </p>
        <div className="flex items-center gap-2">
          <QualityBadge q={adaBendera ? (degraded ? "degraded" : "ok") : null} />
          <span className="text-xs text-stone-400">
            {!adaBendera
              ? "payload lawas v2.0 (tanpa bendera)"
              : degraded
                ? "sensor belum stabil / fitur di luar rentang latih — jangan dipercaya penuh"
                : "sensor stabil & fitur dalam rentang data latih"}
          </span>
        </div>
      </div>
    </div>
  );
}
