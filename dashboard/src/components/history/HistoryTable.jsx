import { formatDateTime, formatPercent } from "../../lib/format";
import { QualityBadge } from "../library/MeasurementTable";

// HistoryTable — log inferensi ASLI (B6b), diisi dari /api/predictions
// yang dibaca subscriber dari MQTT dan disimpan ke MySQL.
// Kolom Kualitas menampilkan bendera degraded dari payload (Kontrak v2.1).
export default function HistoryTable({ rows = [] }) {
  const visible = rows.slice(0, 10);

  return (
    <div className="overflow-x-auto">
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-stone-200 text-left text-xs uppercase tracking-wide text-stone-400">
            <th className="px-3 py-2">Waktu</th>
            <th className="px-3 py-2">Prediksi</th>
            <th className="px-3 py-2">Confidence</th>
            <th className="px-3 py-2">Kualitas</th>
            <th className="px-3 py-2">Sesi rekaman</th>
          </tr>
        </thead>
        <tbody>
          {visible.map((r, i) => {
            const adaBendera = r.warmed_up != null || r.features_in_range != null;
            const degraded = r.warmed_up === false || r.features_in_range === false;
            return (
              <tr
                key={r.id ?? i}
                className="border-b border-stone-100 transition hover:bg-stone-50"
              >
                <td className="whitespace-nowrap px-3 py-2.5 font-mono text-xs text-stone-600">
                  {formatDateTime(new Date(r.ts))}
                </td>
                <td className="px-3 py-2.5">
                  <span className="rounded bg-amber-50 px-2 py-0.5 text-xs font-medium text-amber-700">
                    {r.prediction}
                  </span>
                </td>
                <td className="px-3 py-2.5">
                  <div className="flex items-center gap-2">
                    <span className="w-10 font-medium text-stone-700">
                      {formatPercent(r.confidence)}
                    </span>
                    <div className="h-1.5 w-16 overflow-hidden rounded-full bg-stone-100">
                      <div
                        className="h-full rounded-full bg-amber-500"
                        style={{ width: `${Math.round(r.confidence * 100)}%` }}
                      />
                    </div>
                  </div>
                </td>
                <td className="px-3 py-2.5">
                  <QualityBadge q={adaBendera ? (degraded ? "degraded" : "ok") : null} />
                </td>
                <td className="px-3 py-2.5 font-mono text-xs text-stone-500">
                  {r.measurement_name ?? "—"}
                </td>
              </tr>
            );
          })}
          {visible.length === 0 && (
            <tr>
              <td colSpan={5} className="px-3 py-8 text-center text-sm text-stone-400">
                Belum ada inferensi tercatat.
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}
