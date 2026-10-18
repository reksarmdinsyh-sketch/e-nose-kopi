import { ADC_MIN, ADC_MAX } from "../../lib/constants";

// Sparkline — grafik garis SANGAT kecil (tanpa sumbu) untuk kartu sensor.
// Jawabannya bukan "berapa nilainya" tapi "sedang naik/turun/diam?".
// Murni SVG: titik-titik diubah jadi path "M x,y L x,y L x,y …".
export default function Sparkline({
  points = [],
  color = "#a8a29e",
  width = 120,
  height = 36,
  min = ADC_MIN,
  max = ADC_MAX,
}) {
  if (points.length < 2) return null;

  const stepX = width / (points.length - 1);
  // span 0 (deres datar, min==max) → pakai 1 supaya tidak bagi-nol
  const span = max - min || 1;
  const scaleY = (v) => height - ((v - min) / span) * (height - 4) - 2;

  const d = points
    .map((v, i) => `${i === 0 ? "M" : "L"}${(i * stepX).toFixed(1)},${scaleY(v).toFixed(1)}`)
    .join(" ");

  return (
    // viewBox + preserveAspectRatio="none": lebar mengikuti kartu
    <svg viewBox={`0 0 ${width} ${height}`} preserveAspectRatio="none" className="h-9 w-full">
      <path d={d} fill="none" stroke={color} strokeWidth="1.5" />
    </svg>
  );
}
