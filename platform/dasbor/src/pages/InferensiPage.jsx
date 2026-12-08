import { useMemo, useState } from "react";
import { CartesianGrid, Legend, Line, LineChart, ResponsiveContainer, Scatter, ScatterChart, Tooltip, XAxis, YAxis } from "recharts";
import Section from "../components/common/Section";
import { Galat, Lencana, Sel, Tabel } from "../components/common/Ui";
import { api, usePoll } from "../data/api";
import { jamSaja, waktu } from "../lib/format";

// D3: deret waktu hasil inferensi terakhir per perangkat, dengan penyaring
// rentang waktu. Data sintetis disembunyikan kecuali diminta.

const RENTANG = [
  { id: "15m", teks: "15 menit", menit: 15 },
  { id: "1j", teks: "1 jam", menit: 60 },
  { id: "6j", teks: "6 jam", menit: 360 },
  { id: "24j", teks: "24 jam", menit: 1440 },
  { id: "khusus", teks: "Khusus" },
];
const WARNA_GAS = ["#265C91", "#964B00", "#185636", "#462D6E"];
const kePenyaring = (lokal) => (lokal ? new Date(lokal).toISOString().replace(/\.\d+Z$/, "Z") : undefined);

export default function InferensiPage() {
  const perangkat = usePoll(api.perangkat, 30000);
  const [dev, setDev] = useState("");
  const [rentang, setRentang] = useState("1j");
  const [dari, setDari] = useState("");
  const [sampai, setSampai] = useState("");
  const [sintetis, setSintetis] = useState(false);

  const param = () => {
    const r = RENTANG.find((x) => x.id === rentang);
    const p = { device_id: dev || undefined, sintetis: sintetis ? 1 : 0, batas: 3000 };
    if (r?.menit) p.dari = new Date(Date.now() - r.menit * 60000).toISOString().replace(/\.\d+Z$/, "Z");
    else {
      p.dari = kePenyaring(dari);
      p.sampai = kePenyaring(sampai);
    }
    return p;
  };
  const { data, error } = usePoll(() => api.inferensi(param()), 5000, [dev, rentang, dari, sampai, sintetis]);
  const baris = data?.baris ?? [];

  const kls = baris.filter((b) => b.tugas === "klasifikasi");
  const reg = baris.filter((b) => b.tugas === "regresi");
  const label = useMemo(() => [...new Set(kls.map((b) => b.label))].sort(), [kls]);
  const gas = useMemo(() => [...new Set(reg.flatMap((b) => Object.keys(b.nilai ?? {})))].sort(), [reg]);
  const titikKls = kls.map((b) => ({ t: new Date(b.ts_efektif).getTime(), y: b.label_idx, label: b.label, skor: Math.max(...(b.skor ?? [0])), dev: b.device_id }));
  const titikReg = reg.map((b) => ({ t: new Date(b.ts_efektif).getTime(), ...(b.nilai ?? {}) }));

  const input = "rounded-lg border border-stone-300 px-2 py-1.5 text-sm";
  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center gap-2">
        <select className={input} value={dev} onChange={(e) => setDev(e.target.value)}>
          <option value="">Semua perangkat</option>
          {(perangkat.data ?? []).map((d) => <option key={d.device_id} value={d.device_id}>{d.device_id}</option>)}
        </select>
        {RENTANG.map((r) => (
          <button key={r.id} onClick={() => setRentang(r.id)}
            className={`rounded-full px-3 py-1 text-xs font-medium ${rentang === r.id ? "bg-amber-700 text-white" : "border border-stone-300 text-stone-600"}`}>{r.teks}</button>
        ))}
        {rentang === "khusus" && (
          <>
            <input type="datetime-local" className={input} value={dari} onChange={(e) => setDari(e.target.value)} />
            <span className="text-stone-400">s.d.</span>
            <input type="datetime-local" className={input} value={sampai} onChange={(e) => setSampai(e.target.value)} />
          </>
        )}
        <label className="ml-auto flex items-center gap-2 text-sm text-stone-600">
          <input type="checkbox" checked={sintetis} onChange={(e) => setSintetis(e.target.checked)} /> tampilkan data sintetis
        </label>
      </div>
      <Galat error={error} />

      {kls.length > 0 && (
        <Section title="Hasil klasifikasi (D3)" subtitle={`${kls.length} hasil · sumbu y = indeks label`}>
          <ResponsiveContainer width="100%" height={260}>
            <ScatterChart margin={{ left: 10, right: 20 }}>
              <CartesianGrid stroke="#eee" />
              <XAxis dataKey="t" type="number" domain={["dataMin", "dataMax"]} tickFormatter={(t) => jamSaja(new Date(t))} />
              <YAxis dataKey="y" type="number" allowDecimals={false} width={30} />
              <Tooltip formatter={(v, n, p) => (n === "y" ? p.payload.label : v)} labelFormatter={() => ""}
                content={({ payload }) => payload?.[0] ? (
                  <div className="rounded border bg-white px-2 py-1 text-xs shadow">{waktu(new Date(payload[0].payload.t))}<br />{payload[0].payload.dev}: <b>{payload[0].payload.label}</b> (skor {payload[0].payload.skor.toFixed(2)})</div>) : null} />
              <Scatter data={titikKls} fill="#265C91" />
            </ScatterChart>
          </ResponsiveContainer>
          <div className="mt-2 flex flex-wrap gap-2 text-xs">{label.map((l) => <Lencana key={l}>{kls.find((b) => b.label === l)?.label_idx}: {l}</Lencana>)}</div>
        </Section>
      )}

      {reg.length > 0 && (
        <Section title="Hasil regresi (D3)" subtitle={`${reg.length} hasil · konsentrasi (ppm)`}>
          <ResponsiveContainer width="100%" height={260}>
            <LineChart data={titikReg} margin={{ left: 10, right: 20 }}>
              <CartesianGrid stroke="#eee" />
              <XAxis dataKey="t" type="number" domain={["dataMin", "dataMax"]} tickFormatter={(t) => jamSaja(new Date(t))} />
              <YAxis width={40} />
              <Tooltip labelFormatter={(t) => waktu(new Date(t))} />
              <Legend />
              {gas.map((g, i) => <Line key={g} dataKey={g} dot={false} stroke={WARNA_GAS[i % 4]} strokeDasharray={i ? `${4 + 2 * i} 3` : undefined} isAnimationActive={false} />)}
            </LineChart>
          </ResponsiveContainer>
        </Section>
      )}

      <Section title="Hasil terakhir" subtitle={data ? `${waktu(data.dari)} — ${waktu(data.sampai)}` : ""}>
        <Tabel kolom={["Waktu", "Perangkat", "Model", "Hasil", "Latensi inferensi", "Mode", "Penanda"]} kosong="Tidak ada hasil inferensi pada rentang ini.">
          {baris.slice(-30).reverse().map((b, i) => (
            <tr key={i}>
              <Sel>{waktu(b.ts_efektif)}{!b.ts_sync && <Lencana warna="kuning" title="jam perangkat belum sinkron; waktu terima dipakai">ts_sync=false</Lencana>}</Sel>
              <Sel mono>{b.device_id}</Sel>
              <Sel mono>{b.model_id}</Sel>
              <Sel>{b.tugas === "klasifikasi" ? <b>{b.label}</b> : Object.entries(b.nilai ?? {}).map(([g, v]) => `${g} ${v} ppm`).join(" · ")}</Sel>
              <Sel>{(b.latensi_inferensi_us / 1000).toFixed(2)} ms</Sel>
              <Sel>{b.mode}</Sel>
              <Sel>
                {b.synthetic && <Lencana warna="ungu">sintetis</Lencana>}
                {b.di_luar_rentang && <Lencana warna="merah">di luar rentang</Lencana>}
              </Sel>
            </tr>
          ))}
        </Tabel>
      </Section>
    </div>
  );
}
