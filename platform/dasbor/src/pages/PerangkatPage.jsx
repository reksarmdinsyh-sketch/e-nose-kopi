import { useState } from "react";
import { BellRing, CheckCheck, CloudUpload, Cpu } from "lucide-react";
import Section from "../components/common/Section";
import { Batang, Donat, Legenda } from "../components/common/Grafik";
import { Galat, Kartu, kelasInput as input, Lencana, Sel, Tabel, Tombol } from "../components/common/Ui";
import { api, usePoll } from "../data/api";
import { angka, durasi, perHari, persen, sejak, waktu } from "../lib/format";

// D1: daftar perangkat terdaftar dengan TIGA keadaan (daring / luring
//     terberitahu / hilang kontak), dari state/online + pesan wasiat.
// D2: versi firmware dari TELEMETRI (bukan catatan unggahan registri).

const KEADAAN = {
  online: { teks: "Daring", warna: "hijau" },
  offline_terkendali: { teks: "Luring terberitahu", warna: "abu" },
  hilang_kontak: { teks: "Hilang kontak", warna: "merah" },
  belum_diketahui: { teks: "Belum diketahui", warna: "kuning" },
};

const SERI = [
  { kunci: "diterima", nama: "Diterima", warna: "#7C6CF0" },
  { kunci: "duplikat", nama: "Duplikat", warna: "#C3B9FB" },
];

function FormDaftar({ onSelesai }) {
  const [f, setF] = useState({ device_id: "", tenant: "", jenis: "fisik", keterangan: "" });
  const [pesan, setPesan] = useState(null);
  const ubah = (k) => (e) => setF({ ...f, [k]: e.target.value });
  const kirim = async (e) => {
    e.preventDefault();
    try {
      await api.daftarPerangkat(f);
      setPesan({ ok: true, teks: `${f.device_id} terdaftar` });
      onSelesai();
    } catch (err) {
      setPesan({ ok: false, teks: err.message });
    }
  };
  return (
    <form onSubmit={kirim} className="flex flex-wrap items-end gap-2">
      <input className={input} placeholder="device_id (mis. g01-b01)" value={f.device_id} onChange={ubah("device_id")} pattern="[a-z0-9-]{3,32}" required />
      <input className={input} placeholder="tenant (mis. kel-01)" value={f.tenant} onChange={ubah("tenant")} pattern="[a-z0-9-]{1,32}" required />
      <select className={input} value={f.jenis} onChange={ubah("jenis")}>
        <option value="fisik">fisik</option>
        <option value="tiruan">tiruan (synthetic)</option>
      </select>
      <input className={`${input} min-w-48 flex-1`} placeholder="keterangan" value={f.keterangan} onChange={ubah("keterangan")} />
      <Tombol type="submit">Daftarkan</Tombol>
      {pesan && <span className={`text-sm ${pesan.ok ? "text-emerald-700" : "text-red-700"}`}>{pesan.teks}</span>}
    </form>
  );
}

