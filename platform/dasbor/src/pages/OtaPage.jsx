import { useState } from "react";
import { CheckCheck, CloudUpload, RotateCcw, XCircle } from "lucide-react";
import Section from "../components/common/Section";
import { Galat, Kartu, kelasInput as input, Lencana, Progres, Sel, Tabel, Tombol } from "../components/common/Ui";
import { api, usePoll } from "../data/api";
import { durasi, waktu } from "../lib/format";

// D4: kemajuan kampanye OTA per perangkat — keadaan sekarang, potongan
// diterima, lama di keadaan itu, dan penanda MANDEK. Ditambah registri
// firmware (versi, SHA-256, kanal) dan pembuatan kampanye.

const HASIL = { berjalan: "biru", berhasil: "hijau", gagal: "merah", rollback: "kuning" };

function Pesan({ p }) {
  if (!p) return null;
  return <div className={`text-sm ${p.ok ? "text-emerald-700" : "text-red-700"}`}>{p.teks}</div>;
}

function Unggah({ onSelesai }) {
  const [berkas, setBerkas] = useState(null);
  const [versi, setVersi] = useState("");
  const [kanal, setKanal] = useState("rilis");
  const [catatan, setCatatan] = useState("");
  const [pesan, setPesan] = useState(null);
  const kirim = async (e) => {
    e.preventDefault();
    try {
      const r = await api.unggahFirmware(berkas, versi, kanal, catatan);
      setPesan({ ok: true, teks: `${r.fw_version} tersimpan · ${r.ukuran_byte} byte · SHA-256 ${r.sha256.slice(0, 16)}…` });
      onSelesai();
    } catch (err) {
      setPesan({ ok: false, teks: err.message });
    }
  };
  return (
    <form onSubmit={kirim} className="space-y-2">
      <div className="flex flex-wrap gap-2">
        <input className={input} placeholder="versi, mis. 1.2.0" value={versi} onChange={(e) => setVersi(e.target.value)} required />
        <select className={input} value={kanal} onChange={(e) => setKanal(e.target.value)}>
          <option value="rilis">kanal rilis</option>
          <option value="uji">kanal uji (-failtest)</option>
        </select>
        <input className={`${input} min-w-0 flex-1`} placeholder="catatan perubahan" value={catatan} onChange={(e) => setCatatan(e.target.value)} />
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <input type="file" accept=".bin" onChange={(e) => setBerkas(e.target.files?.[0] ?? null)} required className="w-full min-w-0 max-w-xs text-sm file:mr-3 file:rounded-full file:border-0 file:bg-[#EEEBFF] file:px-4 file:py-2 file:text-sm file:font-semibold file:text-[#5141B5]" />
        <Tombol type="submit" disabled={!berkas}>Unggah ke registri</Tombol>
      </div>
      <Pesan p={pesan} />
    </form>
  );
}

