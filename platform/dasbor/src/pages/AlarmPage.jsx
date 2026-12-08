import { useState } from "react";
import Section from "../components/common/Section";
import { Galat, Lencana, Sel, Tabel, Tombol } from "../components/common/Ui";
import { api, usePoll } from "../data/api";
import { waktu } from "../lib/format";

// D6: daftar alarm aktif dan riwayatnya. Teks pesan yang tampil adalah hasil
// pembersih daftar-karakter-diizinkan platform (pesan_bersih); React juga
// menyandikan teks sebagai teks biasa, bukan HTML.

const TINGKAT = { info: "biru", peringatan: "kuning", kritis: "merah" };

function Baris({ a, onAkui }) {
  return (
    <tr className="align-top">
      <Sel>{waktu(a.ts_efektif)}</Sel>
      <Sel mono>{a.device_id}</Sel>
      <Sel><Lencana warna={TINGKAT[a.tingkat]}>{a.tingkat}</Lencana></Sel>
      <Sel mono>{a.jenis}</Sel>
      <Sel>{a.nilai_pemicu ?? "—"} / {a.ambang ?? "—"}</Sel>
      <td className="max-w-md px-3 py-2 text-sm">{a.pesan}</td>
      <Sel>
        {a.synthetic && <Lencana warna="ungu">sintetis</Lencana>}
        {a.diakui_pada ? <span className="text-xs text-stone-400">diakui {waktu(a.diakui_pada)}</span>
          : onAkui && <Tombol varian="kedua" onClick={() => onAkui(a.id)}>Akui</Tombol>}
      </Sel>
    </tr>
  );
}

export default function AlarmPage() {
  const aktif = usePoll(() => api.alarm("aktif"), 5000);
  const semua = usePoll(() => api.alarm(), 10000);
  const [galat, setGalat] = useState(null);
  const akui = async (id) => {
    try {
      await api.akuiAlarm(id);
      setGalat(null);
      aktif.muat();
      semua.muat();
    } catch (e) {
      setGalat(e);
    }
  };
  const kolom = ["Waktu", "Perangkat", "Tingkat", "Jenis", "Pemicu / ambang", "Pesan (dibersihkan)", ""];
  return (
    <div className="space-y-5">
      <Galat error={aktif.error ?? galat} />
      <Section title={`Alarm aktif (D6) — ${aktif.data?.baris?.length ?? 0}`}
        subtitle={`Aktif = belum diakui dan terjadi dalam ${aktif.data?.jendela_aktif_menit ?? "?"} menit terakhir`}>
        <Tabel kolom={kolom} kosong="Tidak ada alarm aktif.">
          {(aktif.data?.baris ?? []).map((a) => <Baris key={a.id} a={a} onAkui={akui} />)}
        </Tabel>
      </Section>
      <Section title="Riwayat alarm" subtitle="200 alarm terakhir; alarm ganda QoS 1 sudah dibuang oleh deduplikasi">
        <Tabel kolom={kolom}>
          {(semua.data?.baris ?? []).map((a) => <Baris key={a.id} a={a} />)}
        </Tabel>
      </Section>
    </div>
  );
}
