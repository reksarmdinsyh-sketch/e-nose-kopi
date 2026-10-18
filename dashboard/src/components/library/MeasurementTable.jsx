import { Eye, Download } from "lucide-react";
import { formatDateTime, formatNumber } from "../../lib/format";

// MeasurementTable — daftar rekaman ASLI dari backend (B6).
// Pengganti SessionTable (yang dulu makan mockSessions). Beda prinsip:
// unduhan TIDAK dirangkai di browser, melainkan minta langsung ke backend —
// server yang menulis data, server pula yang menerbitkan dokumennya.
//
// qualityOf(name): fungsi dari halaman → "ok" | "degraded" | null
//   (dihitung dari bendera quality Kontrak v2.1 di tabel predictions).

const th = "py-2 pr-4 font-medium";
const td = "py-2.5 pr-4 align-middle";

function StatusBadge({ status }) {
  const m = {
    done: "bg-emerald-100 text-emerald-800",
    active: "bg-amber-100 text-amber-800 animate-pulse",
    aborted: "bg-rose-100 text-rose-800",
  };
  return (
    <span className={`rounded-full px-2.5 py-0.5 text-xs font-semibold ${m[status] ?? "bg-stone-100 text-stone-500"}`}>
      {status}
    </span>
  );
}

export function QualityBadge({ q }) {
  // Bendera kualitas kontrak v2.1 → warna tegas, sesuai prinsip modul:
  // data degraded ditandai berani, BUKAN disembunyikan.
  if (q === "ok")
    return <span className="rounded-full bg-emerald-100 px-2.5 py-0.5 text-xs font-semibold text-emerald-800">OK</span>;
  if (q === "degraded")
    return <span className="rounded-full bg-rose-100 px-2.5 py-0.5 text-xs font-bold text-rose-700">DEGRADED</span>;
  return <span className="rounded-full bg-stone-100 px-2.5 py-0.5 text-xs text-stone-400">—</span>;
}

export default function MeasurementTable({ rows, qualityOf, onDetail, verifiedOf }) {
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-stone-200 text-left text-xs uppercase tracking-wide text-stone-400">
            <th className={th}>Measurement_ID</th>
            <th className={th}>Spesies</th>
            <th className={th}>Mulai</th>
            <th className={th}>Durasi</th>
            <th className={th}>Sampel</th>
            <th className={th}>Status</th>
            <th className={th}>Kualitas</th>
            <th className="py-2 font-medium">Aksi</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((m) => (
            <tr key={m.id} className="border-b border-stone-100 last:border-0 hover:bg-stone-50">
              <td className={`${td} font-mono text-xs font-medium text-stone-700`}>{m.name}</td>
              <td className={td}>
                <span className="rounded-full bg-amber-100 px-2.5 py-0.5 text-xs font-semibold capitalize text-amber-800">
                  {(m.species || "?").toLowerCase()}
                </span>
              </td>
              <td className={`${td} font-mono text-xs text-stone-500`}>
                {formatDateTime(new Date(m.started_at.replace(" ", "T")))}
              </td>
              <td className={`${td} text-xs text-stone-500`}>{m.duration_s} s</td>
              <td className={`${td} font-mono text-xs text-stone-500`}>
                {formatNumber(m.actual_count)}
                {m.expected_count != null && m.expected_count !== m.actual_count && (
                  <span className="text-rose-600" title="klaim pengirim ≠ hitungan DB">
                    /{m.expected_count}
                  </span>
                )}
              </td>
              <td className={td}><StatusBadge status={m.status} /></td>
              <td className={td}>
                <span className="inline-flex items-center gap-1">
                  <QualityBadge q={qualityOf(m.name)} />
                  {/* B9: lencana kecil penanda sudah distempel admin */}
                  {verifiedOf?.(m.name) && <span title="sudah diverifikasi">✔</span>}
                </span>
              </td>
              <td className="py-2.5">
                <div className="flex flex-wrap items-center gap-1.5">
                  <button
                    onClick={() => onDetail(m)}
                    className="inline-flex items-center gap-1 rounded-md border border-stone-200 px-2 py-1 text-[11px] font-medium text-stone-600 transition hover:bg-stone-100"
                  >
                    <Eye size={12} /> Detail
                  </button>
                  <a
                    href={`/api/measurements/${m.name}.csv`}
                    className="inline-flex items-center gap-1 rounded-md border border-stone-200 px-2 py-1 text-[11px] font-medium text-stone-600 transition hover:bg-stone-100"
                    title="Unduh CSV mentah §17.4 dari backend"
                  >
                    <Download size={12} /> CSV
                  </a>
                  <a
                    href={`/api/measurements/${m.name}/report.pdf`}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1 rounded-md border border-stone-200 px-2 py-1 text-[11px] font-medium text-stone-600 transition hover:bg-stone-100"
                    title="Buka laporan PDF dari backend"
                  >
                    <Download size={12} /> PDF
                  </a>
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {rows.length === 0 && (
        <p className="py-6 text-center text-sm text-stone-400">
          Belum ada rekaman — jalankan publisher dummy (node publisher.js).
        </p>
      )}
    </div>
  );
}
