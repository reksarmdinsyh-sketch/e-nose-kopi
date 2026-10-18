import { useState } from "react";
import { Package, UploadCloud, Rocket, RefreshCw, Cpu } from "lucide-react";
import { api, usePoll } from "../data/api";

// ============================================================
// OtaPage — halaman administrasi OTA (B8, docs/13).
// Dua petak besar:
//   1) TOKO: daftar paket firmware (.bin) + formulir unggah paket baru.
//   2) LAPANGAN: status tiap alat — versi berjalan vs target, progres
//      unduhan %, dan lencana state (pending→downloading→…→success).
// Polanya meniru halaman lain: REST via api.js + usePoll auto-refresh.
// ============================================================

const STATE_BADGE = {
  pending: "bg-stone-200 text-stone-600",
  checking: "bg-stone-200 text-stone-600",
  downloading: "bg-amber-200 text-amber-800 animate-pulse",
  verifying: "bg-indigo-200 text-indigo-800 animate-pulse",
  rebooting: "bg-indigo-200 text-indigo-800 animate-pulse",
  success: "bg-emerald-200 text-emerald-800",
  skipped: "bg-stone-200 text-stone-600",
  failed: "bg-red-200 text-red-700",
};

const fmtKb = (b) => (b >= 1024 * 1024 ? `${(b / 1048576).toFixed(2)} MB` : `${(b / 1024).toFixed(1)} KB`);

