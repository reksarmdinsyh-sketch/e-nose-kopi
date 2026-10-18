//! models.rs — cermin resmi payload Kontrak v2 (docs/05, bagian 4).
//! Setiap struct = satu jenis pesan MQTT. serde mengisi field dari JSON;
//! field Option boleh absen dari payload (otomatis None).
//! Kalau kontrak berubah, file INI yang diubah — satu pintu.
//!
//! Perubahan v1 → v2:
//!   * kanal `session/*` menjadi `measurement/*` (handbook: satu "rekaman")
//!   * device bernama `DAQ01..DAQ05`; semua payload pakai kunci `device_id`/`daq_id`
//!   * kanal prediksi PINDAH dari telemetry ke topik khusus `inference`
//!   * samples: ADC ADS1115 16-bit SIGNED + opsional volt + bacaan DHT22

use serde::Deserialize;

/// Versi skema payload yang dipahami backend ini (Kontrak v2.1, docs/09).
/// Dipakai untuk memvalidasi pesan masuk: versi lebih baru → parse sebisanya
/// (forward-compat), versi absen → payload lawas v2.0 (tetap diterima).
pub const SCHEMA_VER: &str = "2.1";

/// `enose/{daq}/measurement/start` — membuka rekaman baru.
/// Yang WAJIB cuma 3: measurement_id, daq_id, ts_start. Sisanya metadata
/// induk §17.3 — boleh dikirim bertahap (NULL di DB kalau tidak dikirim).
#[derive(Debug, Deserialize)]
pub struct MeasurementStart {
    pub measurement_id: String,        // 'DAQ03_B02_C07_A04_M04'
    pub daq_id: String,                // 'DAQ03'
    pub batch_id: Option<String>,      // 'B02'
    pub group_no: Option<u8>,          // kelompok 1..18
    pub coffee_id: Option<String>,     // 'C07' (atau referensi 'R00')
    pub aliquot_id: Option<String>,    // 'A04'
    pub species: Option<String>,       // 'Arabica' / 'Robusta'
    pub bean_state: Option<String>,    // 'ground' / 'whole'
    pub mass_g: Option<f32>,           // aliquot 10 g
    pub room_t_c: Option<f32>,         // suhu ruang saat mulai
    pub room_rh_pct: Option<f32>,      // kelembapan ruang
    pub warmup_min: Option<u16>,
    pub heating_s: Option<u16>,        // default DB: 300
    pub duration_s: Option<u16>,       // default DB: 500
    pub fs_hz: Option<f32>,            // default DB: 1.0
    pub pga_fsr_v: Option<String>,     // '±4.096' / '4.096'
    pub divider_ratio: Option<String>, // '1/2'
    pub protocol_ver: Option<String>,
    pub operator: Option<String>,
    pub qc_flag: Option<String>,       // 'OK' (default) / 'SUSPECT' / 'REJECT'
    pub notes: Option<String>,
    pub fw_version: Option<String>,
    pub ts_start: String,              // ISO-8601 dengan offset, mis. '+07:00'
}

/// Bendera kualitas (Kontrak v2.1, modul Listing 7.1). Dikirim per pesan;
/// semua field opsional supaya payload v2.0 lawas tetap lolos parse.
#[derive(Debug, Deserialize, Clone, Copy)]
pub struct QualityFlags {
    pub warmed_up: Option<bool>,          // false → data "degraded"
    pub features_in_range: Option<bool>,  // false → di luar rentang data latih
}

