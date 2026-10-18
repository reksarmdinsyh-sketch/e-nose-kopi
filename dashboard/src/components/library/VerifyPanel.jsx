import { useEffect, useState } from "react";
import { CheckCircle2, TriangleAlert, StickerIcon } from "lucide-react";
import { api } from "../../data/api";

// VerifyPanel (B9) — petak stempel "Verified per sesi" untuk ADMIN.
// Mengikuti desain yang diputuskan bersama mentor:
//   * satu stempel satu sesi (bukan per-baris 300 detik) — verifikasi ulang =
//     MENIMPA stempel lama, bukan menumpuk;
//   * koreksi label selalu dari katalog 18 kopi resmi (C01..C18) — teks bebas
//     tidak pernah masuk tabel;
//   * verdict (match/mismatch) DIHITUNG BACKEND — UI tak pernah menghitung
//     skor sendiri, supaya tidak ada "goreng angka" di jempol.
//
// Props:
//   m          — baris rekaman (butuh m.name dan m.coffee_id untuk default)
//   onChanged  — dipanggil sesudah stempel dipasang (halaman menyegarkan
//                chip akurasi global).

const VERDICT_BADGE = {
  match: "bg-emerald-100 text-emerald-800",
  mismatch: "bg-rose-100 text-rose-800",
};

export default function VerifyPanel({ m, onChanged }) {
  const [stat, setStat] = useState(null); // {verification, dominant} dari backend
  const [coffees, setCoffees] = useState([]);
  const [coffeeId, setCoffeeId] = useState(m.coffee_id ?? "C01");
  const [notes, setNotes] = useState("");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState(null);

  // Katalog 18 kopi: diambil SEKALI saat panel tampil.
  useEffect(() => {
    api.coffees().then(setCoffees).catch(() => setCoffees([]));
  }, []);

  // Stempel saat ini + usulan tebakan dominan — dipolkan sekali per modal.
  useEffect(() => {
    setErr(null);
    api.verifyGet(m.name).then(setStat).catch((e) => setErr(e.message));
  }, [m.name]);

  const ver = stat?.verification ?? null;
  const dom = stat?.dominant ?? null;

  const pasang = async () => {
    setBusy(true);
    setErr(null);
    try {
      // POST → balikan = stempel final (sudah berisikan verdict dari backend)
      const fresh = await api.verifyPost(m.name, coffeeId, notes);
      setStat((s) => ({ ...(s ?? {}), verification: fresh }));
      onChanged?.();
    } catch (e) {
      setErr(e.message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="rounded-lg border border-amber-200 bg-amber-50/50 p-4">
      <div className="mb-2 flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-amber-700">
        <StickerIcon size={14} /> Verifikasi sesi (admin)
      </div>

      {/* stempel yang sudah ada (kalau sudah pernah diverifikasi) */}
      {ver && (
        <div className="mb-3 flex flex-wrap items-center gap-2 rounded-lg border border-stone-200 bg-white p-2 text-xs">
          <span className="font-mono font-semibold text-stone-700">
            {ver.true_coffee_id} · {ver.true_species}
          </span>
          <span
            className={`rounded-full px-2 py-0.5 text-[10px] font-bold uppercase ${
              VERDICT_BADGE[ver.verdict] ?? "bg-stone-100 text-stone-600"
            }`}
          >
            {ver.verdict === "match" ? "✔ cocok" : "✘ meleset"}
          </span>
          <span className="text-stone-400">
            distempel {ver.verified_by} · {String(ver.verified_at).slice(0, 16)}
          </span>
          {ver.notes && <span className="italic text-stone-500">“{ver.notes}”</span>}
        </div>
      )}

      {/* foto tebakan dominan model (snapshot saat diverifikasi) */}
      {dom ? (
        <p className="mb-2 text-xs text-stone-600">
          Tebakan dominan model:{" "}
          <b className="font-mono">{dom.label}</b> ({(dom.avg_conf * 100).toFixed(0)}% ·{" "}
          {dom.n} suara)
        </p>
      ) : (
        <p className="mb-2 text-xs italic text-stone-400">
          Alat belum menjawab apa-apa untuk sesi ini — stempel tetap bisa dipasang
          (otomatis tercatat meleset).
        </p>
      )}

      {/* formulir admin: koreksi kopi + catatan + tombol stempel */}
      <div className="flex flex-wrap items-center gap-2">
        <select
          value={coffeeId}
          onChange={(e) => setCoffeeId(e.target.value)}
          className="rounded-lg border border-stone-200 bg-white px-2 py-1.5 font-mono text-xs text-stone-700"
        >
          {coffees.map((c) => (
            <option key={c.id} value={c.id}>
              {c.id} — {c.name ?? "(nama belum diisi)"} · {c.species}
            </option>
          ))}
        </select>
        <input
          value={notes}
          onChange={(e) => setNotes(e.target.value)}
          placeholder="catatan (opsional)"
          className="min-w-40 flex-1 rounded-lg border border-stone-200 bg-white px-2 py-1.5 text-xs text-stone-700"
        />
        <button
          onClick={pasang}
          disabled={busy}
          className="inline-flex items-center gap-1.5 rounded-lg bg-amber-600 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-amber-700 disabled:opacity-50"
        >
          ✔ Pasang Stempel{ver ? " (timpa)" : ""}
        </button>
      </div>
      {err && (
        <p className="mt-2 flex items-center gap-1 text-xs text-rose-600">
          <TriangleAlert size={12} /> {err}
        </p>
      )}
      {ver && !err && ver.verdict === "match" && (
        <p className="mt-2 flex items-center gap-1 text-xs text-emerald-600">
          <CheckCircle2 size={12} /> Sesi ini sudah dihitung mendukung skor akurasi.
        </p>
      )}
    </div>
  );
}