export default function OtaPage() {
  const pkgs = usePoll(() => api.otaPackages(), 10000);
  const status = usePoll(() => api.otaStatus(), 5000);
  const devices = usePoll(() => api.devices(), 15000);

  // --- formulir unggah ---
  const [file, setFile] = useState(null);
  const [title, setTitle] = useState("coffee-enose");
  const [version, setVersion] = useState("");
  const [notes, setNotes] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState(null); // {ok, text}

  const doUpload = async (e) => {
    e.preventDefault();
    if (!file || !title || !version) return;
    setBusy(true);
    setMsg(null);
    try {
      const p = await api.otaUpload(file, title, version, notes);
      setMsg({ ok: true, text: `Paket ${p.fw_title} v${p.fw_version} tersimpan (crc ${p.crc32}).` });
      setVersion("");
      setFile(null);
      e.target.reset();
      pkgs.refresh();
    } catch (err) {
      setMsg({ ok: false, text: String(err.message) });
    } finally {
      setBusy(false);
    }
  };

  // --- assign inline per paket ---
  const [assign, setAssign] = useState({}); // pkgId → deviceId
  const [assignMsg, setAssignMsg] = useState(null);

  const doAssign = async (pkg) => {
    const devId = assign[pkg.id];
    if (!devId) return;
    setAssignMsg(null);
    try {
      const r = await api.otaAssign(devId, pkg.id);
      setAssignMsg({
        ok: true,
        text: `${pkg.fw_title} v${pkg.fw_version} ditugaskan ke ${devId}. Alat akan menemukan tugasnya dari topik retained.`,
      });
      status.refresh();
    } catch (err) {
      setAssignMsg({ ok: false, text: String(err.message) });
    }
  };

  const pkgList = pkgs.data ?? [];
  const devList = devices.data ?? [];
  const statList = status.data ?? [];

  return (
    <div className="space-y-6">
      {/* ================= TOKO: unggah + daftar paket ================= */}
      <section className="rounded-xl border border-stone-200 bg-white p-4 shadow-sm">
        <div className="mb-3 flex items-center gap-2">
          <Package className="text-amber-700" size={18} />
          <h2 className="font-semibold text-stone-800">Toko Firmware</h2>
          <span className="text-xs text-stone-400">(.bin disimpan di cloud; alat mengunduh lewat HTTP)</span>
        </div>

        <form onSubmit={doUpload} className="mb-4 grid gap-2 rounded-lg bg-stone-50 p-3 md:grid-cols-6">
          <input
            type="file"
            accept=".bin"
            onChange={(e) => setFile(e.target.files?.[0] ?? null)}
            className="text-sm md:col-span-2"
            required
          />
          <input
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="fw_title"
            className="rounded border border-stone-300 px-2 py-1.5 text-sm"
            required
          />
          <input
            value={version}
            onChange={(e) => setVersion(e.target.value)}
            placeholder="versi, mis. 2.2.0"
            className="rounded border border-stone-300 px-2 py-1.5 text-sm"
            required
          />
          <input
            value={notes}
            onChange={(e) => setNotes(e.target.value)}
            placeholder="catatan (opsional)"
            className="rounded border border-stone-300 px-2 py-1.5 text-sm"
          />
          <button
            disabled={busy}
            className="flex items-center justify-center gap-1.5 rounded bg-amber-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-amber-700 disabled:opacity-50"
          >
            <UploadCloud size={15} /> {busy ? "Mengunggah…" : "Unggah"}
          </button>
        </form>
        {msg && (
          <p className={`mb-3 rounded px-3 py-2 text-xs ${msg.ok ? "bg-emerald-50 text-emerald-700" : "bg-red-50 text-red-600"}`}>
            {msg.text}
          </p>
        )}

        {pkgs.loading && <p className="text-sm text-stone-400">memuat paket…</p>}
        {!pkgs.loading && pkgList.length === 0 && (
          <p className="rounded bg-stone-50 px-3 py-4 text-center text-sm text-stone-400">
            Belum ada paket — unggah .bin pertama dari formulir di atas.
          </p>
        )}
        {pkgList.length > 0 && (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-sm">
              <thead>
                <tr className="border-b text-xs uppercase text-stone-400">
                  <th className="py-2 pr-3">Paket</th>
                  <th className="py-2 pr-3">Ukuran</th>
                  <th className="py-2 pr-3">CRC32</th>
                  <th className="py-2 pr-3">Diunggah</th>
                  <th className="py-2 pr-3">Terapkan ke</th>
                </tr>
              </thead>
              <tbody>
                {pkgList.map((p) => (
                  <tr key={p.id} className="border-b last:border-0">
                    <td className="py-2.5 pr-3">
                      <div className="font-semibold text-stone-800">
                        {p.fw_title} <span className="text-amber-700">v{p.fw_version}</span>
                      </div>
                      {p.notes && <div className="text-xs text-stone-400">{p.notes}</div>}
                    </td>
                    <td className="py-2.5 pr-3">{fmtKb(p.size_bytes)}</td>
                    <td className="py-2.5 pr-3 font-mono text-xs text-stone-500">{p.crc32}</td>
                    <td className="py-2.5 pr-3 text-xs text-stone-500">{p.uploaded_at?.replace("T", " ")}</td>
                    <td className="py-2.5 pr-3">
                      <div className="flex items-center gap-1.5">
                        <select
                          value={assign[p.id] ?? ""}
                          onChange={(e) => setAssign((a) => ({ ...a, [p.id]: e.target.value }))}
                          className="rounded border border-stone-300 px-2 py-1 text-xs"
                        >
                          <option value="">— pilih alat —</option>
                          {devList.map((d) => (
                            <option key={d.id} value={d.id}>
                              {d.id} (fw {d.fw_version ?? "?"})
                            </option>
                          ))}
                        </select>
                        <button
                          onClick={() => doAssign(p)}
                          disabled={!assign[p.id]}
                          className="flex items-center gap-1 rounded bg-stone-800 px-2 py-1 text-xs font-medium text-white hover:bg-stone-900 disabled:opacity-40"
                        >
                          <Rocket size={12} /> Assign
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        {assignMsg && (
          <p className={`mt-3 rounded px-3 py-2 text-xs ${assignMsg.ok ? "bg-emerald-50 text-emerald-700" : "bg-red-50 text-red-600"}`}>
            {assignMsg.text}
          </p>
        )}
      </section>

      {/* =============== LAPANGAN: status alat & penugasan =============== */}
      <section className="rounded-xl border border-stone-200 bg-white p-4 shadow-sm">
        <div className="mb-3 flex items-center gap-2">
          <Cpu className="text-amber-700" size={18} />
          <h2 className="font-semibold text-stone-800">Alat di Lapangan</h2>
          <button
            onClick={status.refresh}
            className="ml-auto flex items-center gap-1 rounded border border-stone-300 px-2 py-1 text-xs text-stone-500 hover:bg-stone-50"
          >
            <RefreshCw size={12} /> segarkan
          </button>
        </div>

        {statList.length === 0 ? (
          <p className="rounded bg-stone-50 px-3 py-4 text-center text-sm text-stone-400">
            Belum ada penugasan — Assign paket di atas, lalu alat akan melapor ke sini
            (pending → downloading → success).
          </p>
        ) : (
          <div className="space-y-3">
            {statList.map((s) => (
              <div key={s.device_id} className="rounded-lg border border-stone-200 p-3">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-mono font-semibold text-stone-800">{s.device_id}</span>
                  <span className="text-xs text-stone-400">
                    berjalan: <b>{s.current_fw ?? "?"}</b> → target: <b className="text-amber-700">v{s.fw_version}</b>
                  </span>
                  <span className={`ml-auto rounded-full px-2.5 py-0.5 text-xs font-semibold ${STATE_BADGE[s.state] ?? STATE_BADGE.pending}`}>
                    {s.state}
                    {s.state === "downloading" && s.progress_pct > 0 ? ` ${s.progress_pct}%` : ""}
                  </span>
                </div>
                {(s.state === "downloading" || s.progress_pct > 0) && (
                  <div className="mt-2 h-1.5 w-full overflow-hidden rounded bg-stone-100">
                    <div className="h-full rounded bg-amber-500 transition-all" style={{ width: `${s.progress_pct}%` }} />
                  </div>
                )}
                {s.state_detail && <p className="mt-1 text-xs text-red-500">{s.state_detail}</p>}
                <p className="mt-1 text-[11px] text-stone-400">diperbarui {s.updated_at?.replace("T", " ")}</p>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