/// `enose/{daq}/samples` — batch sampel mentah (1 Hz).
/// `env` dibaca DHT22 (≤0,5 Hz) dan berlaku untuk SEMUA baris di batch ini.
#[derive(Debug, Deserialize)]
pub struct SamplesBatch {
    pub measurement_id: String,
    #[allow(dead_code)] // disiapkan untuk cross-check anti device nyasar
    pub daq_id: Option<String>,
    #[allow(dead_code)] // deteksi paket hilang (T-16) — dicatat saat firmware jalan
    pub seq: Option<u32>,
    pub schema: Option<String>,            // v2.1: versi skema payload
    pub quality: Option<QualityFlags>,     // v2.1: bendera kualitas batch
    pub t0_s: f32,                    // detik batch pertama relatif ke mulai rekam
    #[allow(dead_code)]
    pub dt_s: Option<f32>,            // jarak antar baris (default kontrak 1 s)
    pub env: Option<EnvReading>,
    pub rows: Vec<SampleRow>,
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub struct EnvReading {
    pub temp_c: Option<f32>,
    pub rh_pct: Option<f32>,
    pub dht_age_s: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct SampleRow {
    pub t: f32,                 // offset dari t0_s → waktu dalam rekaman = t0_s + t
    pub s: [i16; 8],            // 8 kanal ADS1115 (SIGNED), URUTAN TERKUNCI
    pub v: Option<[f32; 8]>,    // volt; kalau kosong backend hitung dari raw+FSR
}

/// `enose/{daq}/measurement/stop`
#[derive(Debug, Deserialize)]
pub struct MeasurementStop {
    pub measurement_id: String,
    #[allow(dead_code)]
    pub daq_id: Option<String>,
    pub ts_end: String,
    pub sample_count: Option<u32>, // klaim pengirim; dibandingkan hitungan DB
}

/// `enose/{daq}/inference` — payload minimal §27.1 + anjuran §27.1 (kanan).
#[derive(Debug, Deserialize)]
pub struct Inference {
    pub device_id: String,
    pub prediction: String,          // 'Arabica' / 'Robusta'
    pub confidence: f32,
    pub coffee_id: Option<String>,
    pub temperature: Option<f32>,
    pub humidity: Option<f32>,
    pub inference_time_ms: Option<u32>,
    pub batch_id: Option<String>,
    pub aliquot_id: Option<String>,
    pub measurement_id: Option<String>,
    pub model_version: Option<String>,
    pub fw_version: Option<String>,
    pub seq: Option<u32>,
    pub schema: Option<String>,            // v2.1: versi skema payload
    pub quality: Option<QualityFlags>,     // v2.1: kualitas inferensi
    pub timestamp: String,           // ISO-8601
}

/// `enose/{daq}/telemetry` — ringan, periodik; T/RH & kesehatan alat.
/// (v1: tabel predictions ikut diisi dari sini. v2: prediksi pindah ke topik
/// `inference` — telemetry murni operasional.)
#[derive(Debug, Deserialize)]
pub struct Telemetry {
    pub device_id: String,
    pub timestamp: String,
    pub temp_c: Option<f32>,
    pub rh_pct: Option<f32>,
    pub fw_version: Option<String>,
    pub seq: Option<u32>,
    #[allow(dead_code)]
    pub uptime_s: Option<u64>,
}

/// `enose/{daq}/status` (retained, QoS 1) dan LWT `{"online":false}`.
#[derive(Debug, Deserialize)]
pub struct Status {
    pub device_id: String,
    pub online: bool,
    pub fw_version: Option<String>,
    pub ip: Option<String>,
    #[allow(dead_code)]
    pub uptime_s: Option<u64>,
    #[allow(dead_code)]
    pub ts: Option<String>,
}

// ---------------- B8 — OTA (docs/13) ----------------

/// Pesan `enose/<id>/ota/state` dari ALAT: laporan kemajuan/hasil akhir.
/// Field opsional mengikuti fase: progress hanya saat downloading,
/// error/fw_version saat terminal state.
#[derive(Debug, serde::Deserialize)]
pub struct OtaStateMsg {
    pub schema: Option<String>,
    pub state: String,
    pub progress_pct: Option<u8>,
    pub error: Option<String>,
    pub reason: Option<String>,
    pub fw_version: Option<String>,
}
