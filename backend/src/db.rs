//! db.rs — satu-satunya modul yang berbicara dengan MySQL.
//! Pola: satu struct `Db` membungkus connection pool, satu fungsi publik per
//! "aksi bisnis". Modul lain TIDAK menulis string SQL — semua SQL terpusat
//! di sini, mudah diaudit.
//!
//! Isi file ini dua rumpun besar:
//!   BAGIAN A (tulis, B3): handler pesan MQTT → INSERT/UPDATE.
//!   BAGIAN B (baca, B4b): query untuk REST API (JSON, CSV, dan bahan PDF).
//!
//! Catatan tipe: kolom DECIMAL di MySQL dibaca dengan CAST(... AS DOUBLE)
//! menjadi f64 — cara paling aman tanpa menambah dependensi.

use sqlx::mysql::MySqlPool;

use crate::models::*;

#[derive(Clone)]
pub struct Db {
    pool: MySqlPool,
}

impl Db {
    /// Pool malas untuk tes: konek sungguhan hanya saat query benar-benar
    /// dijalankan (jadi aman dipakai membangun objek tanpa server MySQL).
    #[cfg(test)]
    pub(crate) fn lazy_for_test(url: &str) -> Self {
        Self { pool: MySqlPool::connect_lazy(url).expect("url pool tes valid") }
    }
}

// =====================================================================
// Struct hasil bacaan (dipakai Bagian B; juga di-serialize jadi JSON)
// =====================================================================

/// Satu baris `measurements` lengkap — dipakai API list/detail, metadata.csv,
/// dan bahan laporan PDF.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct MeasurementRow {
    pub id: u32,
    pub name: String,
    pub daq_id: String,
    pub batch_id: Option<String>,
    pub group_no: Option<u8>,
    pub coffee_id: Option<String>,
    pub aliquot_id: Option<String>,
    pub species: Option<String>,
    pub bean_state: Option<String>,
    pub mass_g: Option<f64>,
    pub room_t_c: Option<f32>,
    pub room_rh_pct: Option<f32>,
    pub warmup_min: Option<u16>,
    pub heating_s: u16,
    pub duration_s: u16,
    pub fs_hz: f64,
    pub pga_fsr_v: Option<String>,
    pub divider_ratio: Option<String>,
    pub protocol_ver: Option<String>,
    pub operator: Option<String>,
    pub qc_flag: String,
    pub notes: Option<String>,
    pub started_at: chrono::NaiveDateTime,
    pub ended_at: Option<chrono::NaiveDateTime>,
    pub expected_count: Option<u32>,
    pub actual_count: u32,
    pub status: String,
    pub fw_version: Option<String>,
}

/// Satu baris `samples` dalam bentuk siap-ekspor CSV §17.4 (t_s.double).
/// Serialize ditambahkan di B6: endpoint JSON samples untuk grafik dashboard.
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct SampleCsvRow {
    pub t_s: f64,
    pub ts: Option<chrono::NaiveDateTime>,
    pub mq3_raw: i16,
    pub mq6_raw: i16,
    pub mq7_raw: i16,
    pub mq135_raw: i16,
    pub tgs2600_raw: i16,
    pub tgs2602_raw: i16,
    pub tgs2611_raw: i16,
    pub tgs2620_raw: i16,
    pub mq3_v: Option<f32>,
    pub mq6_v: Option<f32>,
    pub mq7_v: Option<f32>,
    pub mq135_v: Option<f32>,
    pub tgs2600_v: Option<f32>,
    pub tgs2602_v: Option<f32>,
    pub tgs2611_v: Option<f32>,
    pub tgs2620_v: Option<f32>,
    pub temp_c: Option<f32>,
    pub rh_pct: Option<f32>,
    pub dht_age_s: Option<f32>,
}

/// Baris `predictions` untuk API/PDF.
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct PredictionRow {
    pub ts: chrono::NaiveDateTime,
    pub device_id: String,
    pub measurement_name: Option<String>,
    pub coffee_id: Option<String>,
    pub prediction: String,
    pub confidence: f32,
    pub temperature: Option<f32>,
    pub humidity: Option<f32>,
    pub inference_time_ms: Option<u32>,
    pub model_version: Option<String>,
    // Kontrak v2.1: bendera kualitas (None = payload lawas v2.0).
    pub warmed_up: Option<bool>,
    pub features_in_range: Option<bool>,
}

