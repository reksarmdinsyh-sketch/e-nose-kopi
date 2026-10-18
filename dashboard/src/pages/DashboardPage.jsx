import DetectionPanel from "../components/detection/DetectionPanel";
import SensorCard from "../components/sensors/SensorCard";
import SensorLineChart from "../components/charts/SensorLineChart";
import HistoryTable from "../components/history/HistoryTable";
import ExportButtons from "../components/history/ExportButtons";
import Section from "../components/common/Section";
import { SENSORS } from "../lib/constants";
import { api, usePoll } from "../data/api";

// DashboardPage (B6b) — halaman utama, kini 100% LIVE dari backend:
//
//   ● Panel deteksi : prediksi TERBARU dari /api/predictions (MySQL)
//                     + badge kualitas (warmed_up / features_in_range)
//   ● 8 kartu sensor: ringkasan rekaman TERBARU — rentang min→maks volt
//                     + sparkline deret samples-nya
//   ● Grafik besar  : deret 8 kanal rekaman terbaru (milidetik → volt)
//   ● Riwayat       : 10 log inferensi asli terakhir (kolom Kualitas)
//
// Rekaman terbaru dilacak otomatis: kalau sesi baru mulai di alat/publisher,
// dashboard bergeser mengikutinya pada poll berikutnya.
export default function DashboardPage() {
  // Poll 1 — prediksi terbaru (mudah: data kecil, 10 dtk).
  const predsState = usePoll(() => api.predictions("DAQ03", 20), 10000);
  const predictions = predsState.data ?? [];
  const latest = predictions[0] ?? null;

  // Poll 2 — rekaman terbaru; lalu poll 3 mengambil samples-nya.
  const measState = usePoll(() => api.measurements(1), 10000);
  const latestMeas = measState.data?.[0] ?? null;

  // Poll 3 — samples rekaman terbaru. Key fetcher ikut nama: kalau rekaman
  // terbaru berubah (sesi baru), fetcher berganti → usePoll me-refetch.
  const latestName = latestMeas?.name ?? null;
  const samplesState = usePoll(
    () => (latestName ? api.samples(latestName) : Promise.resolve([])),
    30000,
    [latestName]
  );
  const samples = samplesState.data ?? [];

  // Baris grafik: {label, mq3, mq135, ...} volt — persis bentuk yang dipakai
  // modal detail (t_s = detik dari backend).
  const rows = samples.map((s) => {
    const r = { label: `${s.t_s}s` };
    for (const sensor of SENSORS) r[sensor.id] = s[`${sensor.id}_v`];
    return r;
  });
  // Sparkline kartu: deret nilai satu kanal (urut waktu pakai t_s), 60 titik terakhir.
  const sparkOf = (id) =>
    samples
      .filter((s) => s.t_s != null)
      .sort((a, b) => a.t_s - b.t_s)
      .slice(-60)
      .map((s) => s[`${id}_v`]);

  return (
    <main className="space-y-6 p-4 md:p-6">
      {/* PANEL HERO */}
      <Section title="Deteksi Terkini">
        <DetectionPanel data={latest} />
      </Section>

      {/* 8 KARTU SENSOR — ringkasan rekaman terbaru */}
      <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
        {SENSORS.map((s) => (
          <SensorCard key={s.id} sensor={s} points={sparkOf(s.id)} />
        ))}
      </div>

      <p className="-mt-3 text-right text-[11px] text-stone-400">
        ringkasan dari {latestName ? `rekaman ${latestName}` : "rekaman terbaru"}
        {samples.length > 0 &&
          ` · ${samples.length} sampel · ${samples[0]?.t_s}–${samples[samples.length - 1]?.t_s} dtk`}
      </p>

      {/* GRAFIK SENSOR */}
      <Section
        title="Grafik Deret Waktu Sensor"
        subtitle={
          latestName
            ? `rekaman ${latestName} · volt · skala otomatis per rentang data`
            : "menunggu rekaman…"
        }
      >
        {rows.length > 0 ? (
          <SensorLineChart data={rows} sensors={SENSORS} yDomain={[0, "auto"]} />
        ) : (
          <div className="flex h-80 items-center justify-center text-sm text-stone-400">
            {samplesState.loading
              ? "Memuat deret rekaman…"
              : "Belum ada rekaman. Jalankan publisher / alat."}
          </div>
        )}
      </Section>

      {/* RIWAYAT KLASIFIKASI ASLI */}
      <Section
        title="Riwayat Klasifikasi"
        subtitle="log inferensi asli tersimpan di MySQL · 10 terakhir"
        actions={<ExportButtons rows={predictions} />}
      >
        <HistoryTable rows={predictions} />
      </Section>
    </main>
  );
}
