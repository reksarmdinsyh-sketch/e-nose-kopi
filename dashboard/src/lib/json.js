// ============================================================
// json.js — util ekspor JSON untuk menu Riwayat.
// JSON cocok untuk konsumsi program/API: struktur bersarang utuh.
// ============================================================

import { downloadFile } from "./download";

export function downloadJson(filename, payload) {
  // argumen ke-3 (angka 2) = pretty-print: hasil rapi, enak dibaca manusia
  downloadFile(filename, JSON.stringify(payload, null, 2), "application/json");
}