function BuatKampanye({ firmware, perangkat, onSelesai }) {
  const [fid, setFid] = useState("");
  const [pilih, setPilih] = useState([]);
  const [opsi, setOpsi] = useState({ allow_downgrade: false, kampanye_uji: false, skenario_uji: "", timeout_unduh_s: "", timeout_self_test_s: "" });
  const [pesan, setPesan] = useState(null);
  const fw = firmware.find((f) => String(f.id) === fid);
  const ubah = (k) => (e) => setOpsi({ ...opsi, [k]: e.target.type === "checkbox" ? e.target.checked : e.target.value });
  const kirim = async (e) => {
    e.preventDefault();
    try {
      const p = { firmware_id: Number(fid), device_ids: pilih, allow_downgrade: opsi.allow_downgrade, kampanye_uji: opsi.kampanye_uji };
      if (opsi.skenario_uji) p.skenario_uji = opsi.skenario_uji;
      if (opsi.timeout_unduh_s) p.timeout_unduh_s = Number(opsi.timeout_unduh_s);
      if (opsi.timeout_self_test_s) p.timeout_self_test_s = Number(opsi.timeout_self_test_s);
      const r = await api.buatKampanye(p);
      setPesan({ ok: true, teks: `Kampanye ${r.campaign_id} dibuat; manifes terbit ke ota/offer.` });
      setPilih([]);
      onSelesai(r.campaign_id);
    } catch (err) {
      setPesan({ ok: false, teks: err.message });
    }
  };
  return (
    <form onSubmit={kirim} className="space-y-3">
      <select className={input} value={fid} onChange={(e) => setFid(e.target.value)} required>
        <option value="">— pilih firmware —</option>
        {firmware.map((f) => <option key={f.id} value={f.id}>{f.fw_version} ({f.kanal})</option>)}
      </select>
      <div className="flex flex-wrap gap-3">
        {perangkat.map((d) => (
          <label key={d.device_id} className="flex items-center gap-1.5 text-sm">
            <input type="checkbox" checked={pilih.includes(d.device_id)}
              onChange={(e) => setPilih(e.target.checked ? [...pilih, d.device_id] : pilih.filter((x) => x !== d.device_id))} />
            <span className="font-mono">{d.device_id}</span>
            <span className="text-xs text-stone-400">{d.fw_version ?? "?"}</span>
          </label>
        ))}
      </div>
      <details className="text-sm">
        <summary className="cursor-pointer text-stone-600">Opsi lanjutan &amp; kampanye uji</summary>
        <div className="mt-2 flex flex-wrap items-center gap-3">
          <label className="flex items-center gap-1.5"><input type="checkbox" checked={opsi.allow_downgrade} onChange={ubah("allow_downgrade")} /> allow_downgrade</label>
          <label className="flex items-center gap-1.5"><input type="checkbox" checked={opsi.kampanye_uji} onChange={ubah("kampanye_uji")} /> kampanye uji</label>
          <select className={input} value={opsi.skenario_uji} onChange={ubah("skenario_uji")} disabled={!opsi.kampanye_uji}>
            <option value="">tanpa skenario uji</option>
            <option value="hash_salah">hash_salah (T-OTA-02)</option>
            <option value="turun_versi">turun_versi (T-OTA-06)</option>
            <option value="potongan_ganda">potongan_ganda (T-OTA-07)</option>
          </select>
          <input className={`${input} w-40`} placeholder="timeout unduh (s)" value={opsi.timeout_unduh_s} onChange={ubah("timeout_unduh_s")} />
          <input className={`${input} w-44`} placeholder="timeout self-test (s)" value={opsi.timeout_self_test_s} onChange={ubah("timeout_self_test_s")} />
        </div>
      </details>
      {fw?.kanal === "uji" && !opsi.kampanye_uji && <div className="text-sm text-amber-800">Firmware kanal uji hanya dapat dipakai bila “kampanye uji” dicentang.</div>}
      <Tombol type="submit" disabled={!fid || pilih.length === 0}>Mulai kampanye</Tombol>
      <Pesan p={pesan} />
    </form>
  );
}

function Rincian({ id, onBatal }) {
  const { data, error } = usePoll(() => api.rinciKampanye(id), 2000, [id]);
  if (error) return <Galat error={error} />;
  if (!data) return null;
  const k = data.kampanye;
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center gap-2 text-sm">
        <span className="font-mono font-semibold">{k.campaign_id}</span>
        <Lencana warna={k.status === "berjalan" ? "biru" : k.status === "selesai" ? "hijau" : "abu"}>{k.status}</Lencana>
        <span>firmware <b className="font-mono">{k.fw_version}</b> · {k.chunk_count} potongan × {k.chunk_size_byte} B</span>
        {k.skenario_uji && <Lencana warna="kuning">uji: {k.skenario_uji}</Lencana>}
        {k.sintetis && <Lencana warna="ungu">sintetis</Lencana>}
        <a className="text-amber-700 underline" href={`/api/ota/kampanye/${k.campaign_id}/log`} target="_blank" rel="noreferrer">log ota/status</a>
        {k.status === "berjalan" && <Tombol varian="bahaya" onClick={() => onBatal(k.campaign_id)}>Batalkan</Tombol>}
      </div>
      <Tabel kolom={["Perangkat", "Keadaan", "Lama di keadaan", "Potongan", "Terkirim / putaran", "Hasil", "Alasan", "Firmware"]}>
        {data.perangkat.map((d) => {
          return (
            <tr key={d.device_id}>
              <Sel mono>{d.device_id}</Sel>
              <Sel><span className="font-mono text-xs">{d.state}</span>{d.mandek && <Lencana warna="merah" title={`sejak ${waktu(d.mandek_sejak)}`}>MANDEK</Lencana>}</Sel>
              <Sel>{durasi(d.detik_di_state)}</Sel>
              <Sel>
                <Progres nilai={d.chunk_diterima} total={d.chunk_total} label={`${d.chunk_diterima}/${d.chunk_total}`} />
              </Sel>
              <Sel>{d.chunk_terkirim} / {d.putaran_kirim}</Sel>
              <Sel><Lencana warna={HASIL[d.hasil]}>{d.hasil}</Lencana></Sel>
              <Sel mono>{d.alasan ?? "—"}</Sel>
              <Sel mono>{d.fw_sebelum ?? "?"} → {d.fw_sesudah ?? "…"}</Sel>
            </tr>
          );
        })}
      </Tabel>
    </div>
  );
}

