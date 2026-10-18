// ============================================================
// format.js — util kecil untuk menampilkan data dengan konsisten.
// Dipakai banyak komponen; cukup tulis sekali di sini.
// ============================================================

// 0.92 → "92%"
export function formatPercent(value, digits = 0) {
  if (value == null || Number.isNaN(value)) return "—";
  return `${(value * 100).toFixed(digits)}%`;
}

// 4095 → "4.095" (gaya id-ID pakai titik ribuan)
export function formatNumber(value) {
  if (value == null || Number.isNaN(value)) return "—";
  return new Intl.NumberFormat("id-ID").format(value);
}

// Date → "10.30.15"
export function formatTime(date) {
  return new Intl.DateTimeFormat("id-ID", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  }).format(date);
}

// Date → "7 Sep 2025, 10.30.15" (dipakai tabel riwayat & nama file CSV)
export function formatDateTime(date) {
  return new Intl.DateTimeFormat("id-ID", {
    dateStyle: "medium",
    timeStyle: "medium",
  }).format(date);
}

// Detik → "1 jam 5 mnt" / "12 mnt 30 dtk" / "45 dtk" — untuk durasi sesi
export function formatDuration(totalSeconds) {
  const s = Math.max(0, Math.floor(totalSeconds));
  const m = Math.floor(s / 60);
  const h = Math.floor(m / 60);
  if (h > 0) return `${h} jam ${m % 60} mnt`;
  if (m > 0) return `${m} mnt ${s % 60} dtk`;
  return `${s} dtk`;
}

// Date → "2 dtk lalu" / "5 mnt lalu" — untuk indikator "data basi"
export function formatRelative(date, now = new Date()) {
  const s = Math.max(0, Math.round((now - new Date(date)) / 1000));
  if (s < 3) return "baru saja";
  if (s < 60) return `${s} dtk lalu`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m} mnt lalu`;
  return `${Math.floor(m / 60)} jam lalu`;
}
