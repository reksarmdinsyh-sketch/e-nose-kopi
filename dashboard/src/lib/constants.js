// ============================================================
// constants.js — SATU-SATUNYA tempat definisi sensor & kelas kopi.
// Jika Kelas A mengubah nama sensor / label kelas, cukup ubah file
// INI saja; seluruh dashboard ikut menyesuaikan. ("single source of truth")
// ============================================================

export const DEVICE_ID = "esp32-enose-01";

// 8 sensor gas + gas targetnya (lihat dokumen desain).
// "color" dipakai konsisten di sparkline, grafik garis, dan radar.
export const SENSORS = [
  { id: "mq3",     name: "MQ-3",     target: "Alkohol / etanol",          color: "#f59e0b" },
  { id: "mq6",     name: "MQ-6",     target: "LPG / butana",              color: "#0ea5e9" },
  { id: "mq7",     name: "MQ-7",     target: "Karbon monoksida (CO)",     color: "#10b981" },
  { id: "mq135",   name: "MQ-135",   target: "Kualitas udara (NH₃ dll.)", color: "#8b5cf6" },
  { id: "tgs2600", name: "TGS-2600", target: "Kontaminan udara (H₂, CO)", color: "#ef4444" },
  { id: "tgs2602", name: "TGS-2602", target: "VOC, amonia, H₂S",          color: "#f97316" },
  { id: "tgs2611", name: "TGS-2611", target: "Metana / gas alam",         color: "#14b8a6" },
  { id: "tgs2620", name: "TGS-2620", target: "Alkohol & uap pelarut",     color: "#ec4899" },
];

// Urutan id sensor — untuk memetakan objek `sensors` di payload ESP32.
export const SENSOR_IDS = SENSORS.map((s) => s.id);

// PLACEHOLDER: label kelas kopi — WAJIB disamakan dengan model AI Kelas A!
export const COFFEE_CLASSES = ["arabika", "robusta", "liberika"];

// Rentang ADC mentah ESP32 (12-bit). Ubah bila Kelas A memakai satuan ppm dll.
export const ADC_MIN = 0;
export const ADC_MAX = 4095;

// Interval data yang diharapkan dari ESP32 (dipakai simulator & deteksi data "stale").
export const SAMPLE_INTERVAL_MS = 1000;
