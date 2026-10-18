// ============================================================
// csv.js — util ekspor CSV untuk menu Riwayat (wajib dari dosen).
// Sekarang (data dummy): diekspor langsung dari memori browser.
// Fase 8 nanti: data diambil dari backend Rust (GET /api/riwayat.csv),
// karena histori lengkap hanya ada di database.
// ============================================================

import { downloadFile } from "./download";

// Mengubah array of object → teks CSV.
// columns: [{ label: "Judul Kolom", value: (row) => ... }]
export function toCsv(rows, columns) {
  // escape: bungkus dengan tanda kutip bila mengandung koma/kutip/newline
  const escape = (v) => {
    const s = v == null ? "" : String(v);
    return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const header = columns.map((c) => escape(c.label)).join(",");
  const body = rows
    .map((r) => columns.map((c) => escape(c.value(r))).join(","))
    .join("\n");
  return `${header}\n${body}\n`;
}

// Membuat file CSV dan langsung mengunduhnya lewat browser.
// "\uFEFF" = BOM UTF-8 supaya Excel membaca UTF-8 dengan benar
// (khusus CSV — JSON TIDAK boleh pakai BOM karena merusak parser ketat).
export function downloadCsv(filename, rows, columns) {
  downloadFile(filename, "\uFEFF" + toCsv(rows, columns), "text/csv");
}