export default function PerangkatPage({ onNavigate }) {
  const { data, error, muat } = usePoll(api.perangkat, 5000);
  const daftar = data ?? [];
  const terima = usePoll(() => api.penerimaan(720), 15000);
  const kampanye = usePoll(api.kampanye, 15000);
  const alarm = usePoll(() => api.alarm(), 15000);
  const t = terima.data?.total ?? {};
  const nyata = (kampanye.data ?? []).filter((k) => !k.sintetis);
  const jml = (k) => nyata.reduce((a, x) => a + Number(x[k] ?? 0), 0);
  const fisik = daftar.filter((d) => d.jenis !== "tiruan");
  const daring = fisik.filter((d) => d.status_online === "online").length;
  const hitung = (k) => daftar.filter((d) => d.status_online === k).length;

  return (
    <div className="space-y-4">
      <div className="grid grid-cols-2 gap-4 xl:grid-cols-4">
        <Kartu ikon={Cpu} label="Papan daring" nilai={data ? daring : "—"} satuan={data ? `/ ${fisik.length}` : ""}
          lencana={data ? (daring ? "Daring" : "Luring") : undefined} nada={daring ? "hijau" : "merah"} sub="papan fisik" />
        <Kartu ikon={CheckCheck} label="Pesan diterima" nilai={terima.data ? angka(t.diterima ?? 0) : "—"} lencana={persen(t.diterima ?? 0, t.masuk)} nada="hijau"
          sub="30 hari terakhir" onClick={() => onNavigate("penerimaan")} />
        <Kartu ikon={CloudUpload} label="Kampanye OTA" nilai={kampanye.data ? nyata.length : "—"} lencana={`${jml("berhasil")} berhasil`}
          sub="termasuk uji" onClick={() => onNavigate("ota")} />
        <Kartu ikon={BellRing} label="Riwayat alarm" nilai={alarm.data ? angka(alarm.data.baris?.length ?? 0) : "—"}
          sub="maks. 200 terakhir" onClick={() => onNavigate("alarm")} />
      </div>
      <div className="grid gap-4 xl:grid-cols-3">
        <Section className="xl:col-span-2" title="Arus pesan" subtitle="Pesan per hari, 30 hari terakhir" actions={<Legenda isi={SERI} />}>
          <Galat error={terima.error} />
          <Batang data={perHari(terima.data?.per_jam)} x="hari" seri={SERI} tinggi={220} />
        </Section>
        <Section title="Hasil OTA" subtitle="Per pasangan kampanye dan perangkat">
          <Donat judul="Total" isi={[
            { nama: "Berhasil", nilai: jml("berhasil"), warna: "#7C6CF0" },
            { nama: "Gagal", nilai: jml("gagal"), warna: "#C3B9FB" },
            { nama: "Rollback", nilai: jml("rollback"), warna: "#2B2840" },
            { nama: "Berjalan", nilai: jml("berjalan"), warna: "#E08BC4" },
          ]} />
        </Section>
      </div>
      <div className="flex flex-wrap gap-2 text-sm">
        {Object.entries(KEADAAN).map(([k, v]) => (
          <Lencana key={k} warna={v.warna}>{v.teks}: {hitung(k)}</Lencana>
        ))}
      </div>
      <Galat error={error} />
      <Section title="Perangkat terdaftar (D1, D2)" subtitle="Keadaan dari state/online + pesan wasiat; versi firmware dari telemetri">
        <Tabel kolom={["Perangkat", "Tenant", "Jenis", "Keadaan", "Sejak", "Firmware (telemetri)", "Slot", "Mode", "RSSI", "Heap bebas", "Terakhir terlihat", "Kampanye OTA"]}>
          {daftar.map((d) => {
            const k = KEADAAN[d.status_online] ?? KEADAAN.belum_diketahui;
            return (
              <tr key={d.device_id} className="hover:bg-stone-50">
                <Sel mono>{d.device_id}</Sel>
                <Sel>{d.tenant}</Sel>
                <Sel>{d.jenis === "tiruan" ? <Lencana warna="ungu">tiruan</Lencana> : "fisik"}</Sel>
                <Sel><Lencana warna={k.warna} title={d.status_alasan ? `alasan: ${d.status_alasan}` : undefined}>{k.teks}</Lencana></Sel>
                <Sel>{d.status_sejak ? durasi(sejak(d.status_sejak)) : "—"}</Sel>
                <Sel mono>{d.fw_version ?? "—"}<span className="ml-1 text-stone-400" title="waktu laporan versi">{d.fw_dilaporkan_pada ? `(${waktu(d.fw_dilaporkan_pada)})` : ""}</span></Sel>
                <Sel>{d.slot_aktif ?? "—"}</Sel>
                <Sel>{d.mode_terakhir ?? "—"}</Sel>
                <Sel>{d.rssi_dbm != null ? `${d.rssi_dbm} dBm` : "—"}</Sel>
                <Sel>{d.heap_bebas_byte != null ? `${Math.round(d.heap_bebas_byte / 1024)} KiB` : "—"}</Sel>
                <Sel>{waktu(d.terakhir_terlihat)}</Sel>
                <Sel mono>{d.kampanye_aktif ?? "—"}</Sel>
              </tr>
            );
          })}
        </Tabel>
      </Section>
      <Section title="Daftarkan perangkat" subtitle="Butuh token admin. Pesan dari device_id yang tidak terdaftar ditolak ke surat mati.">
        <FormDaftar onSelesai={muat} />
      </Section>
    </div>
  );
}
