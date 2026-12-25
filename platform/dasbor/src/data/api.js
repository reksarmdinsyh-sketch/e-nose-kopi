// api.js — satu-satunya pintu dasbor ke REST platform IoT5 (platform/src/api.rs).
// Path relatif: saat dev Vite mem-proxy /api ke :8080; di produksi platform
// menyajikan dasbor dari asal yang sama.
//
// Endpoint tulis membawa token admin (Authorization: Bearer). Token disimpan
// di localStorage peramban ini saja; tidak pernah ditulis ke kode.

import { useCallback, useEffect, useState } from "react";

const KUNCI_TOKEN = "iot5_admin_token";

export function bacaToken() {
  try {
    return localStorage.getItem(KUNCI_TOKEN) || "";
  } catch {
    return "";
  }
}

export function simpanToken(t) {
  try {
    if (t) localStorage.setItem(KUNCI_TOKEN, t);
    else localStorage.removeItem(KUNCI_TOKEN);
  } catch {
    /* penyimpanan peramban tidak tersedia */
  }
}

async function minta(path, opsi = {}) {
  const r = await fetch(path, opsi);
  if (!r.ok) {
    const isi = await r.text().catch(() => "");
    throw new Error(`HTTP ${r.status}: ${isi.slice(0, 300)}`);
  }
  return r.headers.get("content-type")?.includes("application/json") ? r.json() : r.text();
}

function tulis(path, body, json = true) {
  const headers = { Authorization: `Bearer ${bacaToken()}` };
  if (json) headers["Content-Type"] = "application/json";
  return minta(path, { method: "POST", headers, body: json ? JSON.stringify(body ?? {}) : body });
}

const q = (o) =>
  new URLSearchParams(Object.entries(o).filter(([, v]) => v !== undefined && v !== null && v !== "")).toString();

export const api = {
  kesehatan: () => minta("/api/health"),
  perangkat: () => minta("/api/perangkat"),
  daftarPerangkat: (p) => tulis("/api/perangkat", p),
  inferensi: (p) => minta(`/api/inferensi?${q(p)}`),
  penerimaan: (jam = 24) => minta(`/api/penerimaan?jam=${jam}`),
  suratMati: (batas = 50) => minta(`/api/surat-mati?batas=${batas}`),
  alarm: (status) => minta(`/api/alarm?${q({ status, batas: 200 })}`),
  akuiAlarm: (id) => tulis(`/api/alarm/${id}/akui`),
  firmware: () => minta("/api/firmware"),
  unggahFirmware: (berkas, fwVersion, kanal, catatan) => {
    const fd = new FormData();
    fd.append("fw_version", fwVersion);
    fd.append("kanal", kanal);
    if (catatan) fd.append("catatan", catatan);
    fd.append("berkas", berkas);
    return tulis("/api/firmware", fd, false);
  },
  kampanye: () => minta("/api/ota/kampanye"),
  rinciKampanye: (id) => minta(`/api/ota/kampanye/${encodeURIComponent(id)}`),
  buatKampanye: (p) => tulis("/api/ota/kampanye", p),
  batalKampanye: (id) => tulis(`/api/ota/kampanye/${encodeURIComponent(id)}/batal`),
  // Laporan PDF: unduh sebagai blob agar dasbor dapat menampilkan proses dan galat.
  unduhLaporan: async (awal, akhir) => {
    const r = await fetch(`/api/laporan.pdf?${q({ awal, akhir })}`);
    if (!r.ok) throw new Error(`HTTP ${r.status}: ${(await r.text().catch(() => "")).slice(0, 300)}`);
    const nama = /filename="([^"]+)"/.exec(r.headers.get("content-disposition") ?? "")?.[1] ?? "laporan_otomatis.pdf";
    const url = URL.createObjectURL(await r.blob());
    const el = document.createElement("a");
    el.href = url;
    el.download = nama;
    document.body.appendChild(el);
    el.click();
    el.remove();
    setTimeout(() => URL.revokeObjectURL(url), 60000);
    return nama;
  },
};

/** Ambil data berkala. `muat()` memaksa muat ulang (mis. setelah aksi). */
export function usePoll(fn, ms, deps = []) {
  const [data, setData] = useState(null);
  const [error, setError] = useState(null);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const muat = useCallback(() => fn().then((d) => { setData(d); setError(null); }, setError), deps);
  useEffect(() => {
    muat();
    const t = setInterval(muat, ms);
    return () => clearInterval(t);
  }, [muat, ms]);
  return { data, error, muat };
}
