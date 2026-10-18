import { X, Download } from "lucide-react";
import SensorLineChart from "../charts/SensorLineChart";
import { SENSORS } from "../../lib/constants";
import { api, usePoll } from "../../data/api";
import { QualityBadge } from "./MeasurementTable";
import VerifyPanel from "./VerifyPanel"; // B9: petak stempel admin per sesi

// MeasurementModal — panel detail SATU rekaman (keputusan B6: modal, bukan
// halaman terpisah). Isinya bahan yang sama dengan laporan PDF, tapi hidup:
// metadata, grafik 8 kanal (volt), prediksi + kualitas, tombol unduh.
//
// Chart butuh baris {label, mq3, mq6, ...}; backend mengirim kolom panjang
// (mq3_v, tgs2600_v, t_s) → dipetakan sekali di sini.

function toChartRows(samples) {
  return samples.map((r) => {
    const row = { label: `${r.t_s}s` };
    for (const s of SENSORS) row[s.id] = r[`${s.id}_v`];
    return row;
  });
}

function Meta({ k, v }) {
  return (
    <div>
      <div className="text-[10px] uppercase tracking-wide text-stone-400">{k}</div>
      <div className="text-xs font-medium text-stone-700">{v ?? "—"}</div>
    </div>
  );
}

export default function MeasurementModal({ m, preds, onClose, onVerified }) {
  // Prediksi & kualitas utk rekaman ini (parent sudah fetch sekali utk semua).
  const mine = preds.filter((p) => p.measurement_name === m.name);
  const degraded = mine.some(
    (p) => p.warmed_up === false || p.features_in_range === false
  );

  // Grafik diambil SEKALI saat modal dibuka (deret 60–500 titik; tidak perlu
  // dipoll seperti daftar — rekaman yang sudah 'done' tidak berubah lagi).
  const samp = usePoll(() => api.samples(m.name), 0, [m.name]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
      onClick={onClose} // klik area gelap = tutup
    >
      <div
        className="max-h-[90vh] w-full max-w-3xl overflow-y-auto rounded-xl bg-white shadow-xl"
        onClick={(e) => e.stopPropagation()} // klik di dalam panel JANGAN menutup
      >
        {/* -- kepala panel -- */}
        <div className="sticky top-0 flex items-center justify-between gap-2 border-b border-stone-100 bg-white px-5 py-3">
          <div>
            <div className="font-mono text-sm font-semibold text-stone-800">{m.name}</div>
            <div className="text-xs text-stone-400">
              {(m.species || "?")} · {m.bean_state || "?"} · {m.daq_id}
            </div>
          </div>
          <div className="flex items-center gap-2">
            <QualityBadge q={mine.length ? (degraded ? "degraded" : "ok") : null} />
            <button onClick={onClose} className="rounded-lg p-1.5 text-stone-400 hover:bg-stone-100">
              <X size={18} />
            </button>
          </div>
        </div>

        <div className="grid gap-5 p-5">
          {/* -- metadata ringkas -- */}
          <div className="grid grid-cols-3 gap-3 md:grid-cols-4">
            <Meta k="Kopi / Aliquot" v={`${m.coffee_id ?? "—"} / ${m.aliquot_id ?? "—"}`} />
            <Meta k="Massa (g)" v={m.mass_g} />
            <Meta k="Ruang T / RH" v={`${m.room_t_c ?? "—"}°C / ${m.room_rh_pct ?? "—"}%`} />
            <Meta k="Durasi / Fs" v={`${m.duration_s} s / ${m.fs_hz} Hz`} />
            <Meta k="Batch / Grup" v={`${m.batch_id ?? "—"} / ${m.group_no ?? "—"}`} />
            <Meta k="Operator / QC" v={`${m.operator ?? "—"} / ${m.qc_flag}`} />
            <Meta k="Klaim / Nyata" v={`${m.expected_count ?? "—"} / ${m.actual_count}`} />
            <Meta k="Firmware" v={m.fw_version ?? "—"} />
          </div>

          {/* -- grafik deret sensor (volt, skala otomatis) -- */}
          <div>
            <div className="mb-2 text-xs font-semibold uppercase tracking-wide text-stone-500">
              Kurva sensor (volt)
            </div>
            {samp.loading && <p className="py-8 text-center text-xs text-stone-400">memuat deret…</p>}
            {samp.error && <p className="py-8 text-center text-xs text-rose-500">gagal: {samp.error.message}</p>}
            {samp.data && (
              <SensorLineChart
                data={toChartRows(samp.data)}
                yDomain={[0, "auto"]}
                unit="V"
                defaultSelected={["mq135", "tgs2602", "mq3"]}
              />
            )}
          </div>

          {/* -- prediksi pada rekaman ini -- */}
          <div>
            <div className="mb-2 text-xs font-semibold uppercase tracking-wide text-stone-500">
              Prediksi model
            </div>
            {mine.length === 0 ? (
              <p className="text-xs text-stone-400">belum ada prediksi tercatat.</p>
            ) : (
              <table className="w-full font-mono text-xs text-stone-600">
                <tbody>
                  {mine.map((p, i) => {
                    const deg = p.warmed_up === false || p.features_in_range === false;
                    return (
                      <tr key={i} className="border-b border-stone-100 last:border-0">
                        <td className="py-1.5 pr-3">{String(p.ts).slice(11, 19)}</td>
                        <td className="py-1.5 pr-3 font-semibold">{p.prediction}</td>
                        <td className="py-1.5 pr-3">{(p.confidence * 100).toFixed(1)}%</td>
                        <td className="py-1.5 pr-3">{p.inference_time_ms ?? "-"} ms</td>
                        <td className={`py-1.5 font-bold ${deg ? "text-rose-600" : "text-emerald-600"}`}>
                          {deg ? "DEGRADED" : "OK"}
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            )}
          </div>

          {/* -- B9: stempel verifikasi admin per sesi -- */}
          <VerifyPanel m={m} onChanged={onVerified} />

          {/* -- unduhan resmi dari backend -- */}
          <div className="flex flex-wrap gap-2 border-t border-stone-100 pt-4">
            <a
              href={`/api/measurements/${m.name}.csv`}
              className="inline-flex items-center gap-1.5 rounded-lg bg-amber-600 px-3 py-2 text-xs font-semibold text-white transition hover:bg-amber-700"
            >
              <Download size={14} /> CSV mentah (§17.4)
            </a>
            <a
              href={`/api/measurements/${m.name}/report.pdf`}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1.5 rounded-lg border border-amber-600 px-3 py-2 text-xs font-semibold text-amber-700 transition hover:bg-amber-50"
            >
              <Download size={14} /> Laporan PDF
            </a>
            {m.notes && <span className="ml-auto self-center text-xs italic text-stone-400">“{m.notes}”</span>}
          </div>
        </div>
      </div>
    </div>
  );
}
