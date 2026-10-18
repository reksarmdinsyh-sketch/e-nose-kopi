import Sparkline from "./Sparkline";

// SensorCard — satu kartu untuk satu kanal sensor (B6b: ringkasan VOLT dari
// rekaman terbaru, menggantikan angka ADC dummy).
// Isi kartu: nama + gas target + rentang min→maks (V) + sparkline deretnya.
// Warna garis tetap dari lib/constants.js supaya konsisten dengan grafik besar.
export default function SensorCard({ sensor, points = [] }) {
  const n = points.length;
  const min = n ? Math.min(...points) : null;
  const max = n ? Math.max(...points) : null;
  // Arah: bandingkan nilai akhir dengan awal deret (respons selama rekaman)
  const delta = n > 1 ? points[n - 1] - points[0] : 0;

  return (
    <div className="rounded-xl border border-stone-200 bg-white p-4 shadow-sm">
      <div className="flex items-center justify-between">
        <p className="text-sm font-semibold text-stone-700">{sensor.name}</p>
        <span className="h-2 w-2 rounded-full" style={{ backgroundColor: sensor.color }} />
      </div>
      <p className="text-[11px] text-stone-400">{sensor.target}</p>

      <p className="mt-2 flex items-baseline gap-1.5">
        <span className="text-lg font-bold tabular-nums text-stone-800">
          {min == null ? "—" : `${min.toFixed(3)}–${max.toFixed(3)}`}
        </span>
        <span className="text-[10px] uppercase tracking-wide text-stone-400">V</span>
        {delta !== 0 && (
          <span
            className={`ml-auto text-xs font-semibold ${
              delta > 0 ? "text-emerald-600" : "text-red-500"
            }`}
          >
            {delta > 0 ? "▲ naik" : "▼ turun"}
          </span>
        )}
      </p>

      <div className="mt-2">
        {/* min/max dikirim = rentang data asli: default Sparkline 0–4095 (ADC)
            akan meratakan kurva volt yang kecil */}
        <Sparkline points={points} color={sensor.color} min={min ?? 0} max={max ?? 1} />
      </div>
    </div>
  );
}
