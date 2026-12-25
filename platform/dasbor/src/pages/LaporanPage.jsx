import { useMemo, useState } from "react";
import { Download, Loader2 } from "lucide-react";
import Section from "../components/common/Section";
import { Galat, Sel, Tabel, Tombol } from "../components/common/Ui";
import { api, usePoll } from "../data/api";
import { waktu } from "../lib/format";

// Unduh laporan otomatis (PDF) untuk periode pilihan. PDF dibangkitkan server
// dengan rantai laporan_otomatis/ yang sama dengan laporan resmi (Bagian 12):
// kueri basis data → statistik → gnuplot → LaTeX. Isinya mencakup kesehatan
// penerimaan, ketersediaan perangkat, sebaran inferensi, kelatenan, dan
// kampanye OTA (ringkasan, lama per keadaan, diagram waktu).

const JAM = 3600000;
const keUtc = (d) => new Date(d).toISOString().replace(/\.\d+Z$/, "Z");
const lantaiJam = (t) => Math.floor(t / JAM) * JAM;
const atapJam = (t) => Math.ceil(t / JAM) * JAM;
// <input type="datetime-local"> memakai waktu lokal peramban (WIB).
const keLokal = (t) => {
  const d = new Date(t);
  const p = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
};

// Kelompokkan kampanye OTA nyata (bukan sintetis) per hari; periode = jam bulat
// yang mencakup kampanye pertama s.d. satu jam setelah kampanye terakhir.
function sesiOta(kampanye) {
  const per = new Map();
  for (const k of kampanye ?? []) {
    if (k.sintetis) continue;
    const t = new Date(k.dibuat_pada).getTime();
    const hari = new Date(t).toLocaleDateString("id-ID", { day: "numeric", month: "short", year: "numeric" });
    const s = per.get(hari) ?? { hari, awal: t, akhir: t, n: 0 };
    s.awal = Math.min(s.awal, t);
    s.akhir = Math.max(s.akhir, new Date(k.selesai_pada ?? k.dibuat_pada).getTime());
    s.n += 1;
    per.set(hari, s);
  }
  return [...per.values()]
    .map((s) => ({ ...s, awal: lantaiJam(s.awal), akhir: atapJam(s.akhir + 1) + JAM }))
    .sort((a, b) => b.awal - a.awal);
}

export default function LaporanPage() {
  const kampanye = usePoll(api.kampanye, 60000);
  const sesi = useMemo(() => sesiOta(kampanye.data), [kampanye.data]);
  const [sekarang] = useState(() => atapJam(Date.now()));
  const [dari, setDari] = useState(keLokal(sekarang - 24 * JAM));
  const [sampai, setSampai] = useState(keLokal(sekarang));
  const [proses, setProses] = useState(false);
  const [galat, setGalat] = useState(null);
  const [selesai, setSelesai] = useState(null);

  const pilih = (a, b) => {
    setDari(keLokal(a));
    setSampai(keLokal(b));
    setSelesai(null);
    setGalat(null);
  };

  const unduh = async () => {
    setProses(true);
    setGalat(null);
    setSelesai(null);
    try {
      const nama = await api.unduhLaporan(keUtc(dari), keUtc(sampai));
      setSelesai(nama);
    } catch (e) {
      setGalat(e);
    } finally {
      setProses(false);
    }
  };

  const input = "rounded-lg border border-stone-300 px-2 py-1.5 text-sm";
  const pil = "rounded-full border border-stone-300 px-3 py-1 text-xs font-medium text-stone-600 hover:bg-stone-50";
  return (
    <div className="space-y-5">
      <Section
        title="Unduh laporan otomatis (PDF)"
        subtitle="Dibangkitkan langsung dari basis data dengan rantai laporan resmi: kueri → statistik → gnuplot → LaTeX"
      >
        <div className="space-y-4">
          <div className="flex flex-wrap items-end gap-3">
            <label className="text-xs text-stone-500">
              Dari (WIB)
              <input type="datetime-local" className={`${input} mt-1 block`} value={dari} onChange={(e) => setDari(e.target.value)} />
            </label>
            <label className="text-xs text-stone-500">
              Sampai (WIB)
              <input type="datetime-local" className={`${input} mt-1 block`} value={sampai} onChange={(e) => setSampai(e.target.value)} />
            </label>
            <Tombol onClick={unduh} disabled={proses || !dari || !sampai} className="flex items-center gap-2">
              {proses ? <Loader2 size={16} className="animate-spin" /> : <Download size={16} />}
              {proses ? "Membuat laporan…" : "Buat & unduh PDF"}
            </Tombol>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-xs text-stone-400">Cepat:</span>
            <button className={pil} onClick={() => pilih(sekarang - 24 * JAM, sekarang)}>24 jam terakhir</button>
            <button className={pil} onClick={() => pilih(sekarang - 7 * 24 * JAM, sekarang)}>7 hari terakhir</button>
          </div>
          {proses && (
            <p className="text-sm text-stone-500">
              Server sedang menjalankan kueri, statistik, dan LaTeX. Biasanya selesai dalam 10–60 detik; jangan tutup halaman ini.
            </p>
          )}
          {selesai && <p className="text-sm text-emerald-700">Selesai: <span className="font-mono">{selesai}</span> sudah diunduh.</p>}
          <Galat error={galat} />
          <ul className="list-disc space-y-1 pl-5 text-xs text-stone-500">
            <li>Isi laporan: metadata dan hash kueri, kesehatan penerimaan, ketersediaan perangkat, sebaran inferensi, kelatenan ujung ke ujung, kampanye OTA (ringkasan, lama per keadaan, diagram waktu), pembandingan antarperangkat, dan alarm.</li>
            <li>Data sintetis dari perangkat tiruan dikecualikan. Periode maksimum 31 hari; hitungan penerimaan per jam paling tepat bila periode dimulai dan diakhiri pada jam bulat.</li>
            <li>Angka laporan dihitung ulang dari basis data, bukan dari tampilan dasbor ini.</li>
          </ul>
        </div>
      </Section>

      <Section title="Laporan OTA per sesi uji" subtitle="Periode otomatis dari kampanye OTA nyata yang tercatat, dikelompokkan per hari">
        <Galat error={kampanye.error} />
        <Tabel kolom={["Hari", "Kampanye", "Periode laporan", ""]} kosong="Belum ada kampanye OTA.">
          {sesi.map((s) => (
            <tr key={s.hari} className="border-t border-stone-100">
              <Sel>{s.hari}</Sel>
              <Sel>{s.n}</Sel>
              <Sel>{waktu(new Date(s.awal).toISOString())} – {waktu(new Date(s.akhir).toISOString())}</Sel>
              <Sel>
                <Tombol varian="kedua" onClick={() => pilih(s.awal, s.akhir)}>Pakai periode ini</Tombol>
              </Sel>
            </tr>
          ))}
        </Tabel>
      </Section>
    </div>
  );
}