export default function OtaPage() {
  const fw = usePoll(api.firmware, 15000);
  const kampanye = usePoll(api.kampanye, 3000);
  const perangkat = usePoll(api.perangkat, 15000);
  const [pilih, setPilih] = useState(null);
  const [pesan, setPesan] = useState(null);
  const aktif = pilih ?? kampanye.data?.[0]?.campaign_id;

  const nyata = (kampanye.data ?? []).filter((k) => !k.sintetis);
  const jml = (kunci, hitung) => (hitung ? nyata.length : nyata.reduce((a, k) => a + Number(k[kunci] ?? 0), 0));

  const batal = async (id) => {
    try {
      await api.batalKampanye(id);
      kampanye.muat();
    } catch (e) {
      setPesan({ ok: false, teks: e.message });
    }
  };

  return (
    <div className="space-y-4">
      <Pesan p={pesan} />
      <div className="grid grid-cols-2 gap-4 xl:grid-cols-4">
        <Kartu ikon={CloudUpload} label="Kampanye" nilai={jml("target", true)} sub="100 kampanye terakhir" />
        <Kartu ikon={CheckCheck} label="Berhasil" nilai={jml("berhasil")} sub="perangkat beralih versi" />
        <Kartu ikon={XCircle} label="Gagal" nilai={jml("gagal")} sub="termasuk uji gagal yang disengaja" />
        <Kartu ikon={RotateCcw} label="Rollback" nilai={jml("rollback")} sub="kembali ke versi lama" />
      </div>
      {aktif && (
        <Section title="Kemajuan kampanye (D4)" subtitle="Diperbarui tiap 2 detik dari ota/status dan ota/ack">
          <Rincian id={aktif} onBatal={batal} />
        </Section>
      )}
      <Section title="Riwayat kampanye" subtitle="Termasuk kampanye gagal; ekspor lengkap di registri_firmware.csv"
        actions={<a className="text-sm text-amber-700 underline" href="/api/ota/registri.csv">registri_firmware.csv</a>}>
        <Galat error={kampanye.error} />
        <Tabel kolom={["Kampanye", "Dibuat", "Firmware", "Status", "Target", "Berhasil", "Gagal", "Rollback", "Berjalan", "Mandek"]}>
          {(kampanye.data ?? []).map((k) => (
            <tr key={k.campaign_id} onClick={() => setPilih(k.campaign_id)} className={`cursor-pointer hover:bg-stone-50 ${aktif === k.campaign_id ? "bg-amber-50" : ""}`}>
              <Sel mono>{k.campaign_id}{k.skenario_uji && <Lencana warna="kuning">{k.skenario_uji}</Lencana>}</Sel>
              <Sel>{waktu(k.dibuat_pada)}</Sel>
              <Sel mono>{k.fw_version}</Sel>
              <Sel>{k.status}</Sel>
              <Sel>{k.target}</Sel><Sel>{k.berhasil}</Sel><Sel>{k.gagal}</Sel><Sel>{k.rollback}</Sel><Sel>{k.berjalan}</Sel>
              <Sel>{k.mandek ? <Lencana warna="merah">{k.mandek}</Lencana> : 0}</Sel>
            </tr>
          ))}
        </Tabel>
      </Section>
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <Section title="Buat kampanye" subtitle="Butuh token admin">
          <BuatKampanye firmware={fw.data ?? []} perangkat={perangkat.data ?? []} onSelesai={(id) => { setPilih(id); kampanye.muat(); }} />
        </Section>
        <Section title="Unggah firmware ke registri" subtitle="SHA-256 dihitung server; -failtest wajib kanal uji">
          <Unggah onSelesai={fw.muat} />
        </Section>
      </div>
      <Section title="Registri firmware">
        <Galat error={fw.error} />
        <Tabel kolom={["Versi", "Kode", "Kanal", "Ukuran", "SHA-256", "Diunggah", "Kampanye", "Catatan"]}>
          {(fw.data ?? []).map((f) => (
            <tr key={f.id}>
              <Sel mono>{f.fw_version}</Sel><Sel>{f.fw_version_code}</Sel>
              <Sel>{f.kanal === "uji" ? <Lencana warna="kuning">uji</Lencana> : "rilis"}</Sel>
              <Sel>{Math.round(f.ukuran_byte / 1024)} KiB</Sel>
              <Sel mono><span title={f.sha256}>{f.sha256.slice(0, 16)}…</span></Sel>
              <Sel>{waktu(f.diunggah_pada)}</Sel><Sel>{f.jumlah_kampanye}</Sel>
              <td className="px-3 py-2 text-xs text-stone-600">{f.catatan_perubahan}</td>
            </tr>
          ))}
        </Tabel>
      </Section>
    </div>
  );
}