/// Baris `devices` untuk API.
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct DeviceRow {
    pub id: String,
    pub fw_version: Option<String>,
    pub last_ip: Option<String>,
    pub is_online: bool,
    pub last_seen: Option<chrono::NaiveDateTime>,
}

/// Statistik satu kanal sensor untuk laporan PDF.
pub struct SensorStat {
    pub label: String,
    pub min: Option<f32>,
    pub avg: Option<f32>,
    pub max: Option<f32>,
}

// =====================================================================
// Helper bersama
// =====================================================================

/// Ubah string ISO-8601 payload menjadi nilai cocok-kolom DATETIME.
/// Kita simpan waktu lokal "naif" (WIB) — keputusan kontrak (docs/04 bagian 7).
fn parse_ts(iso: &str) -> anyhow::Result<chrono::NaiveDateTime> {
    Ok(chrono::DateTime::parse_from_rfc3339(iso)?.naive_local())
}

/// '±4.096' / '4.096' → 4.096. Tak dikenal/tidak dikirim → 4.096
/// (FSR paling umum dipakai ADS1115).
fn parse_fsr(s: &Option<String>) -> f32 {
    s.as_deref()
        .and_then(|v| v.trim_start_matches('±').trim().parse::<f32>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(4.096)
}

/// '1/2' → 2.0, '1/4' → 4.0; tak dikenal → 1.0.
fn parse_divider(s: &Option<String>) -> f32 {
    match s.as_deref().map(str::trim) {
        Some("1/2") => 2.0,
        Some("1/4") => 4.0,
        _ => 1.0,
    }
}

/// Rumus konversi ADS1115: volt = raw * FSR / 32768 * pengali_pembagi.
fn raw_to_volt(raw: i16, fsr_v: f32, divider_mult: f32) -> f32 {
    raw as f32 * fsr_v / 32768.0 * divider_mult
}

/// Daftar kolom measurements yang dikembalikan ke pemanggil (dipakai
/// berulang di beberapa SELECT — satu tempat definisinya).
const MEAS_COLS: &str = "id, name, daq_id, batch_id, group_no, coffee_id, aliquot_id,
       species, bean_state, CAST(mass_g AS DOUBLE) AS mass_g, room_t_c, room_rh_pct,
       warmup_min, heating_s, duration_s, CAST(fs_hz AS DOUBLE) AS fs_hz,
       pga_fsr_v, divider_ratio, protocol_ver, operator, qc_flag, notes,
       started_at, ended_at, expected_count, actual_count, status, fw_version";

impl Db {
    pub async fn connect(url: &str) -> anyhow::Result<Self> {
        let pool = MySqlPool::connect(url).await?;
        Ok(Self { pool })
    }

    // =================================================================
    // BAGIAN A — TULIS (dipakai mqtt_ingest.rs)
    // =================================================================

    /// UPSERT alat. Selalu membuat tabel `devices` tetap "hidup".
    pub async fn device_seen(
        &self,
        device: &str,
        fw: Option<&str>,
        online: bool,
    ) -> anyhow::Result<()> {
        self.device_seen_ip(device, fw, None, online).await
    }

    /// Versi lengkap dengan IP (dipakai handler `status`).
    pub async fn device_seen_ip(
        &self,
        device: &str,
        fw: Option<&str>,
        ip: Option<&str>,
        online: bool,
    ) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO devices (id, fw_version, last_ip, is_online, last_seen)
             VALUES (?, ?, ?, ?, NOW())
             ON DUPLICATE KEY UPDATE
               fw_version = COALESCE(VALUES(fw_version), fw_version),
               last_ip    = COALESCE(VALUES(last_ip), last_ip),
               is_online  = VALUES(is_online),
               last_seen  = NOW()",
        )
        .bind(device)
        .bind(fw)
        .bind(ip)
        .bind(online)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// measurement/start: buat baris rekaman baru (status 'active').
    pub async fn start_measurement(&self, m: &MeasurementStart) -> anyhow::Result<()> {
        self.device_seen(&m.daq_id, m.fw_version.as_deref(), true).await?;

        sqlx::query(
            "INSERT INTO measurements
               (name, daq_id, batch_id, group_no, coffee_id, aliquot_id,
                species, bean_state, mass_g, room_t_c, room_rh_pct, warmup_min,
                heating_s, duration_s, fs_hz, pga_fsr_v, divider_ratio,
                protocol_ver, operator, qc_flag, notes, started_at,
                status, fw_version)
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?, 'active', ?)",
        )
        .bind(&m.measurement_id)
        .bind(&m.daq_id)
        .bind(&m.batch_id)
        .bind(m.group_no)
        .bind(&m.coffee_id)
        .bind(&m.aliquot_id)
        .bind(&m.species)
        .bind(&m.bean_state)
        .bind(m.mass_g)
        .bind(m.room_t_c)
        .bind(m.room_rh_pct)
        .bind(m.warmup_min)
        .bind(m.heating_s.unwrap_or(300))   // §16 handbook
        .bind(m.duration_s.unwrap_or(500))  // §16 handbook
        .bind(m.fs_hz.unwrap_or(1.0))       // §16 handbook
        .bind(&m.pga_fsr_v)
        .bind(&m.divider_ratio)
        .bind(&m.protocol_ver)
        .bind(&m.operator)
        .bind(m.qc_flag.as_deref().unwrap_or("OK"))
        .bind(&m.notes)
        .bind(parse_ts(&m.ts_start)?)
        .bind(&m.fw_version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Cari id internal + info yang dibutuhkan samples.
    async fn measurement_lookup(
        &self,
        name: &str,
    ) -> anyhow::Result<
        Option<(u32, chrono::NaiveDateTime, Option<String>, Option<String>)>,
    > {
        let row = sqlx::query_as(
            "SELECT id, started_at, pga_fsr_v, divider_ratio
             FROM measurements WHERE name = ?",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// samples: INSERT IGNORE (anti duplikat, modal T-16/T-17) + hitung aktual.
    pub async fn insert_samples(&self, b: &SamplesBatch) -> anyhow::Result<usize> {
        let (mid, started, fsr, divider) = self
            .measurement_lookup(&b.measurement_id)
            .await?
            .ok_or_else(|| {
                anyhow::anyhow!("rekaman '{}' belum dibuka", b.measurement_id)
            })?;

        let fsr_v = parse_fsr(&fsr);
        let div_m = parse_divider(&divider);

        let mut n = 0u64;
        for row in &b.rows {
            let t_s = b.t0_s + row.t;
            let ts = started + chrono::Duration::milliseconds((t_s * 1000.0) as i64);

            let mut v = [0f32; 8];
            for (i, item) in v.iter_mut().enumerate() {
                *item = row
                    .v
                    .map(|vv| vv[i])
                    .unwrap_or_else(|| raw_to_volt(row.s[i], fsr_v, div_m));
            }

            let s = &row.s;
            let env = b.env.unwrap_or(EnvReading {
                temp_c: None,
                rh_pct: None,
                dht_age_s: None,
            });

            // v2.1: bendera kualitas batch berlaku untuk semua barisnya.
            let (warm, in_range) = match b.quality {
                Some(q) => (q.warmed_up, q.features_in_range),
                None => (None, None),
            };

            let res = sqlx::query(
                "INSERT IGNORE INTO samples
                   (measurement_id, t_s, ts,
                    mq3_raw, mq6_raw, mq7_raw, mq135_raw,
                    tgs2600_raw, tgs2602_raw, tgs2611_raw, tgs2620_raw,
                    mq3_v, mq6_v, mq7_v, mq135_v,
                    tgs2600_v, tgs2602_v, tgs2611_v, tgs2620_v,
                    temp_c, rh_pct, dht_age_s, warmed_up, features_in_range)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            )
            .bind(mid)
            .bind(t_s)
            .bind(ts)
            .bind(s[0]).bind(s[1]).bind(s[2]).bind(s[3])
            .bind(s[4]).bind(s[5]).bind(s[6]).bind(s[7])
            .bind(v[0]).bind(v[1]).bind(v[2]).bind(v[3])
            .bind(v[4]).bind(v[5]).bind(v[6]).bind(v[7])
            .bind(env.temp_c)
            .bind(env.rh_pct)
            .bind(env.dht_age_s)
            .bind(warm)
            .bind(in_range)
            .execute(&self.pool)
            .await?;
            n += res.rows_affected();
        }

        sqlx::query(
            "UPDATE measurements SET actual_count = actual_count + ? WHERE id = ?",
        )
        .bind(n as u32)
        .bind(mid)
        .execute(&self.pool)
        .await?;
        Ok(n as usize)
    }

    /// measurement/stop: tutup rekaman; bandingkan klaim vs hitungan nyata.
    pub async fn stop_measurement(&self, m: &MeasurementStop) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE measurements
             SET ended_at = ?, expected_count = ?, status = 'done'
             WHERE name = ?",
        )
        .bind(parse_ts(&m.ts_end)?)
        .bind(m.sample_count)
        .bind(&m.measurement_id)
        .execute(&self.pool)
        .await?;

        if let Ok(Some((exp, act))) = sqlx::query_as::<_, (Option<u32>, u32)>(
            "SELECT expected_count, actual_count FROM measurements WHERE name = ?",
        )
        .bind(&m.measurement_id)
        .fetch_optional(&self.pool)
        .await
        {
            if let Some(exp) = exp {
                if exp != act {
                    log::warn!(
                        "rekaman '{}' jumlah ganjil: pengirim klaim {exp}, DB menghitung {act}",
                        m.measurement_id
                    );
                }
            }
        }
        Ok(())
    }

    /// inference: satu baris per prediksi on-device.
    /// v2.1: INSERT IGNORE + UNIQUE(device, rekaman, seq) → pesan yang sama
    /// terkirim dua kali (QoS 1 = at-least-once!) terserap diam-diam.
    /// Nilai balik: true = baris baru tersimpan, false = duplikat, diabaikan.
    pub async fn record_inference(&self, m: &Inference) -> anyhow::Result<bool> {
        self.device_seen(&m.device_id, m.fw_version.as_deref(), true).await?;

        let (warm, in_range) = match m.quality {
            Some(q) => (q.warmed_up, q.features_in_range),
            None => (None, None),
        };

        let res = sqlx::query(
            "INSERT IGNORE INTO predictions
               (device_id, measurement_name, ts, coffee_id, batch_id, aliquot_id,
                prediction, confidence, temperature, humidity,
                inference_time_ms, model_version, fw_version, seq,
                schema_ver, warmed_up, features_in_range)
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(&m.device_id)
        .bind(&m.measurement_id)
        .bind(parse_ts(&m.timestamp)?)
        .bind(&m.coffee_id)
        .bind(&m.batch_id)
        .bind(&m.aliquot_id)
        .bind(&m.prediction)
        .bind(m.confidence)
        .bind(m.temperature)
        .bind(m.humidity)
        .bind(m.inference_time_ms)
        .bind(&m.model_version)
        .bind(&m.fw_version)
        .bind(m.seq)
        .bind(&m.schema)
        .bind(warm)
        .bind(in_range)
        .execute(&self.pool)
        .await?;
        Ok(res.rows_affected() > 0)
    }

    /// telemetry: segarkan status alat + simpan satu baris ringan.
    pub async fn record_telemetry(&self, m: &Telemetry) -> anyhow::Result<()> {
        self.device_seen(&m.device_id, m.fw_version.as_deref(), true).await?;

        sqlx::query(
            "INSERT INTO telemetry (device_id, ts, temp_c, rh_pct, fw_version, seq)
             VALUES (?,?,?,?,?,?)",
        )
        .bind(&m.device_id)
        .bind(parse_ts(&m.timestamp)?)
        .bind(m.temp_c)
        .bind(m.rh_pct)
        .bind(&m.fw_version)
        .bind(m.seq)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // =================================================================
    // BAGIAN B — BACA (dipakai api.rs / report.rs)
    // =================================================================

    /// GET /api/measurements — filter opsional per daq/coffee/batch/qc.
    /// Query dibangun dinamis: kondisi hanya ditambah bila filternya ada.
    pub async fn list_measurements(
        &self,
        daq: Option<&str>,
        coffee: Option<&str>,
        batch: Option<&str>,
        qc: Option<&str>,
        limit: u32,
    ) -> anyhow::Result<Vec<MeasurementRow>> {
        let mut sql = format!(
            "SELECT {MEAS_COLS} FROM measurements WHERE 1=1"
        );
        if daq.is_some() { sql.push_str(" AND daq_id = ?"); }
        if coffee.is_some() { sql.push_str(" AND coffee_id = ?"); }
        if batch.is_some() { sql.push_str(" AND batch_id = ?"); }
        if qc.is_some() { sql.push_str(" AND qc_flag = ?"); }
        sql.push_str(" ORDER BY started_at DESC LIMIT ?");

        let mut q = sqlx::query_as::<_, MeasurementRow>(&sql);
        if let Some(v) = daq { q = q.bind(v); }
        if let Some(v) = coffee { q = q.bind(v); }
        if let Some(v) = batch { q = q.bind(v); }
        if let Some(v) = qc { q = q.bind(v); }
        q = q.bind(limit.min(500));
        Ok(q.fetch_all(&self.pool).await?)
    }

    /// Detail satu rekaman berdasar nama kanoniknya (NULL kalau tidak ada).
    pub async fn get_measurement(
        &self,
        name: &str,
    ) -> anyhow::Result<Option<MeasurementRow>> {
        let row = sqlx::query_as::<_, MeasurementRow>(&format!(
            "SELECT {MEAS_COLS} FROM measurements WHERE name = ?"
        ))
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Semua baris samples satu rekaman, urut waktu — bahan CSV §17.4.
    pub async fn samples_for_export(
        &self,
        measurement_name: &str,
    ) -> anyhow::Result<Vec<SampleCsvRow>> {
        let rows = sqlx::query_as::<_, SampleCsvRow>(
            "SELECT CAST(s.t_s AS DOUBLE) AS t_s, s.ts,
                    s.mq3_raw, s.mq6_raw, s.mq7_raw, s.mq135_raw,
                    s.tgs2600_raw, s.tgs2602_raw, s.tgs2611_raw, s.tgs2620_raw,
                    s.mq3_v, s.mq6_v, s.mq7_v, s.mq135_v,
                    s.tgs2600_v, s.tgs2602_v, s.tgs2611_v, s.tgs2620_v,
                    s.temp_c, s.rh_pct, s.dht_age_s
             FROM samples s
             JOIN measurements m ON m.id = s.measurement_id
             WHERE m.name = ?
             ORDER BY s.t_s",
        )
        .bind(measurement_name)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Statistik min/rata/maks per kanal volt — isi tabel di PDF.
    pub async fn sensor_stats(&self, measurement_id: u32) -> anyhow::Result<Vec<SensorStat>> {
        // Nama kolom dari SINI (konstanta), bukan input pengguna → aman.
        const CH: [(&str, &str); 8] = [
            ("mq3_v", "MQ-3"), ("mq6_v", "MQ-6"), ("mq7_v", "MQ-7"),
            ("mq135_v", "MQ-135"), ("tgs2600_v", "TGS2600"), ("tgs2602_v", "TGS2602"),
            ("tgs2611_v", "TGS2611"), ("tgs2620_v", "TGS2620"),
        ];
        let mut out = Vec::new();
        for (col, label) in CH {
            let (min, avg, max): (Option<f32>, Option<f32>, Option<f32>) =
                sqlx::query_as(&format!(
                    "SELECT MIN({col}), AVG({col}), MAX({col})
                     FROM samples WHERE measurement_id = ?"
                ))
                .bind(measurement_id)
                .fetch_one(&self.pool)
                .await?;
            out.push(SensorStat { label: label.to_string(), min, avg, max });
        }
        Ok(out)
    }

    /// Prediksi milik satu rekaman (untuk PDF).
    pub async fn predictions_of(
        &self,
        measurement_name: &str,
    ) -> anyhow::Result<Vec<PredictionRow>> {
        let rows = sqlx::query_as::<_, PredictionRow>(
            "SELECT ts, device_id, measurement_name, coffee_id, prediction, confidence,
                    temperature, humidity, inference_time_ms, model_version,
                    warmed_up, features_in_range
             FROM predictions WHERE measurement_name = ? ORDER BY ts",
        )
        .bind(measurement_name)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// GET /api/predictions — filter opsional per device.
    pub async fn list_predictions(
        &self,
        device: Option<&str>,
        limit: u32,
    ) -> anyhow::Result<Vec<PredictionRow>> {
        let mut sql = String::from(
            "SELECT ts, device_id, measurement_name, coffee_id, prediction, confidence,
                    temperature, humidity, inference_time_ms, model_version,
                    warmed_up, features_in_range
             FROM predictions WHERE 1=1",
        );
        if device.is_some() { sql.push_str(" AND device_id = ?"); }
        sql.push_str(" ORDER BY ts DESC LIMIT ?");
        let mut q = sqlx::query_as::<_, PredictionRow>(&sql);
        if let Some(v) = device { q = q.bind(v); }
        q = q.bind(limit.min(500));
        Ok(q.fetch_all(&self.pool).await?)
    }

    /// GET /api/devices.
    pub async fn list_devices(&self) -> anyhow::Result<Vec<DeviceRow>> {
        let rows = sqlx::query_as::<_, DeviceRow>(
            "SELECT id, fw_version, last_ip, is_online, last_seen
             FROM devices ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    // =========================== B8 — OTA ===========================

    /// Simpan metadata paket firmware yang baru diunggah. Berkas .bin-nya
    /// sendiri disimpan di OTA_DIR oleh api.rs; di sini hanya katalognya.
    pub async fn ota_insert_package(
        &self,
        fw_title: &str,
        fw_version: &str,
        notes: Option<&str>,
        size_bytes: i64,
        crc32: &str,
        sha256: &str,
        file_name: &str,
    ) -> anyhow::Result<i64> {
        let res = sqlx::query(
            "INSERT INTO ota_packages
                (fw_title, fw_version, notes, size_bytes, crc32, sha256, file_name)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(fw_title)
        .bind(fw_version)
        .bind(notes)
        .bind(size_bytes)
        .bind(crc32)
        .bind(sha256)
        .bind(file_name)
        .execute(&self.pool)
        .await?;
        Ok(res.last_insert_id() as i64)
    }

    pub async fn ota_list_packages(&self) -> anyhow::Result<Vec<OtaPackageRow>> {
        Ok(sqlx::query_as::<_, OtaPackageRow>(
            "SELECT id, fw_title, fw_version, notes, size_bytes, crc32, sha256,
                    file_name, uploaded_at
             FROM ota_packages ORDER BY uploaded_at DESC",
        )
        .fetch_all(&self.pool)
        .await?)
    }

    pub async fn ota_get_package(&self, id: i64) -> anyhow::Result<Option<OtaPackageRow>> {
        Ok(sqlx::query_as::<_, OtaPackageRow>(
            "SELECT id, fw_title, fw_version, notes, size_bytes, crc32, sha256,
                    file_name, uploaded_at
             FROM ota_packages WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    /// Assign paket ke alat: UPSERT — satu penugasan aktif per alat, status
    /// direset ke 'pending' agar riwayat lalu tidak mencampuri siklus baru.
    pub async fn ota_assign(&self, device_id: &str, package_id: i64) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO ota_assignments (device_id, package_id, state, progress_pct)
             VALUES (?, ?, 'pending', 0)
             ON DUPLICATE KEY UPDATE
                package_id = VALUES(package_id),
                state = 'pending', progress_pct = 0, state_detail = NULL,
                assigned_at = CURRENT_TIMESTAMP",
        )
        .bind(device_id)
        .bind(package_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// GET /api/ota/status — gabung assignment + metadata paket + versi alat
    /// yang terekam di tabel devices (via payloads status).
    pub async fn ota_list_status(&self) -> anyhow::Result<Vec<OtaStatusRow>> {
        Ok(sqlx::query_as::<_, OtaStatusRow>(
            "SELECT a.device_id, a.package_id, p.fw_title, p.fw_version,
                    a.state, a.progress_pct, a.state_detail, a.assigned_at, a.updated_at,
                    (SELECT d.fw_version FROM devices d WHERE d.id = a.device_id) AS current_fw
             FROM ota_assignments a
             JOIN ota_packages p ON p.id = a.package_id
             ORDER BY a.device_id",
        )
        .fetch_all(&self.pool)
        .await?)
    }

    /// Update status dari topik `enose/<id>/ota/state` (dipanggil mqtt_ingest).
    /// Mengembalikan false kalau alatnya tidak punya assignment aktif.
    pub async fn ota_update_state(
        &self,
        device_id: &str,
        state: &str,
        progress_pct: u8,
        detail: Option<&str>,
    ) -> anyhow::Result<bool> {
        let r = sqlx::query(
            "UPDATE ota_assignments
             SET state = ?, progress_pct = ?, state_detail = ?
             WHERE device_id = ?",
        )
        .bind(state)
        .bind(progress_pct)
        .bind(detail)
        .bind(device_id)
        .execute(&self.pool)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Saat ota/state success: catat versi firmware baru di kartu identitas alat.
    pub async fn ota_mark_fw(&self, device_id: &str, fw_version: &str) -> anyhow::Result<()> {
        sqlx::query("UPDATE devices SET fw_version = ? WHERE id = ?")
            .bind(fw_version)
            .bind(device_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

/// Baris `ota_packages` untuk API.
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct OtaPackageRow {
    pub id: i64,
    pub fw_title: String,
    pub fw_version: String,
    pub notes: Option<String>,
    pub size_bytes: i64,
    pub crc32: String,
    pub sha256: String,
    pub file_name: String,
    pub uploaded_at: chrono::NaiveDateTime,
}

/// Baris gabungan assignment+paket+devices untuk GET /api/ota/status.
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct OtaStatusRow {
    pub device_id: String,
    pub package_id: i64,
    pub fw_title: String,
    pub fw_version: String,
    pub state: String,
    pub progress_pct: i8,
    pub state_detail: Option<String>,
    pub assigned_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
    pub current_fw: Option<String>,
}

// =========================== B9 — Verifikasi Sesi ===========================

/// Baris katalog coffees (dropdown koreksi).
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct CoffeeRow {
    pub id: String,
    pub species: String,
    pub name: Option<String>,
}

/// Tebakan dominan model untuk SATU sesi (agregasi suara per label).
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct DominantRow {
    pub label: String,
    pub n: i64,           // COUNT(*) → BIGINT signed
    pub avg_conf: f64,    // pakai CAST(AVG(confidence) AS DOUBLE) — kolom FLOAT murni dipetakan sqlx ke f32; CAST menjaga angka tetap rapi
}

/// Baris stempel session_verifications.
#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct VerificationRow {
    pub measurement_name: String,
    pub pred_label: Option<String>,
    pub pred_conf: Option<f64>,
    pub pred_rows: u32,   // INT UNSIGNED → u32 (pelajaran B8: i64 tabrakan dengan UNSIGNED!)
    pub true_coffee_id: String,
    pub true_species: String,
    pub verdict: String,
    pub verified_by: String,
    pub verified_at: chrono::NaiveDateTime,
    pub notes: Option<String>,
}

impl Db {
    /// GET /api/coffees — katalog 18 sampel untuk dropdown koreksi.
    pub async fn list_coffees(&self) -> anyhow::Result<Vec<CoffeeRow>> {
        Ok(sqlx::query_as::<_, CoffeeRow>(
            "SELECT id, species, name FROM coffees ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await?)
    }

    /// Tebakan dominan model dalam satu sesi: label bersuara terbanyak;
    /// seri → confidence rata-rata terbesar yang menang.
    pub async fn dominant_prediction(
        &self,
        measurement_name: &str,
    ) -> anyhow::Result<Option<DominantRow>> {
        let row = sqlx::query_as::<_, DominantRow>(
            "SELECT prediction AS label, COUNT(*) AS n,
                    CAST(AVG(confidence) AS DOUBLE) AS avg_conf
             FROM predictions WHERE measurement_name = ?
             GROUP BY prediction
             ORDER BY n DESC, avg_conf DESC
             LIMIT 1",
        )
        .bind(measurement_name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Baca stempel sesi (None = belum pernah diverifikasi).
    pub async fn get_verification(
        &self,
        measurement_name: &str,
    ) -> anyhow::Result<Option<VerificationRow>> {
        let row = sqlx::query_as::<_, VerificationRow>(
            "SELECT measurement_name, pred_label,
                    CAST(pred_conf AS DOUBLE) AS pred_conf, pred_rows,
                    true_coffee_id, true_species, verdict,
                    verified_by, verified_at, notes
             FROM session_verifications WHERE measurement_name = ?",
        )
        .bind(measurement_name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Pasang stempel Verified (UPSERT — satu stempel satu sesi; verifikasi
    /// ulang MENIMPA, bukan menumpuk).
    ///
    /// Kontrak kejujuran B9: verdict DIHITUNG di sini dari dua sumber resmi —
    /// tebakan dominan model (diambil dari tabel predictions) vs spesies kopi
    /// sebenarnya (dari katalog coffees). UI hanya memicu, tak pernah memberi
    /// angka — jadi skor akurasi tidak bisa digoreng jempol. 🙅
    /// Sesi yang belum punya prediksi sama sekali tetap bisa distempel
    /// (verdict mismatch — alat memang belum menjawab apa-apa).
    pub async fn set_verification(
        &self,
        measurement_name: &str,
        true_coffee_id: &str,
        notes: Option<&str>,
    ) -> anyhow::Result<VerificationRow> {
        // 1) kopi sebenarnya harus ADA di katalog (pagar B9)
        let coffee: Option<(String,)> =
            sqlx::query_as("SELECT species FROM coffees WHERE id = ?")
                .bind(true_coffee_id)
                .fetch_optional(&self.pool)
                .await?;
        let Some((species,)) = coffee else {
            anyhow::bail!("KOPI_TIDAK_ADA:{true_coffee_id}");
        };

        // 2) potret tebakan dominan model SEKALI (riwayatnya jujur selamanya)
        let dom = self.dominant_prediction(measurement_name).await?;
        let (pred_label, pred_conf, pred_rows) = match &dom {
            Some(d) => (Some(d.label.clone()), Some(d.avg_conf), d.n.max(0) as u32),
            None => (None, None, 0),
        };

        // 3) verdict: bandingkan tebakan dominan vs species kebenaran
        let verdict = match (&pred_label, species.as_str()) {
            (Some(p), s) if p.eq_ignore_ascii_case(s) => "match",
            _ => "mismatch",
        };

        // 4) UPSERT stempelnya — aman dipencet berkali-kali
        sqlx::query(
            "INSERT INTO session_verifications
             (measurement_name, pred_label, pred_conf, pred_rows,
              true_coffee_id, true_species, verdict, notes)
             VALUES (?,?,?,?,?,?,?,?)
             ON DUPLICATE KEY UPDATE
               pred_label=VALUES(pred_label), pred_conf=VALUES(pred_conf),
               pred_rows=VALUES(pred_rows), true_coffee_id=VALUES(true_coffee_id),
               true_species=VALUES(true_species), verdict=VALUES(verdict),
               notes=VALUES(notes), verified_at=CURRENT_TIMESTAMP",
        )
        .bind(measurement_name)
        .bind(&pred_label)
        .bind(pred_conf)
        .bind(pred_rows)
        .bind(true_coffee_id)
        .bind(&species)
        .bind(verdict)
        .bind(notes)
        .execute(&self.pool)
        .await?;

        // 5) kembalikan stempel yang baru dipasang (untuk UI)
        Ok(self
            .get_verification(measurement_name)
            .await?
            .expect("verifikasi baru saja ditulis"))
    }

    /// GET /api/accuracy — skor agregat "x sesi match dari y (z%)" +
    /// rincian per spesies + daftar nama sesi yang sudah distempel (untuk
    /// lencana kecil di tabel Library).
    pub async fn accuracy(&self) -> anyhow::Result<serde_json::Value> {
        let (total, matched): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*), COALESCE(SUM(verdict='match'),0) FROM session_verifications",
        )
        .fetch_one(&self.pool)
        .await?;
        let by_species: Vec<(String, i64, i64)> = sqlx::query_as(
            "SELECT true_species, COUNT(*), COALESCE(SUM(verdict='match'),0)
             FROM session_verifications GROUP BY true_species ORDER BY true_species",
        )
        .fetch_all(&self.pool)
        .await?;
        let names: Vec<(String,)> = sqlx::query_as(
            "SELECT measurement_name FROM session_verifications ORDER BY verified_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        let pct = if total > 0 { matched as f64 / total as f64 * 100.0 } else { 0.0 };
        Ok(serde_json::json!({
            "match": matched,
            "total": total,
            "pct": (pct * 10.0).round() / 10.0,
            "by_species": by_species.into_iter().map(|(s, t, m)| serde_json::json!({
                "species": s, "total": t, "match": m,
            })).collect::<Vec<_>>(),
            "names": names.into_iter().map(|(n,)| n).collect::<Vec<_>>(),
        }))
    }
}
