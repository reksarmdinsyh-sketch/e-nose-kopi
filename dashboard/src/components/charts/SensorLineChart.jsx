import { useState } from "react";
import {
  LineChart, Line, XAxis, YAxis, Tooltip,
  CartesianGrid, ResponsiveContainer,
} from "recharts";
import { SENSORS, ADC_MAX } from "../../lib/constants";

// SensorLineChart — grafik garis 8 sensor dengan CHIP PILIHAN.
// 8 garis sekaligus terlalu ramai, jadi pengguna memilih sensor mana
// yang ditampilkan (klik chip untuk hidup/mati). Ini state interaktif
// pertama kita selain jam di Header.
//
// isAnimationActive={false} → PENTING untuk real-time nanti: animasi
// Recharts membuat garis "goyang" saat data masuk tiap detik.
// yDomain/unit ditambahkan di B6: mock lama memakai skala ADC 0..4095,
// sedangkan data asli backend adalah VOLT (0..~1) → modal rekaman mengirim
// yDomain={[0,"auto"]} agar kurva kecil tetap terlihat. Default tak berubah.
export default function SensorLineChart({ data, defaultSelected = ["mq3", "mq135", "tgs2620"], showChips = true, yDomain = [0, ADC_MAX], unit = "" }) {
  const [selected, setSelected] = useState(defaultSelected);

  const toggle = (id) =>
    setSelected((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );

  return (
    <div>
      {/* Chip pemilih sensor (disembunyikan di halaman Sampling: semua tampil) */}
      {showChips && (<div className="mb-3 flex flex-wrap gap-2">
        {SENSORS.map((s) => {
          const active = selected.includes(s.id);
          return (
            <button
              key={s.id}
              onClick={() => toggle(s.id)}
              className={`rounded-full border px-2.5 py-1 text-[11px] font-medium transition ${
                active
                  ? "border-transparent text-white"
                  : "border-stone-200 bg-white text-stone-400 hover:border-stone-300"
              }`}
              style={active ? { backgroundColor: s.color } : undefined}
            >
              {s.name}
            </button>
          );
        })}
      </div>
      )}

      <div className="h-64">
        <ResponsiveContainer width="100%" height="100%">
          <LineChart data={data} margin={{ top: 4, right: 8, bottom: 0, left: -16 }}>
            <CartesianGrid stroke="#f5f5f4" strokeDasharray="3 3" vertical={false} />
            <XAxis
              dataKey="label"
              tick={{ fontSize: 10, fill: "#a8a29e" }}
              tickLine={false}
              axisLine={false}
              minTickGap={40}
            />
            <YAxis
              domain={yDomain}
              tick={{ fontSize: 10, fill: "#a8a29e" }}
              tickLine={false}
              axisLine={false}
            />
            <Tooltip
              contentStyle={{ fontSize: 12, borderRadius: 8, border: "1px solid #e7e5e4" }}
              formatter={(value, name) => [`${Number(value).toFixed(4)}${unit}`, name]}
            />
            {SENSORS.filter((s) => selected.includes(s.id)).map((s) => (
              <Line
                key={s.id}
                type="monotone"
                dataKey={s.id}
                name={s.name}
                stroke={s.color}
                strokeWidth={2}
                dot={false}
                isAnimationActive={false}
              />
            ))}
          </LineChart>
        </ResponsiveContainer>
      </div>
    </div>
  );
}
