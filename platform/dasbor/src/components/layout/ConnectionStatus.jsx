// ConnectionStatus — titik indikator koneksi (Backend / ESP32).
// Sekarang masih "idle" (dummy); di Fase 5–7 status akan hidup
// mengikuti kondisi koneksi WebSocket dan aliran data ESP32.
//
// state: "online" | "offline" | "idle" (belum diketahui)
const STYLES = {
  online:  { dot: "bg-emerald-500", text: "text-emerald-600", label: "Online" },
  offline: { dot: "bg-red-500",     text: "text-red-600",     label: "Offline" },
  idle:    { dot: "bg-stone-400",   text: "text-stone-400",   label: "—" },
};

export default function ConnectionStatus({ label, state = "idle", hint }) {
  const s = STYLES[state] ?? STYLES.idle;
  return (
    <div className="flex items-center gap-2" title={hint}>
      <span className="relative flex h-2.5 w-2.5">
        {state === "online" && (
          <span
            className={`absolute inline-flex h-full w-full animate-ping rounded-full opacity-60 ${s.dot}`}
          />
        )}
        <span className={`relative inline-flex h-2.5 w-2.5 rounded-full ${s.dot}`} />
      </span>
      <span className="text-xs text-stone-500">{label}</span>
      <span className={`text-xs font-semibold ${s.text}`}>{s.label}</span>
    </div>
  );
}
