import { useState } from "react";
import { Ban, CheckCheck, Copy, Inbox } from "lucide-react";
import Section from "../components/common/Section";
import { Batang, Donat, Legenda } from "../components/common/Grafik";
import { Galat, Kartu, Lencana, Pil, Sel, Tabel } from "../components/common/Ui";
import { api, usePoll } from "../data/api";
import { angka, perHari, persen, waktu } from "../lib/format";

// D5: penghitung kesehatan penerimaan — masuk, diterima, ditolak, duplikat
// beserta lajunya — dan isi tabel surat mati (muatan ditolak + alasan).

const SERI = [
  { kunci: "diterima", nama: "Diterima", warna: "#7C6CF0" },
  { kunci: "duplikat", nama: "Duplikat", warna: "#C3B9FB" },
  { kunci: "ditolak", nama: "Ditolak", warna: "#2B2840" },
];

export default function PenerimaanPage() {
  const [jam, setJam] = useState(720);
  const p = usePoll(() => api.penerimaan(jam), 5000, [jam]);
  const sm = usePoll(() => api.suratMati(50), 5000);
  const t = p.data?.total ?? {};
  const perJam = (p.data?.per_jam ?? []).map((r) => ({ ...r, jamTeks: new Date(r.jam).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" }) }));
  const harian = jam > 24;
  const laju = (k) => (jam ? `${angka(Math.round((t[k] ?? 0) / jam))} / jam` : "");

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2 text-sm">
        Jendela:
        {[1, 6, 24, 168, 720].map((j) => (
          <Pil key={j} aktif={jam === j} onClick={() => setJam(j)}>{j < 24 ? `${j} jam` : `${j / 24} hari`}</Pil>
        ))}
      </div>
      <Galat error={p.error} />
      <div className="grid grid-cols-2 gap-4 xl:grid-cols-4">
        <Kartu ikon={Inbox} label="Masuk" nilai={angka(t.masuk ?? 0)} lencana={laju("masuk")} sub="rata-rata" />
        <Kartu ikon={CheckCheck} label="Diterima" nilai={angka(t.diterima ?? 0)} lencana={persen(t.diterima ?? 0, t.masuk)} nada="hijau" sub="dari pesan masuk" />
        <Kartu ikon={Ban} label="Ditolak" nilai={angka(t.ditolak ?? 0)} lencana={persen(t.ditolak ?? 0, t.masuk)} nada="merah" sub="laju penolakan" />
        <Kartu ikon={Copy} label="Duplikat dibuang" nilai={angka(t.duplikat ?? 0)} lencana={persen(t.duplikat ?? 0, t.masuk)} sub="laju duplikat" />
      </div>

      <div className="grid gap-4 xl:grid-cols-3">
        <Section className="xl:col-span-2" title={`Pesan per ${harian ? "hari" : "jam"} (D5)`} subtitle="Penghitung penerimaan per jam UTC, ditampilkan dalam waktu lokal"
          actions={<Legenda isi={SERI} />}>
          <Batang data={harian ? perHari(p.data?.per_jam) : perJam} x={harian ? "hari" : "jamTeks"} seri={SERI} />
        </Section>
        <Section title="Hasil penerimaan" subtitle="Komposisi pada jendela terpilih">
          <Donat judul="Pesan masuk" isi={SERI.map((s) => ({ nama: s.nama, warna: s.warna, nilai: t[s.kunci] ?? 0 }))} />
        </Section>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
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
