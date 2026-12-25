import { useEffect, useState } from "react";
import { Bell, KeyRound } from "lucide-react";
import ConnectionStatus from "./ConnectionStatus";
import { Logo, NAV_ITEMS } from "./Sidebar";
import { api, bacaToken, simpanToken, usePoll } from "../../data/api";

// Header — judul halaman, status layanan (/api/health), alarm aktif, token admin, jam.
export default function Header({ page, onNavigate }) {
  const [now, setNow] = useState(new Date());
  const [token, setToken] = useState(bacaToken());
  const [ubahToken, setUbahToken] = useState(false);
  useEffect(() => {
    const t = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(t);
  }, []);
  const h = usePoll(api.kesehatan, 5000);
  const alarm = usePoll(() => api.alarm("aktif"), 10000);
  const nAlarm = alarm.data?.baris?.length ?? 0;
  const st = (ok) => (!h.data ? (h.error ? "offline" : "idle") : ok ? "online" : "offline");
  const hal = NAV_ITEMS.find((n) => n.id === page) ?? NAV_ITEMS[0];

  return (
    <header className="space-y-4 px-4 pt-5 md:px-7">
      <div className="lg:hidden"><Logo /></div>
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <h1 className="text-[26px] font-bold leading-tight tracking-tight text-[#16142B]">{hal.judul}</h1>
          <p className="mt-0.5 text-sm text-[#7D7A96]">{hal.ket}</p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          {ubahToken ? (
            <form onSubmit={(e) => { e.preventDefault(); simpanToken(token); setUbahToken(false); }}
              className="flex items-center gap-1 rounded-full border border-[#E7E4F6] bg-white p-1 pl-3">
              <input type="password" autoComplete="off" autoFocus value={token} onChange={(e) => setToken(e.target.value)} placeholder="token admin"
                className="w-36 bg-transparent text-sm outline-none" />
              <button className="rounded-full bg-[#6553D6] px-3 py-1.5 text-xs font-semibold text-white">Simpan</button>
            </form>
          ) : (
            <button onClick={() => setUbahToken(true)}
              title="Token admin untuk unggah firmware, kampanye OTA, pendaftaran perangkat, dan pengakuan alarm"
              className="flex h-10 items-center gap-2 rounded-full border border-[#E7E4F6] bg-white px-4 text-xs font-semibold text-[#5B5875] hover:bg-[#F6F4FF]">
              <KeyRound size={15} /> {bacaToken() ? "Token tersimpan" : "Masuk admin"}
            </button>
          )}
          <button onClick={() => onNavigate("alarm")} aria-label={`Alarm aktif: ${nAlarm}`} title={`Alarm aktif: ${nAlarm}`}
            className="relative flex h-10 w-10 items-center justify-center rounded-full border border-[#E7E4F6] bg-white text-[#16142B] hover:bg-[#F6F4FF]">
            <Bell size={17} />
            {nAlarm > 0 && <span className="absolute -right-1 -top-1 min-w-5 rounded-full bg-rose-500 px-1 text-center text-[10px] font-bold leading-5 text-white">{nAlarm}</span>}
          </button>
          <div className="flex h-10 items-center rounded-full border border-[#E7E4F6] bg-white px-4 text-sm font-semibold tabular-nums text-[#16142B]">
            {now.toLocaleTimeString("id-ID")}
          </div>
        </div>
      </div>
      <div className="flex flex-wrap gap-2">
        <ConnectionStatus label="API" state={h.data && !h.error ? "online" : h.error ? "offline" : "idle"} hint={h.error?.message} />
        <ConnectionStatus label="Basis data" state={st(h.data?.basis_data)} />
        <ConnectionStatus label="Ingestion" state={st(h.data?.mqtt_ingestion)} />
        <ConnectionStatus label="Server OTA" state={st(h.data?.mqtt_ota)} />
      </div>
    </header>
  );
}
