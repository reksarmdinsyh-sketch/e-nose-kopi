import { useEffect, useState } from "react";
import { KeyRound, RadioTower } from "lucide-react";
import ConnectionStatus from "./ConnectionStatus";
import { api, bacaToken, simpanToken, usePoll } from "../../data/api";

// Header — identitas platform, status layanan (/api/health), dan token admin.
export default function Header() {
  const [now, setNow] = useState(new Date());
  const [token, setToken] = useState(bacaToken());
  const [ubahToken, setUbahToken] = useState(false);
  useEffect(() => {
    const t = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(t);
  }, []);
  const h = usePoll(api.kesehatan, 5000);
  const st = (ok) => (!h.data ? (h.error ? "offline" : "idle") : ok ? "online" : "offline");

  return (
    <header className="sticky top-0 z-10 border-b border-stone-200 bg-stone-50/95 backdrop-blur">
      <div className="flex min-h-16 flex-wrap items-center justify-between gap-3 px-4 py-2 md:px-6">
        <div className="flex items-center gap-3">
          <div className="flex h-10 w-10 items-center justify-center rounded-lg bg-amber-100 text-amber-700">
            <RadioTower size={22} />
          </div>
          <div>
            <h1 className="text-lg font-bold leading-tight text-stone-900">Platform IoT5 · Kelas 5C</h1>
            <p className="text-xs text-stone-500">
              Kontrak MQTT/OTA v{h.data?.versi_kontrak ?? "?"} · platform {h.data?.versi_platform ?? "?"}
            </p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-4">
          <ConnectionStatus label="API" state={h.data ? "online" : h.error ? "offline" : "idle"} hint={h.error?.message} />
          <ConnectionStatus label="Basis data" state={st(h.data?.basis_data)} />
          <ConnectionStatus label="Ingestion" state={st(h.data?.mqtt_ingestion)} />
          <ConnectionStatus label="Server OTA" state={st(h.data?.mqtt_ota)} />
          {ubahToken ? (
            <form onSubmit={(e) => { e.preventDefault(); simpanToken(token); setUbahToken(false); }} className="flex gap-1">
              <input type="password" autoComplete="off" value={token} onChange={(e) => setToken(e.target.value)} placeholder="token admin"
                className="w-40 rounded border border-stone-300 px-2 py-1 text-xs" />
              <button className="rounded bg-amber-700 px-2 text-xs text-white">Simpan</button>
            </form>
          ) : (
            <button onClick={() => setUbahToken(true)} className="flex items-center gap-1 text-xs text-stone-500 hover:text-stone-800"
              title="Token admin untuk unggah firmware, kampanye OTA, pendaftaran perangkat, dan pengakuan alarm">
              <KeyRound size={14} /> {bacaToken() ? "token tersimpan" : "masukkan token admin"}
            </button>
          )}
          <span className="font-mono text-sm text-stone-600">{now.toLocaleTimeString("id-ID")}</span>
        </div>
      </div>
    </header>
  );
}
