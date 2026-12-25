// Grafik.jsx — gaya grafik bersama: batang membulat, donat, dan tooltip ungu.
import { Bar, BarChart, CartesianGrid, Cell, Pie, PieChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { angka } from "../../lib/format";

export const SUMBU = { tick: { fontSize: 11, fill: "#7D7A96" }, axisLine: false, tickLine: false };
export const GRID = { stroke: "#EFEDF8", vertical: false };

export function KotakTip({ children }) {
  return <div className="rounded-xl border border-[#E7E4F6] bg-white px-3 py-2 text-xs text-[#2B2840] shadow-lg shadow-[#7C6CF0]/10">{children}</div>;
}

export function Legenda({ isi }) {
  return (
    <div className="flex flex-wrap gap-3 text-xs text-[#5B5875]">
      {isi.map((i) => <span key={i.nama} className="flex items-center gap-1.5"><span className="h-2.5 w-2.5 rounded-full" style={{ background: i.warna }} />{i.nama}</span>)}
    </div>
  );
}

// Batang berdampingan. seri: [{ kunci, nama, warna }]
export function Batang({ data, x, seri, tinggi = 240, kosong = "Belum ada pesan pada jendela ini." }) {
  if (!data.length) return <div className="flex items-center justify-center text-sm text-[#7D7A96]" style={{ height: tinggi }}>{kosong}</div>;
  return (
    <ResponsiveContainer width="100%" height={tinggi}>
      <BarChart data={data} barGap={3} margin={{ left: 0, right: 8, top: 8 }}>
        <CartesianGrid {...GRID} />
        <XAxis dataKey={x} {...SUMBU} />
        <YAxis width={52} {...SUMBU} tickFormatter={angka} allowDecimals={false} />
        <Tooltip cursor={{ fill: "#F6F4FF" }} content={({ active, payload, label }) => active && payload?.length ? (
          <KotakTip><b>{label}</b>{payload.map((p) => <div key={p.dataKey}>{p.name}: <b>{angka(p.value)}</b></div>)}</KotakTip>) : null} />
        {seri.map((s) => <Bar key={s.kunci} dataKey={s.kunci} name={s.nama} fill={s.warna} radius={[5, 5, 0, 0]} maxBarSize={26} isAnimationActive={false} />)}
      </BarChart>
    </ResponsiveContainer>
  );
}

// Donat dengan angka total di tengah. isi: [{ nama, nilai, warna }]
export function Donat({ isi, judul }) {
  const total = isi.reduce((a, b) => a + b.nilai, 0);
  const ada = isi.filter((i) => i.nilai > 0);
  return (
    <div className="flex flex-wrap items-center justify-center gap-5">
      <ul className="min-w-32 flex-1 space-y-2.5 text-sm text-[#2B2840]">
        {isi.map((i) => (
          <li key={i.nama} className="flex items-center gap-2">
            <span className="h-2.5 w-2.5 rounded-full" style={{ background: i.warna }} />{i.nama}
            <b className="ml-auto tabular-nums">{angka(i.nilai)}</b>
          </li>
        ))}
      </ul>
      <div className="relative h-44 w-44 shrink-0">
        <PieChart width={176} height={176}>
          <Pie data={total ? ada : [{ nama: "-", nilai: 1, warna: "#EEEBFF" }]} dataKey="nilai" nameKey="nama" innerRadius={62} outerRadius={82}
            paddingAngle={ada.length > 1 ? 4 : 0} cornerRadius={8} startAngle={90} endAngle={-270} stroke="none" isAnimationActive={false}>
            {(total ? ada : [{ nama: "-", warna: "#EEEBFF" }]).map((i) => <Cell key={i.nama} fill={i.warna} />)}
          </Pie>
        </PieChart>
        <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center">
          <span className="text-xs text-[#7D7A96]">{judul}</span>
          <span className="text-2xl font-bold text-[#16142B]">{angka(total)}</span>
        </div>
      </div>
    </div>
  );
}
