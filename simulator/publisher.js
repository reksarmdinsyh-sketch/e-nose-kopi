/**
 * publisher.js — Publisher dummy v2: "mesin pembuat rekaman palsu".
 *
 * Perannya di proyek: berpura-pura menjadi alat DAQ milik Kelas A (ESP32-S3
 * + 8 sensor + model TinyML) supaya backend/dashboard Kelas C bisa dibangun
 * dan diuji TANPA menunggu hardware jadi (prinsip: dummy data first).
 *
 * Siklus yang disimulasikan per sesi (persis protokol alat asli):
 *   measurement/start  →  N× pesan samples (QoS 1)  →  inference  →  stop
 *   …lalu tidur dengan jeda ACAK, dan mulai sesi baru dengan ID baru.
 *
 * Kontrak v2.1 (docs/09): payload samples & inference membawa
 *   schema: "2.1"  dan  quality: { warmed_up, features_in_range }.
 *
 * Cara menjalankan (dari folder ini):
 *   npm install          ← sekali saja, memasang pustaka mqtt
 *   node publisher.js            ← terus-menerus sampai Ctrl+C
 *   node publisher.js --once     ← tepat satu sesi lalu berhenti
 *   node publisher.js --sessions 3
 * Opsional via environment:
 *   BROKER_URL=mqtt://localhost:1883   DAQ=DAQ03   HURRY=1 (tanpa jeda nyata)
 */

const fs = require("fs");
const path = require("path");
const mqtt = require("mqtt");

// --------------------------- konfigurasi ---------------------------------
const BROKER_URL = process.env.BROKER_URL || "mqtt://localhost:1883";
// Kredensial broker (B7, Azure): isi dua-duanya kalau broker bergembok;
// kosong = anonim (pengembangan lokal).
const MQTT_USER = process.env.MQTT_USER || "";
const MQTT_PASS = process.env.MQTT_PASS || "";
const DAQ = process.env.DAQ || "DAQ03";
const SCHEMA = "2.1";
const FW = "sim-2.1.0";

// Ritme sesi. Alat asli: pemanasan 300 s, rekam 500 s @ 1 Hz.
// Simulasi dipercepat: 60 "detik rekaman" per sesi, dikirim 4 baris/pesan
// dengan jeda nyata 1 detik antar pesan (≈15 detik nyata per sesi).
const SESSION_SECONDS = 60;      // panjang rekaman (detik dunia-sensor)
const ROWS_PER_MSG = 4;          // 1 Hz × 4 baris = satu pesan per 4 detik
const MSG_PERIOD_MS = 1000;      // jeda nyata antar pesan samples
const WARMUP_S = 8;              // 8 detik pertama: sensor "belum stabil"
const GAP_MIN_S = 15;            // jeda antar sesi, ACAK (lihat catatan NTP
const GAP_MAX_S = 45;            //   di doc 09 — jangan serentak!)
const DEGRADED_EVERY = 3;        // tiap sesi ke-3 sengaja jadi "degraded"

const ONLY_ONCE = process.argv.includes("--once");
const N_SESS = (() => {
  const i = process.argv.indexOf("--sessions");
  return i > 0 ? parseInt(process.argv[i + 1], 10) : Infinity;
})();
const HURRY = !!process.env.HURRY;

// --------------------- util kecil ----------------------------------------
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const rand = (a, b) => a + Math.random() * (b - a);
const pad = (n) => String(n).padStart(2, "0");

/** ISO-8601 dengan offset zona nyata mesin ini (WIB → +07:00). */
function isoLocal(d = new Date()) {
  const off = -d.getTimezoneOffset(); // menit, WIB = +420
  const sign = off >= 0 ? "+" : "-";
  const abs = Math.abs(off);
  const p2 = (x) => String(x).padStart(2, "0");
  return (
    `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}` +
    `T${p2(d.getHours())}:${p2(d.getMinutes())}:${p2(d.getSeconds())}` +
    `${sign}${p2(Math.floor(abs / 60))}:${p2(abs % 60)}`
  );
}

// Nomor sesi disimpan di file kecil supaya tidak menabrak Measurement_ID
// lama saat skrip dijalankan ulang (nama itu UNIQUE di database).
const STATE_FILE = path.join(__dirname, ".state.json");
function nextSessionNo() {
  let n = 1;
  try { n = (JSON.parse(fs.readFileSync(STATE_FILE, "utf8")).n || 0) + 1; } catch {}
  fs.writeFileSync(STATE_FILE, JSON.stringify({ n }));
  return n;
}

