// ============================================================
// download.js — util paling dasar: mengubah STRING menjadi file
// yang diunduh browser. Dipakai bersama oleh export CSV dan JSON.
// ============================================================

export function downloadFile(filename, text, mimeType) {
  const blob = new Blob([text], { type: `${mimeType};charset=utf-8` });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url); // bebaskan memori
}

// Cap waktu untuk nama file: 2026-09-07-10-30-15
export function exportStamp(date = new Date()) {
  return date.toISOString().slice(0, 19).replace(/[:T]/g, "-");
}
