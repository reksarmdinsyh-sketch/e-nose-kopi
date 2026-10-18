import { useEffect, useState } from "react";
import { Coffee } from "lucide-react";
import ConnectionStatus from "./ConnectionStatus";
import { formatTime } from "../../lib/format";
import { api, usePoll } from "../../data/api";

// Header — bar atas: identitas sistem + status koneksi + jam berjalan.
// (B6b) Status koneksi kini HIDUP:
//   Backend  → /api/health  (5 dtk)   — mati kalau cargo run berhenti
//   DAQ03    → /api/devices (10 dtk)  — kolom is_online dari MQTT status;
//              kalau publisher mati mendadak, LWT broker yang mematikannya
export default function Header() {
  const [now, setNow] = useState(new Date());
  useEffect(() => {
    const timer = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(timer);
  }, []);

  const health = usePoll(api.health, 5000);
  const devices = usePoll(api.devices, 10000);
  const daq = devices.data?.find((d) => d.id.startsWith("DAQ")) ?? devices.data?.[0];

  return (
    <header className="sticky top-0 z-10 border-b border-stone-200 bg-[#FBF8F3]/95 backdrop-blur">
      <div className="flex h-16 flex-wrap items-center justify-between gap-3 px-4 md:px-6">
        <div className="flex items-center gap-3">
          <div className="flex h-10 w-10 items-center justify-center rounded-lg bg-amber-100 text-amber-700">
            <Coffee size={22} />
          </div>
          <div>
            <h1 className="text-lg font-bold leading-tight text-stone-900">E-Nose Kopi</h1>
            <p className="text-xs text-stone-500">
              Dashboard monitoring klasifikasi aroma kopi
            </p>
          </div>
        </div>
        <div className="flex items-center gap-5">
          <ConnectionStatus
            label="Backend"
            state={health.data ? "online" : health.error ? "offline" : "idle"}
            hint={health.data ? "REST API menjawab" : health.error?.message}
          />
          <ConnectionStatus
            label={daq ? daq.id : "Alat"}
            state={!devices.data ? (devices.error ? "offline" : "idle") : daq?.is_online ? "online" : "offline"}
            hint={daq ? `fw ${daq.fw_version ?? "?"} · terakhir ${daq.last_seen ?? "?"}` : "menunggu data armada"}
          />
          <span className="font-mono text-sm text-stone-600">{formatTime(now)}</span>
        </div>
      </div>
    </header>
  );
}
