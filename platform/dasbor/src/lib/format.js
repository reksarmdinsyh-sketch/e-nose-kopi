// format.js — pemformat tampilan. Waktu dari API selalu UTC (berakhiran Z);
// ditampilkan dalam zona waktu peramban.

export function waktu(iso) {
  if (!iso) return "—";
  const d = new Date(iso);
  return d.toLocaleString("id-ID", { dateStyle: "short", timeStyle: "medium" });
}

export function jamSaja(iso) {
  if (!iso) return "—";
  return new Date(iso).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
}

export function durasi(detik) {
  if (detik == null) return "—";
  const s = Math.max(0, Math.round(detik));
  if (s < 60) return `${s} dtk`;
  if (s < 3600) return `${Math.floor(s / 60)} mnt ${s % 60} dtk`;
  return `${Math.floor(s / 3600)} j ${Math.floor((s % 3600) / 60)} mnt`;
}

export function sejak(iso) {
  if (!iso) return null;
  return (Date.now() - new Date(iso).getTime()) / 1000;
}

export function persen(a, b) {
  if (!b) return "—";
  return `${((100 * a) / b).toLocaleString("id-ID", { maximumFractionDigits: 2 })} %`;
}

export function angka(x) {
  return x == null ? "—" : Number(x).toLocaleString("id-ID");
}

/** Jumlahkan penghitung per jam menjadi per hari kalender waktu lokal. */
export function perHari(perJam) {
  const m = new Map();
  for (const r of perJam ?? []) {
    const hari = new Date(r.jam).toLocaleDateString("id-ID", { day: "numeric", month: "short" });
    const s = m.get(hari) ?? { hari, masuk: 0, diterima: 0, ditolak: 0, duplikat: 0 };
    for (const k of ["masuk", "diterima", "ditolak", "duplikat"]) s[k] += r[k] ?? 0;
    m.set(hari, s);
  }
  return [...m.values()];
}
