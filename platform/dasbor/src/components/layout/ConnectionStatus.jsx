// ConnectionStatus — pil status layanan dari /api/health.
// state: "online" | "offline" | "idle" (belum diketahui)
const GAYA = {
  online: { titik: "bg-emerald-500", teks: "text-emerald-700", label: "Online" },
  offline: { titik: "bg-rose-500", teks: "text-rose-600", label: "Offline" },
  idle: { titik: "bg-slate-300", teks: "text-slate-500", label: "—" },
};

export default function ConnectionStatus({ label, state = "idle", hint }) {
  const s = GAYA[state] ?? GAYA.idle;
  return (
    <div title={hint} className="flex items-center gap-2 rounded-full border border-[#E7E4F6] bg-white px-3 py-1.5 text-xs">
      <span className={`h-2 w-2 rounded-full ${s.titik}`} />
      <span className="text-[#5B5875]">{label}</span>
      <span className={`font-semibold ${s.teks}`}>{s.label}</span>
    </div>
  );
}