// ------------------- model sensor (dunia-mini) ----------------------------
// Baseline volt per kanal meniru data uji B4b. Volt→raw (ADS1115, FSR 4.096,
// pembagi 1/2): raw = volt × 4000  ⇒  0.5125 V ≈ 2050.
const BASE_V = [0.030, 0.0084, -0.001, 0.5125, 0.4695, 0.7494, 0.0164, 0.0028];

/**
 * Satu bacaan 8 kanal pada detik ke-t sesi.
 * Kurva: baseline × respon sensor (naik mendekati jenuh, 1−e^(−t/τ)),
 * + derau kecil. Kopi berbeda → penguat aroma berbeda → pola (bukan
 * konsentrasi!) yang bisa dibedakan model — persis Bab 19 modul.
 */
function sampleRow(t, arabika, degraded) {
  const gain = arabika
    ? [0.10, 0.06, 0.03, 0.22, 0.15, 0.08, 0.12, 0.05]
    : [0.07, 0.04, 0.05, 0.16, 0.10, 0.19, 0.06, 0.09];
  const s = BASE_V.map((v0, i) => {
    const resp = 1 + gain[i] * (1 - Math.exp(-t / 25));
    const noise = (Math.random() - 0.5) * 0.0012;
    const drift = degraded ? Math.sin(t / 5) * 0.01 : 0; // sesi rusak: ngambang
    return Math.round((v0 * resp + noise + drift) * 4000);
  });
  return { t: 0, s }; // t diisi pemanggil (offset dalam batch)
}

// --------------------------- satu sesi ------------------------------------
async function runSession(client, sessNo) {
  // measurement_id: M & aliquot berputar, kopi ganti spesies bergantian.
  const m = ((sessNo - 1) % 99) + 1;
  const a = ((sessNo - 1) % 4) + 1;
  const c = (sessNo % 2 === 1 ? 7 : 8) + Math.floor((sessNo - 1) / 8) % 10;
  const arabika = c % 2 === 1;
  const coffee = `C${pad(c)}`;
  const day = new Date().getDate(); // batch mengikuti tanggal (B27, B28, …)
  const mid = `${DAQ}_B${pad(day)}_${coffee}_A${pad(a)}_M${pad(m)}`;
  const degraded = sessNo % DEGRADED_EVERY === 0; // sesi ke-3, 6, 9, …

  // --- 1) measurement/start (metadata induk; perhatikan protocol_ver ≠  ---
  // ---    schema: yang satu versi PROTOKOL ukur, yang satu versi PAYLOAD) ---
  const startedAt = new Date();
  await pub(client, `enose/${DAQ}/measurement/start`, {
    measurement_id: mid, daq_id: DAQ,
    batch_id: `B${pad(day)}`, group_no: 7, coffee_id: coffee, aliquot_id: `A${pad(a)}`,
    species: arabika ? "Arabica" : "Robusta", bean_state: "ground", mass_g: 10,
    room_t_c: +rand(28.5, 30.5).toFixed(1), room_rh_pct: +rand(60, 70).toFixed(1),
    warmup_min: 10, heating_s: 300, duration_s: SESSION_SECONDS, fs_hz: 1.0,
    pga_fsr_v: "±4.096", divider_ratio: "1/2", protocol_ver: "1.0",
    operator: "sim", qc_flag: "OK", notes: degraded ? "sim: sesi degraded" : "sim: sesi normal",
    fw_version: FW, ts_start: isoLocal(startedAt),
  });
  console.log(`\n[sesi ${sessNo}] ${mid}  (${arabika ? "Arabica" : "Robusta"}${degraded ? ", DEGRADED" : ""})`);

  // --- 2) samples: ROWS_PER_MSG baris per pesan, QoS 1 ----------------------
  let seq = 0;
  for (let t0 = 0; t0 < SESSION_SECONDS; t0 += ROWS_PER_MSG) {
    const warmedUp = !degraded && t0 >= WARMUP_S;
    const rows = [];
    for (let r = 0; r < ROWS_PER_MSG; r++) {
      const row = sampleRow(t0 + r, arabika, degraded);
      row.t = r; // offset dalam batch (waktu baris = t0_s + t)
      rows.push(row);
    }
    await pub(client, `enose/${DAQ}/samples`, {
      measurement_id: mid, daq_id: DAQ, seq: seq++,
      schema: SCHEMA,                       // v2.1
      quality: { warmed_up: warmedUp, features_in_range: !degraded }, // v2.1
      t0_s: t0, dt_s: 1.0,
      env: { temp_c: +rand(29, 30).toFixed(1), rh_pct: +rand(62, 68).toFixed(1), dht_age_s: +rand(0.2, 1.5).toFixed(1) },
      rows,
    });
    process.stdout.write(`\r  samples terkirim: ${t0 + ROWS_PER_MSG}/${SESSION_SECONDS} dtk`);
    if (!HURRY) await sleep(MSG_PERIOD_MS);
  }
  console.log();

  // Telemetri ringan (operasional) — ikut menghidupkan /api/devicesnanti.
  await pub(client, `enose/${DAQ}/telemetry`, {
    device_id: DAQ, timestamp: isoLocal(),
    temp_c: +rand(29, 30).toFixed(1), rh_pct: +rand(62, 68).toFixed(1),
    fw_version: FW, seq: sessNo, uptime_s: sessNo * 900,
  });

  // --- 3) inference: model pada alat menebak spesies -------------------------
  // Sesi normal: yakin benar. Sesi degraded: ragu-ragu (conf rendah) dan
  // quality jujur berkata false → backend menandai [DEGRADED] di log.
  const benar = degraded ? Math.random() < 0.6 : Math.random() < 0.92;
  await pub(client, `enose/${DAQ}/inference`, {
    device_id: DAQ, measurement_id: mid, coffee_id: coffee,
    batch_id: `B${pad(day)}`, aliquot_id: `A${pad(a)}`,
    prediction: benar === arabika ? "Arabica" : "Robusta",
    confidence: degraded ? +rand(0.55, 0.7).toFixed(3) : +rand(0.85, 0.97).toFixed(3),
    inference_time_ms: Math.round(rand(75, 95)),
    temperature: +rand(29, 30).toFixed(1), humidity: +rand(62, 68).toFixed(1),
    model_version: "dummy-clf-v2", fw_version: FW, seq: seq++,
    schema: SCHEMA,                       // v2.1
    quality: { warmed_up: !degraded, features_in_range: !degraded },
    timestamp: isoLocal(),
  });

  // --- 4) measurement/stop ---------------------------------------------------
  await pub(client, `enose/${DAQ}/measurement/stop`, {
    measurement_id: mid, daq_id: DAQ,
    ts_end: isoLocal(), sample_count: SESSION_SECONDS,
  });
  console.log(`  stop ✔ (${SESSION_SECONDS} baris klaim)`);
}

