import { useState } from "react";
import { Bar, BarChart, CartesianGrid, Legend, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import Section from "../components/common/Section";
import { Galat, Kartu, Lencana, Sel, Tabel } from "../components/common/Ui";
import { api, usePoll } from "../data/api";
import { angka, persen, waktu } from "../lib/format";

// D5: penghitung kesehatan penerimaan — masuk, diterima, ditolak, duplikat
// beserta lajunya — dan isi tabel surat mati (muatan ditolak + alasan).

export default function PenerimaanPage() {
  const [jam, setJam] = useState(24);
  const p = usePoll(() => api.penerimaan(jam), 5000, [jam]);
  const sm = usePoll(() => api.suratMati(50), 5000);
  const t = p.data?.total ?? {};
  const perJam = (p.data?.per_jam ?? []).map((r) => ({ ...r, jamTeks: new Date(r.jam).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" }) }));
  const laju = (k) => (jam ? `${angka(Math.round((t[k] ?? 0) / jam))} / jam` : "");

  return (
    <div className="space-y-5">
      <div className="flex items-center gap-2 text-sm">
        Jendela:
        {[1, 6, 24, 168].map((j) => (
          <button key={j} onClick={() => setJam(j)} className={`rounded-full px-3 py-1 text-xs font-medium ${jam === j ? "bg-amber-700 text-white" : "border border-stone-300 text-stone-600"}`}>
            {j < 24 ? `${j} jam` : `${j / 24} hari`}
          </button>
        ))}
      </div>
      <Galat error={p.error} />
      <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
        <Kartu label="Masuk" nilai={angka(t.masuk ?? 0)} sub={laju("masuk")} />
        <Kartu label="Diterima" nilai={angka(t.diterima ?? 0)} sub={laju("diterima")} warna="text-emerald-700" />
        <Kartu label="Ditolak" nilai={angka(t.ditolak ?? 0)} sub={`laju penolakan ${persen(t.ditolak ?? 0, t.masuk)}`} warna="text-red-700" />
        <Kartu label="Duplikat dibuang" nilai={angka(t.duplikat ?? 0)} sub={`laju duplikat ${persen(t.duplikat ?? 0, t.masuk)}`} warna="text-amber-700" />
      </div>

      <Section title="Pesan per jam (D5)" subtitle="Penghitung penerimaan per jam UTC, ditampilkan dalam waktu lokal">
        <ResponsiveContainer width="100%" height={240}>
          <BarChart data={perJam}>
            <CartesianGrid stroke="#eee" />
            <XAxis dataKey="jamTeks" />
            <YAxis width={50} />
            <Tooltip />
            <Legend />
            <Bar dataKey="diterima" stackId="a" fill="#185636" />
            <Bar dataKey="ditolak" stackId="a" fill="#842020" />
            <Bar dataKey="duplikat" stackId="a" fill="#D9A441" />
          </BarChart>
        </ResponsiveContainer>
      </Section>

      <div className="grid gap-5 lg:grid-cols-2">
        <Section title="Per perangkat">
          <Tabel kolom={["Perangkat", "Masuk", "Diterima", "Ditolak", "Duplikat", "Laju tolak"]}>
            {(p.data?.per_perangkat ?? []).map((r) => (
              <tr key={r.device_id}>
                <Sel mono>{r.device_id}</Sel><Sel>{angka(r.masuk)}</Sel><Sel>{angka(r.diterima)}</Sel>
                <Sel>{angka(r.ditolak)}</Sel><Sel>{angka(r.duplikat)}</Sel><Sel>{persen(r.ditolak, r.masuk)}</Sel>
              </tr>
            ))}
          </Tabel>
        </Section>
        <Section title="Alasan penolakan">
          <Tabel kolom={["Alasan", "Jumlah"]} kosong="Tidak ada penolakan pada jendela ini.">
            {(p.data?.alasan_penolakan ?? []).map((r) => (
              <tr key={r.alasan}><Sel mono>{r.alasan}</Sel><Sel>{angka(r.jumlah)}</Sel></tr>
            ))}
          </Tabel>
        </Section>
      </div>

      <Section title="Surat mati — 50 penolakan terakhir" subtitle="Muatan disimpan utuh di basis data; di sini hanya cuplikan 400 byte pertama"
        actions={<a className="text-sm text-amber-700 underline" href="/api/surat-mati.csv">Unduh CSV</a>}>
        <Galat error={sm.error} />
        <Tabel kolom={["#", "Waktu terima", "Topik", "Alasan", "Rincian", "Ukuran", "Cuplikan muatan"]} kosong="Belum ada muatan yang ditolak.">
          {(sm.data ?? []).map((r) => (
            <tr key={r.id} className="align-top">
              <Sel>{r.id}</Sel>
              <Sel>{waktu(r.ts_terima)}</Sel>
              <Sel mono>{r.topik}</Sel>
              <Sel><Lencana warna="merah">{r.alasan}</Lencana></Sel>
              <td className="max-w-xs px-3 py-2 text-xs text-stone-600">{r.rincian}</td>
              <Sel>{angka(r.ukuran_byte)} B</Sel>
              <td className="max-w-md truncate px-3 py-2 font-mono text-xs text-stone-500" title={r.cuplikan_muatan}>{r.cuplikan_muatan}</td>
            </tr>
          ))}
        </Tabel>
      </Section>
    </div>
  );
}
