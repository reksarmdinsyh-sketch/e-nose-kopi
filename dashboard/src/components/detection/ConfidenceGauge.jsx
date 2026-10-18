import { formatPercent } from "../../lib/format";

// ConfidenceGauge — cincin progres (SVG) untuk menampilkan confidence AI (0–1).
// Cara kerjanya: sebuah lingkaran digambar dengan garis putus-putus
// (strokeDasharray = panjang keliling lingkaran). Menggeser titik mulai garis
// (strokeDashoffset) membuatnya TAMPAK seperti progres melingkar di atas ring abu-abu.
//
// Warna mengikuti tingkat keyakinan (boleh disesuaikan):
//   >= 80% hijau · 50–79% kuning · < 50% merah
export default function ConfidenceGauge({ value = 0, size = 140, stroke = 12 }) {
  const radius = (size - stroke) / 2;
  const circumference = 2 * Math.PI * radius;
  const clamped = Math.min(1, Math.max(0, value)); // jaga agar selalu 0–1
  const offset = circumference * (1 - clamped);

  const color =
    clamped >= 0.8 ? "#059669" : clamped >= 0.5 ? "#d97706" : "#dc2626";

  return (
    <div className="relative shrink-0" style={{ width: size, height: size }}>
      {/* -rotate-90: titik nol SVG ada di kanan; diputar agar mulai dari atas */}
      <svg width={size} height={size} className="-rotate-90">
        <circle
          cx={size / 2}
          cy={size / 2}
          r={radius}
          fill="none"
          stroke="#e7e5e4" /* ring dasar abu-abu */
          strokeWidth={stroke}
        />
        <circle
          cx={size / 2}
          cy={size / 2}
          r={radius}
          fill="none"
          stroke={color}
          strokeWidth={stroke}
          strokeLinecap="round"
          strokeDasharray={circumference}
          strokeDashoffset={offset}
          style={{ transition: "stroke-dashoffset 0.4s ease" }}
        />
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center">
        <span className="text-2xl font-bold" style={{ color }}>
          {formatPercent(clamped)}
        </span>
        <span className="text-[10px] uppercase tracking-widest text-stone-400">
          confidence
        </span>
      </div>
    </div>
  );
}