function pub(client, topic, obj) {
  return new Promise((resolve, reject) =>
    client.publish(topic, JSON.stringify(obj), { qos: 1 }, (e) => (e ? reject(e) : resolve()))
  );
}

// ----------------------------- utama ---------------------------------------
async function main() {
  console.log(`publisher dummy v2 — broker ${BROKER_URL}, alat ${DAQ}, skema ${SCHEMA}`);
  const client = mqtt.connect(BROKER_URL, {
    clientId: `pub-dummy-${DAQ}-${Math.random().toString(16).slice(2, 8)}`,
    keepalive: 30,
    // Kredensial hanya dikirim kalau disediakan (broker produksi bergembok).
    ...(MQTT_USER ? { username: MQTT_USER, password: MQTT_PASS } : {}),
    // LWT (wasiat): kalau skrip mati mendadak, broker mengabarkan offline.
    will: {
      topic: `enose/${DAQ}/status`,
      payload: JSON.stringify({ device_id: DAQ, online: false, ts: isoLocal() }),
      qos: 1, retain: true,
    },
  });
  await new Promise((res, rej) => { client.on("connect", res); client.on("error", rej); });
  await client.publishAsync(
    `enose/${DAQ}/status`,
    JSON.stringify({ device_id: DAQ, online: true, fw_version: FW, ip: "127.0.0.1", uptime_s: 0, ts: isoLocal() }),
    { qos: 1, retain: true }
  );
  console.log("tersambung ✔ — status online (retained) terkirim");

  let done = 0;
  while (done < N_SESS) {
    await runSession(client, nextSessionNo());
    done++;
    if (ONLY_ONCE || done >= N_SESS) break;
    const gap = rand(GAP_MIN_S, GAP_MAX_S);
    console.log(`  tidur ${gap.toFixed(0)} dtk (jeda acak)…`);
    if (!HURRY) await sleep(gap * 1000);
  }

  await client.publishAsync(
    `enose/${DAQ}/status`,
    JSON.stringify({ device_id: DAQ, online: false, ts: isoLocal() }),
    { qos: 1, retain: true }
  );
  await client.endAsync();
  console.log("selesai — status offline terkirim, koneksi ditutup sopan.");
}

main().catch((e) => { console.error("gagal:", e.message); process.exit(1); });
