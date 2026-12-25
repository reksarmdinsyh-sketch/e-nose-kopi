import { useMemo, useState } from "react";
import { Download, Loader2 } from "lucide-react";
import Section from "../components/common/Section";
import { Galat, kelasInput as input, Pil, Sel, Tabel, Tombol } from "../components/common/Ui";
import { api, usePoll } from "../data/api";

// Unduh laporan otomatis (PDF) untuk periode pilihan. PDF dibangkitkan server
// dengan rantai laporan_otomatis/ yang sama dengan laporan resmi (Bagian 12):
// kueri basis data → statistik → gnuplot → LaTeX. Isinya mencakup kesehatan
// penerimaan, ketersediaan perangkat, sebaran inferensi, kelatenan, dan
// kampanye OTA (ringkasan, lama per keadaan, diagram waktu).

// Periode dipilih per hari kalender WIB: 00.00 WIB hari pertama s.d. 00.00 WIB
// setelah hari terakhir (jam bulat, sesuai resolusi penghitung penerimaan).
const HARI = 86400000;
const tglWib = (t) => new Date(t).toLocaleDateString("en-CA", { timeZone: "Asia/Jakarta" });
const awalHari = (tgl) => new Date(`${tgl}T00:00:00+07:00`).getTime();
const keUtc = (t) => new Date(t).toISOString().replace(/\.\d+Z$/, "Z");
const tampil = (tgl) =>
  new Date(awalHari(tgl)).toLocaleDateString("id-ID", { timeZone: "Asia/Jakarta", weekday: "long", day: "numeric", month: "long", year: "numeric" });

// Kelompokkan kampanye OTA nyata (bukan sintetis) per hari WIB.
function hariOta(kampanye) {
  const per = new Map();
  for (const k of kampanye ?? []) {
    if (k.sintetis) continue;
    const tgl = tglWib(k.dibuat_pada);
    const s = per.get(tgl) ?? { tgl, n: 0, berhasil: 0, gagal: 0, rollback: 0 };
    s.n += 1;
    for (const h of ["berhasil", "gagal", "rollback"]) s[h] += Number(k[h] ?? 0);
    per.set(tgl, s);
  }
  return [...per.values()].sort((a, b) => b.tgl.localeCompare(a.tgl));
}

export default function LaporanPage() {
  const kampanye = usePoll(api.kampanye, 60000);
  const sesi = useMemo(() => hariOta(kampanye.data), [kampanye.data]);
  const [hariIni] = useState(() => tglWib(Date.now()));
  const [dari, setDari] = useState(hariIni);
  const [sampai, setSampai] = useState(hariIni);
  const [proses, setProses] = useState(false);
  const [galat, setGalat] = useState(null);
  const [selesai, setSelesai] = useState(null);

  const unduh = async (a, b) => {
    setDari(a);
    setSampai(b);
    setProses(true);
    setGalat(null);
    setSelesai(null);
    try {
      const nama = await api.unduhLaporan(keUtc(awalHari(a)), keUtc(awalHari(b) + HARI),
        `laporan_otomatis_${a === b ? a : `${a}_sd_${b}`}.pdf`);
      setSelesai(nama);
    } catch (e) {
      setGalat(e);
    } finally {
      setProses(false);
    }
  };

  return (
    <div className="space-y-4">
      <Section
        title="Unduh laporan otomatis (PDF)"
        subtitle="Dibangkitkan langsung dari basis data dengan rantai laporan resmi: kueri → statistik → gnuplot → LaTeX"
      >
        <div className="space-y-4">
          <div className="flex flex-wrap items-end gap-3">
            <label className="text-xs text-stone-500">
              Dari tanggal
              <input type="date" max={hariIni} className={`${input} mt-1 block`} value={dari} onChange={(e) => setDari(e.target.value)} />
            </label>
            <label className="text-xs text-stone-500">
              Sampai tanggal
              <input type="date" max={hariIni} className={`${input} mt-1 block`} value={sampai} onChange={(e) => setSampai(e.target.value)} />
            </label>
            <Tombol onClick={() => unduh(dari, sampai)} disabled={proses || !dari || !sampai || sampai < dari} className="flex items-center gap-2">
              {proses ? <Loader2 size={16} className="animate-spin" /> : <Download size={16} />}
              {proses ? "Membuat laporan…" : "Buat & unduh PDF"}
            </Tombol>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-xs text-stone-400">Cepat:</span>
            <Pil onClick={() => { setDari(hariIni); setSampai(hariIni); }}>Hari ini</Pil>
            <Pil onClick={() => { setDari(tglWib(awalHari(hariIni) - 6 * HARI)); setSampai(hariIni); }}>7 hari terakhir</Pil>
          </div>
          {proses && (
            <p className="text-sm text-stone-500">
              Server sedang menjalankan kueri, statistik, dan LaTeX. Biasanya selesai dalam 10–60 detik; jangan tutup halaman ini.
            </p>
          )}
          {selesai && <p className="text-sm text-emerald-700">Selesai: <span className="font-mono">{selesai}</span> sudah diunduh.</p>}
          <Galat error={galat} />
        </div>
      </Section>

      <Section title="Laporan OTA per hari" subtitle="Hari yang memiliki kampanye OTA nyata; satu PDF mencakup satu hari penuh (WIB)">
        <Galat error={kampanye.error} />
        <Tabel kolom={["Hari", "Kampanye", "Berhasil", "Gagal", "Rollback", ""]} kosong="Belum ada kampanye OTA.">
          {sesi.map((s) => (
            <tr key={s.tgl}>
              <Sel>{tampil(s.tgl)}</Sel>
              <Sel>{s.n}</Sel><Sel>{s.berhasil}</Sel><Sel>{s.gagal}</Sel><Sel>{s.rollback}</Sel>
              <Sel className="text-right">
                <Tombol varian="kedua" disabled={proses} onClick={() => unduh(s.tgl, s.tgl)}>Unduh PDF</Tombol>
              </Sel>
            </tr>
          ))}
        </Tabel>
      </Section>
    </div>
  );
}
