// ============================================================
// api.js — SATU-SATUNYA pintu dashboard berbicara dengan backend Rust (B6).
// Pola pikir: ini "resepsionis". Komponen tidak boleh fetch sendiri ke
// macam-macam URL; semua lewat sini, jadi kalau endpoint berubah, cukup
// satu file yang dirawat.
//
// Kenapa path relatif ("/api/...")? Saat dev, Vite mem-proxy /api ke
// backend :8080 (lihat vite.config.js → server.proxy). Di produksi (B7,
// Azure), backend yang sama menyajikan file statis — path relatif tetap
// benar tanpa diubah apa pun.
// ============================================================

import { useEffect, useState, useCallback } from "react";

/** fetch + lempar Error berisi status HTTP kalau bukan 2xx. */
async function getJson(path) {
  const r = await fetch(path);
  if (!r.ok) {
    const body = await r.text().catch(() => "");
    throw new Error(`HTTP ${r.status}: ${body.slice(0, 120)}`);
  }
  return r.json();
}

export const api = {
  health: () => getJson("/api/health"),
  devices: () => getJson("/api/devices"),
  measurements: (limit = 100) => getJson(`/api/measurements?limit=${limit}`),
  measurement: (name) => getJson(`/api/measurements/${name}`),
  samples: (name) => getJson(`/api/measurements/${name}/samples`),
  predictions: (device, limit = 200) =>
    getJson(`/api/predictions?device=${encodeURIComponent(device)}&limit=${limit}`),
  // --- B8-OTA (docs/13 §3) ---
  otaPackages: () => getJson("/api/ota/packages"),
  otaStatus: () => getJson("/api/ota/status"),
  otaUpload: async (file, fwTitle, fwVersion, notes) => {
    const fd = new FormData();
    fd.append("file", file);
    fd.append("fw_title", fwTitle);
    fd.append("fw_version", fwVersion);
    if (notes) fd.append("notes", notes);
    const r = await fetch("/api/ota/packages", { method: "POST", body: fd });
    if (!r.ok) throw new Error(`HTTP ${r.status}: ${(await r.text()).slice(0, 200)}`);
    return r.json();
  },
  otaAssign: async (deviceId, packageId) => {
    const r = await fetch("/api/ota/assign", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ device_id: deviceId, package_id: packageId }),
    });
    if (!r.ok) throw new Error(`HTTP ${r.status}: ${(await r.text()).slice(0, 200)}`);
    return r.json();
  },
  // --- B9: verifikasi sesi + skor akurasi (admin) ---
  coffees: () => getJson("/api/coffees"),
  verifyGet: (name) => getJson(`/api/verify/${encodeURIComponent(name)}`),
  verifyPost: async (name, trueCoffeeId, notes) => {
    const r = await fetch(`/api/verify/${encodeURIComponent(name)}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ true_coffee_id: trueCoffeeId, notes: notes || null }),
    });
    if (!r.ok) throw new Error(`HTTP ${r.status}: ${(await r.text()).slice(0, 200)}`);
    return r.json();
  },
  accuracy: () => getJson("/api/accuracy"),
};

/**
 * usePoll — hook "mata air": memanggil fungsi fetch saat komponen tampil,
 * lalu mengulanginya tiap intervalMs (auto-refresh), plus refresh manual.
 *
 * Nilai balik: { data, error, loading, refresh, lastFetch }
 *   data      — hasil fetch terakhir (null sebelum pertama sukses)
 *   error     — Error terakhir (null kalau sehat); Data LAMA tetap dipakai,
 *               dashboard tidak "kosong" hanya karena backend kedip sebentar
 *   refresh() — panggil untuk memaksa fetch sekarang (tombol refresh)
 *   lastFetch — Date keberhasilan terakhir (untuk tulisan "diperbarui …")
 */
export function usePoll(fetcher, intervalMs = 10000, deps = []) {
  const [data, setData] = useState(null);
  const [error, setError] = useState(null);
  const [loading, setLoading] = useState(true); // hanya pemuatan PERTAMA
  const [lastFetch, setLastFetch] = useState(null);

  const run = useCallback(async () => {
    try {
      const d = await fetcher();
      setData(d);
      setError(null);
      setLastFetch(new Date());
    } catch (e) {
      setError(e);
    } finally {
      setLoading(false);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);

  useEffect(() => {
    run(); // segera saat mount
    if (!intervalMs) return; // 0/null → tanpa auto-refresh
    const t = setInterval(run, intervalMs);
    return () => clearInterval(t); // bersih-bersih saat komponen lepas
  }, [run, intervalMs]);

  return { data, error, loading, refresh: run, lastFetch };
}
