//! api.rs — REST API backend: "kantor bea cukai" proyek.
//! Kalau mqtt_ingest adalah pintu MASUK data, modul ini pintu KELUARNYA:
//! dashboard, Kelas A, Edge Impulse, dan laporan mengambil data lewat sini.
//!
//! Konsep: API = daftar "meja layanan" (endpoint). Klien menyebut alamat meja
//! (URL) dengan metode GET; modul ini menyiapkan jawaban (JSON, CSV, atau PDF).
//!
//! Daftar endpoint (ringkas; rinci di docs/07):
//!   GET /api/health                        → cek hidup ("ok")
//!   GET /api/devices                       → JSON daftar alat
//!   GET /api/measurements[?daq&coffee&batch&qc&limit]
//!                                          → JSON daftar rekaman
//!   GET /api/measurements/{name}           → JSON detail satu rekaman
//!   GET /api/measurements/{name}.csv       → CSV mentah format §17.4 (22 kolom)
//!   GET /api/measurements/{name}/report.pdf→ laporan PDF per rekaman
//!   GET /api/report/metadata.csv           → metadata induk §17.3 SEMUA rekaman
//!   GET /api/predictions[?device&limit]    → JSON riwayat prediksi

use axum::{
    extract::{DefaultBodyLimit, Multipart, Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

use crate::db::{Db, MeasurementRow, SampleCsvRow};
use crate::ota::OtaHandle;

/// Negara bersama seluruh handler: DB + klien publish OTA (B8).
#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub ota: OtaHandle,
}

/// Nyalakan web server. Dipanggil dari main.rs berdampingan dengan mqtt_ingest.
/// Bangun tabel rute (dipisah dari serve() agar template rute bisa diuji
/// tanpa server hidup — pelajaran B8: rute ilegal panic saat RUNTIME, bukan
/// saat kompilasi).
fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/devices", get(devices))
        .route("/api/measurements", get(measurements))
        // Satu jalur untuk dua jenis permintaan: {name} JSON vs {name}.csv —
        // dipilah di handler dari akhirannya.
        .route("/api/measurements/{file}", get(measurement_one))
        .route("/api/measurements/{name}/samples", get(measurement_samples))
        .route("/api/measurements/{name}/report.pdf", get(report_pdf))
        .route("/api/report/metadata.csv", get(metadata_csv))
        .route("/api/predictions", get(predictions))
        // --- B8-OTA (docs/13 §3) ---
        .route("/api/ota/packages", post(ota_upload).get(ota_package_list))
        .route("/api/ota/assign", post(ota_assign))
        .route("/api/ota/status", get(ota_status))
        .route("/ota/pkg/{file}", get(ota_download))
        // --- B9: verifikasi sesi + skor akurasi (docs/...) ---
        .route("/api/coffees", get(coffees_list))
        .route("/api/verify/{measurement_name}", get(verify_get).post(verify_post))
        .route("/api/accuracy", get(accuracy))
        // Firmware ±600 KB; batas tubuh default axum (2 MB) dicukupkan,
        // longgarkan ke 32 MB untuk jaga-jaga firmware gendut.
        .layer(DefaultBodyLimit::max(32 * 1024 * 1024))
        // CORS permissive: mengizinkan dashboard (B6, domain/port lain) mengambil
        // data dari browser. Aman untuk API baca-saja tahap kampus.
        .layer(CorsLayer::permissive())
        .with_state(state)
        // B7 (produksi): SEMUA jalur di luar /api/* diserahkan ke file statis
        // hasil `npm run build` dashboard (folder STATIC_DIR, default
        // "dashboard-dist" di samping binary). Jalur tak dikenal → index.html
        // (SPA: react-router yang mengurus halaman /library dsb. di browser).
        .fallback_service({
            let www = std::env::var("STATIC_DIR").unwrap_or_else(|_| "dashboard-dist".into());
            let index = format!("{www}/index.html");
            log::info!("file statis dashboard dilayani dari ./{www} ✔");
            ServeDir::new(www).not_found_service(ServeFile::new(index))
        })
}

pub async fn serve(addr: String, db: Db, ota: OtaHandle) -> anyhow::Result<()> {
    let app = build_router(AppState { db, ota });
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    log::info!("REST API mendengarkan di http://{addr} ✔");
    axum::serve(listener, app).await?;
    Ok(())
}

/// Bungkus error anyhow menjadi respons HTTP 500 yang sopan.
/// (Kegagalan DB tidak boleh membunuh server — sama seperti prinsip MQTT.)
fn ie(e: anyhow::Error) -> (StatusCode, String) {
    log::warn!("API gagal: {e:#}");
    (StatusCode::INTERNAL_SERVER_ERROR, format!("kesalahan server: {e:#}"))
}

fn not_found(apa: &str) -> (StatusCode, String) {
    (StatusCode::NOT_FOUND, format!("{apa} tidak ditemukan"))
}

// --- Handlers -------------------------------------------------------

async fn health() -> Response {
    Json(serde_json::json!({
        "status": "ok",
        "service": "enose-backend",
    }))
    .into_response()
}

async fn devices(State(st): State<AppState>) -> Result<Response, (StatusCode, String)> {
    let db = &st.db;
    Ok(Json(db.list_devices().await.map_err(ie)?).into_response())
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    daq: Option<String>,
    coffee: Option<String>,
    batch: Option<String>,
    qc: Option<String>,
    limit: Option<u32>,
    device: Option<String>, // dipakai handler predictions
}

async fn measurements(
    State(st): State<AppState>,
    Query(p): Query<ListParams>,
) -> Result<Response, (StatusCode, String)> {
    let db = &st.db;
    let rows = db
        .list_measurements(
            p.daq.as_deref(),
            p.coffee.as_deref(),
            p.batch.as_deref(),
            p.qc.as_deref(),
            p.limit.unwrap_or(50),
        )
        .await
        .map_err(ie)?;
    Ok(Json(rows).into_response())
}

/// /api/measurements/{file} — nama biasa → JSON detail; nama + ".csv" → export.
async fn measurement_one(
    State(st): State<AppState>,
    Path(file): Path<String>,
) -> Result<Response, (StatusCode, String)> {
    let db = &st.db;
    if let Some(name) = file.strip_suffix(".csv") {
        let rows = db.samples_for_export(name).await.map_err(ie)?;
        if rows.is_empty() {
            return Err(not_found("rekaman (atau samples-nya)"));
        }
        let body = measurement_csv_body(&rows);
        Ok(csv_response(body, &format!("{name}.csv")))
    } else {
        let row = db.get_measurement(&file).await.map_err(ie)?;
        match row {
            Some(r) => Ok(Json(r).into_response()),
            None => Err(not_found("rekaman")),
        }
    }
}

/// /api/measurements/{name}/samples — deret sensor sebagai JSON (B6).
/// Kembaran dari varian .csv; yang ini bahan grafik di dashboard.
async fn measurement_samples(
    State(st): State<AppState>,
    Path(name): Path<String>,
) -> Result<Response, (StatusCode, String)> {
    let db = &st.db;
    let rows = db.samples_for_export(&name).await.map_err(ie)?;
    if rows.is_empty() {
        return Err(not_found("samples rekaman"));
    }
    Ok(Json(rows).into_response())
}

async fn report_pdf(
    State(st): State<AppState>,
    Path(name): Path<String>,
) -> Result<Response, (StatusCode, String)> {
    let db = &st.db;
    let m = db.get_measurement(&name).await.map_err(ie)?;
    let Some(m) = m else { return Err(not_found("rekaman")); };
    let stats = db.sensor_stats(m.id).await.map_err(ie)?;
    let preds = db.predictions_of(&name).await.map_err(ie)?;
    let bytes = crate::report::build_pdf(&m, &stats, &preds).map_err(ie)?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}-laporan.pdf\""),
            ),
        ],
        bytes,
    )
        .into_response())
}

async fn metadata_csv(State(st): State<AppState>) -> Result<Response, (StatusCode, String)> {
    let db = &st.db;
    let rows = db
        .list_measurements(None, None, None, None, 500)
        .await
        .map_err(ie)?;
    let body = metadata_csv_body(&rows);
    Ok(csv_response(body, "measurement_metadata.csv"))
}

async fn predictions(
    State(st): State<AppState>,
    Query(p): Query<ListParams>,
) -> Result<Response, (StatusCode, String)> {
    let db = &st.db;
    let rows = db
        .list_predictions(p.device.as_deref(), p.limit.unwrap_or(100))
        .await
        .map_err(ie)?;
    Ok(Json(rows).into_response())
}

// --- Uji format (tanpa database): cargo test ---------------------------
//
// Dua jaminan yang dijaga test ini:
//  1) header CSV mentah PERSIS 22 kolom §17.4 handbook (satu huruf pun beda
//     → ujian dataset Kelas A bisa gagal impor);
//  2) escaping CSV (field berkoma harus terbungkus kutip).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_csv_persis_s17_4() {
        let body = measurement_csv_body(&[]);
        assert_eq!(
            body.trim(),
            "t_s,timestamp,mq3_raw,mq6_raw,mq7_raw,mq135_raw,tgs2600_raw,tgs2602_raw,tgs2611_raw,tgs2620_raw,mq3_v,mq6_v,mq7_v,mq135_v,tgs2600_v,tgs2602_v,tgs2611_v,tgs2620_v,temp_c,rh_pct,dht_age_s"
        );
    }

    #[test]
    fn satu_baris_22_sel() {
        let baris = measurement_csv_body(&[SampleCsvRow {
            t_s: 1.0,
            ts: None,
            mq3_raw: 120, mq6_raw: 33, mq7_raw: -5, mq135_raw: 2048,
            tgs2600_raw: 1877, tgs2602_raw: 2999, tgs2611_raw: 65, tgs2620_raw: 11,
            mq3_v: Some(0.03), mq6_v: None, mq7_v: None, mq135_v: None,
            tgs2600_v: None, tgs2602_v: None, tgs2611_v: None, tgs2620_v: None,
            temp_c: Some(29.6), rh_pct: Some(66.1), dht_age_s: Some(0.5),
        }]);
        let data_line = baris.lines().nth(1).unwrap();
        // 21 sel = 2 waktu + 8 raw + 8 volt + 3 lingkungan (persis header §17.4)
        assert_eq!(data_line.split(',').count(), 21);
        assert!(data_line.starts_with("1.000,,"));
        assert!(data_line.contains("0.0300"));
    }

    #[test]
    fn koma_dalam_field_dibungkus() {
        assert_eq!(cell("ada, koma"), "\"ada, koma\"");
        assert_eq!(cell("polos"), "polos");
    }
}

// --- Pembantu CSV -----------------------------------------------------

/// Satukan header + nama file menjadi respons unduhan yang benar.
fn csv_response(body: String, filename: &str) -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        body,
    )
        .into_response()
}

/// Escaping standar CSV: bungkus dengan "…" bila ada koma/kutip/baris baru.
fn cell(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn optf(v: &Option<f32>, prec: usize) -> String {
    v.map(|x| format!("{x:.prec$}")).unwrap_or_default()
}

/// CSV mentah §17.4 — header 21 kolom HARUS persis seperti ini.
fn measurement_csv_body(rows: &[SampleCsvRow]) -> String {
    let mut out = String::from(
        "t_s,timestamp,mq3_raw,mq6_raw,mq7_raw,mq135_raw,tgs2600_raw,tgs2602_raw,tgs2611_raw,tgs2620_raw,mq3_v,mq6_v,mq7_v,mq135_v,tgs2600_v,tgs2602_v,tgs2611_v,tgs2620_v,temp_c,rh_pct,dht_age_s\n",
    );
    for r in rows {
        let ts = r
            .ts
            .map(|t| t.format("%Y-%m-%dT%H:%M:%S%.3f+07:00").to_string())
            .unwrap_or_default();
        let raw = [
            r.mq3_raw, r.mq6_raw, r.mq7_raw, r.mq135_raw,
            r.tgs2600_raw, r.tgs2602_raw, r.tgs2611_raw, r.tgs2620_raw,
        ];
        let volt = [
            optf(&r.mq3_v, 4), optf(&r.mq6_v, 4), optf(&r.mq7_v, 4), optf(&r.mq135_v, 4),
            optf(&r.tgs2600_v, 4), optf(&r.tgs2602_v, 4), optf(&r.tgs2611_v, 4),
            optf(&r.tgs2620_v, 4),
        ];
        let baris: Vec<String> = std::iter::empty()
            .chain([format!("{:.3}", r.t_s), ts])
            .chain(raw.map(|x| x.to_string()))
            .chain(volt)
            .chain([optf(&r.temp_c, 1), optf(&r.rh_pct, 1), optf(&r.dht_age_s, 1)])
            .collect();
        out.push_str(&baris.join(","));
        out.push('\n');
    }
    out
}

/// Metadata induk §17.3 — satu baris per rekaman.
fn metadata_csv_body(rows: &[MeasurementRow]) -> String {
    let mut out = String::from(
        "Measurement_ID,DAQ_ID,Batch_ID,Group_No,Coffee_ID,Aliquot_ID,Species,Bean_State,Mass_g,Room_T_C,Room_RH_pct,Warmup_min,Heating_s,Duration_s,Fs_Hz,PGA_FSR_V,Divider_Ratio,Protocol_Ver,Operator,QC_Flag,Notes,Started_At,Ended_At,Expected_Count,Actual_Count,Status\n",
    );
    let fmt_dt = |t: &chrono::NaiveDateTime| t.format("%Y-%m-%d %H:%M:%S").to_string();
    for m in rows {
        let baris = [
            cell(&m.name),
            cell(&m.daq_id),
            cell(m.batch_id.as_deref().unwrap_or("")),
            m.group_no.map(|g| g.to_string()).unwrap_or_default(),
            cell(m.coffee_id.as_deref().unwrap_or("")),
            cell(m.aliquot_id.as_deref().unwrap_or("")),
            cell(m.species.as_deref().unwrap_or("")),
            cell(m.bean_state.as_deref().unwrap_or("")),
            m.mass_g.map(|v| format!("{v:.1}")).unwrap_or_default(),
            optf(&m.room_t_c, 1),
            optf(&m.room_rh_pct, 1),
            m.warmup_min.map(|v| v.to_string()).unwrap_or_default(),
            m.heating_s.to_string(),
            m.duration_s.to_string(),
            format!("{:.1}", m.fs_hz),
            cell(m.pga_fsr_v.as_deref().unwrap_or("")),
            cell(m.divider_ratio.as_deref().unwrap_or("")),
            cell(m.protocol_ver.as_deref().unwrap_or("")),
            cell(m.operator.as_deref().unwrap_or("")),
            cell(&m.qc_flag),
            cell(m.notes.as_deref().unwrap_or("")),
            fmt_dt(&m.started_at),
            m.ended_at.map(|t| fmt_dt(&t)).unwrap_or_default(),
            m.expected_count.map(|v| v.to_string()).unwrap_or_default(),
            m.actual_count.to_string(),
            cell(&m.status),
        ];
        out.push_str(&baris.join(","));
        out.push('\n');
    }
    out
}


// ============================ B8 — OTA (docs/13 §3) ============================

/// Bikin nama berkas .bin yang sopan: judul-versi-timestamp, karakter aman saja.
fn ota_safe_name(title: &str, version: &str) -> String {
    let keep = |s: &str| {
        s.chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '-' })
            .collect::<String>()
    };
    format!(
        "{}-{}-{}.bin",
        keep(title),
        keep(version),
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    )
}

/// POST /api/ota/packages (multipart) — unggah .bin:
/// server menghitung size + CRC32 + SHA256, menyimpan berkas ke OTA_DIR,
/// mencatat katalog di MySQL. Duplikat (title,version) ditolak 409.
async fn ota_upload(State(st): State<AppState>, mut mp: Multipart) -> Result<Response, (StatusCode, String)> {
    let mut file: Option<(String, Vec<u8>)> = None;
    let mut title = String::new();
    let mut version = String::new();
    let mut notes: Option<String> = None;

    while let Some(field) = mp.next_field().await.map_err(|e| (StatusCode::BAD_REQUEST, format!("multipart: {e}")))? {
        match field.name().unwrap_or("") {
            "file" => {
                let name = field.file_name().unwrap_or("firmware.bin").to_string();
                let data = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, format!("baca file: {e}")))?.to_vec();
                file = Some((name, data));
            }
            "fw_title" => title = field.text().await.unwrap_or_default(),
            "fw_version" => version = field.text().await.unwrap_or_default(),
            "notes" => {
                let t = field.text().await.unwrap_or_default();
                if !t.is_empty() { notes = Some(t); }
            }
            _ => {}
        }
    }

    if title.is_empty() || version.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "fw_title & fw_version wajib".into()));
    }
    let Some((_orig, data)) = file else {
        return Err((StatusCode::BAD_REQUEST, "field file wajib".into()));
    };
    if data.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "file kosong".into()));
    }

    // Sidik jari paket — kontrak docs/13 §4.5.
    let crc = format!("{:08x}", crc32fast::hash(&data));
    let sha = {
        use sha2::Digest;
        format!("{:x}", sha2::Sha256::digest(&data))
    };

    // Simpan berkas dulu; kalau insert DB gagal (duplikat), berkas dibersihkan.
    let dir = std::env::var("OTA_DIR").unwrap_or_else(|_| "ota-files".into());
    tokio::fs::create_dir_all(&dir).await.map_err(|e| ie(anyhow::anyhow!(e)))?;
    let fname = ota_safe_name(&title, &version);
    let path = format!("{dir}/{fname}");
    tokio::fs::write(&path, &data).await.map_err(|e| ie(anyhow::anyhow!(e)))?;

    let id = match st
        .db
        .ota_insert_package(&title, &version, notes.as_deref(), data.len() as i64, &crc, &sha, &fname)
        .await
    {
        Ok(id) => id,
        Err(e) => {
            let _ = tokio::fs::remove_file(&path).await;
            let msg = format!("{e:#}");
            if msg.contains("Duplicate") || msg.contains("1062") {
                return Err((StatusCode::CONFLICT, format!("paket {title} v{version} sudah ada — unggah versi baru")));
            }
            return Err(ie(anyhow::anyhow!(msg)));
        }
    };
    log::info!("OTA paket masuk: {title} v{version} ({} B, crc {crc}) → id {id}", data.len());
    let pkg = st.db.ota_get_package(id).await.map_err(ie)?.unwrap();
    Ok((StatusCode::CREATED, Json(pkg)).into_response())
}

async fn ota_package_list(State(st): State<AppState>) -> Result<Response, (StatusCode, String)> {
    Ok(Json(st.db.ota_list_packages().await.map_err(ie)?).into_response())
}

#[derive(Debug, Deserialize)]
pub struct AssignReq {
    device_id: String,
    package_id: i64,
}

/// POST /api/ota/assign — tetapkan paket ke alat:
/// UPSERT status pending di DB, lalu terbitkan retained assigned (docs/13 §2.1)
/// supaya alat (yang tidur sekalipun) langsung menemukan tugasnya saat nyala.
async fn ota_assign(State(st): State<AppState>, Json(req): Json<AssignReq>) -> Result<Response, (StatusCode, String)> {
    let pkg = st.db.ota_get_package(req.package_id).await.map_err(ie)?;
    let Some(pkg) = pkg else { return Err(not_found("paket OTA")); };
    st.db.ota_assign(&req.device_id, pkg.id).await.map_err(ie)?;
    crate::ota::publish_assigned(&st.ota, &req.device_id, &pkg).await.map_err(ie)?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "device_id": req.device_id,
        "fw_version": pkg.fw_version,
        "topic": format!("enose/{}/ota/assigned", req.device_id),
    }))
    .into_response())
}

async fn ota_status(State(st): State<AppState>) -> Result<Response, (StatusCode, String)> {
    Ok(Json(st.db.ota_list_status().await.map_err(ie)?).into_response())
}

/// GET /ota/pkg/{file} — jalur UNDUHAN untuk ALAT (satu stream HTTP).
/// Pola akhiran sama seperti measurements: "{id}.bin" dipilah di handler,
/// karena axum hanya mengizinkan SATU parameter per segmen path.
async fn ota_download(State(st): State<AppState>, Path(file): Path<String>) -> Result<Response, (StatusCode, String)> {
    let id: i64 = file
        .strip_suffix(".bin")
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "format /ota/pkg/{id}.bin".into()))?;
    let pkg = st.db.ota_get_package(id).await.map_err(ie)?;
    let Some(pkg) = pkg else { return Err(not_found("paket OTA")); };
    let dir = std::env::var("OTA_DIR").unwrap_or_else(|_| "ota-files".into());
    let data = tokio::fs::read(format!("{dir}/{}", pkg.file_name))
        .await
        .map_err(|e| ie(anyhow::anyhow!("berkas paket hilang: {e}")))?;
    log::info!("OTA unduhan paket #{} ({} v{}) — {} B oleh alat", id, pkg.fw_title, pkg.fw_version, data.len());
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", pkg.file_name)),
        ],
        data,
    )
        .into_response())
}

#[cfg(test)]
mod route_tests {
    use super::*;
    use rumqttc::{AsyncClient, MqttOptions};

    /// Penjaga regresi B8: seluruh template rute HARUS valid menurut axum
    /// (panic runtime saat backend nyala tertangkap di sini, tanpa perlu DB
    /// maupun broker sungguhan — pool lazy + klien MQTT dummy tak tersambung).
    #[tokio::test(flavor = "current_thread")]
    async fn semua_template_route_valid() {
        let db = crate::db::Db::lazy_for_test("mysql://u:p@127.0.0.1:3306/x");
        let opts = MqttOptions::new("t", "127.0.0.1", 1883);
        let (client, _ev) = AsyncClient::new(opts, 1);
        let state = AppState {
            db,
            ota: OtaHandle { client, public_base_url: "http://x".into() },
        };
        let _app = build_router(state);
    }

    #[test]
    fn pola_id_dari_nama_file_bin() {
        // tiru jalur ota_download: "{id}.bin" → id
        let id: i64 = "3.bin"
            .strip_suffix(".bin")
            .and_then(|s| s.parse().ok())
            .unwrap();
        assert_eq!(id, 3);
        assert!("abc".strip_suffix(".bin").and_then(|s: &str| s.parse::<i64>().ok()).is_none());
    }
}

// =========================== B9 — Verifikasi Sesi ===========================
// Kontrak ringkas (lihat migration_b9.sql untuk bentuk tabelnya):
//   GET  /api/coffees                        → katalog 18 sampel (dropdown koreksi)
//   GET  /api/verify/{measurement_name}      → stempel saat ini + usulan tebakan dominan
//   POST /api/verify/{measurement_name}      → pasang stempel (body: true_coffee_id, notes?)
//   GET  /api/accuracy                       → skor agregat "x/y benar (z%)"
//
// Catatan "admin only" dari desain: hari ini dashboard tidak punya login — taksusi
// adalah konsensus sosial kelompok kalian; pintu botak password dirangang bersama
// fase Surat penugasan S (akun per kelompok). Backend sudah penuh dijaga: verdict
// dihitung dari tabel resmi, body UI tidak bisa menyapu skor.

async fn coffees_list(State(st): State<AppState>) -> Result<Response, (StatusCode, String)> {
    Ok(Json(st.db.list_coffees().await.map_err(ie)?).into_response())
}

/// Buka modal Library: kirim (1) stempel eksisting bila ada dan (2) usulan
/// tebakan dominan model — UI tinggal menampilkan, admin memutuskan.
async fn verify_get(State(st): State<AppState>, Path(name): Path<String>) -> Result<Response, (StatusCode, String)> {
    if st.db.get_measurement(&name).await.map_err(ie)?.is_none() {
        return Err(not_found("rekaman"));
    }
    let ver = st.db.get_verification(&name).await.map_err(ie)?;
    let dom = st.db.dominant_prediction(&name).await.map_err(ie)?;
    Ok(Json(serde_json::json!({ "verification": ver, "dominant": dom })).into_response())
}

#[derive(Debug, Deserialize)]
pub struct VerifyReq {
    true_coffee_id: String,
    notes: Option<String>,
}

async fn verify_post(
    State(st): State<AppState>,
    Path(name): Path<String>,
    Json(req): Json<VerifyReq>,
) -> Result<Response, (StatusCode, String)> {
    if st.db.get_measurement(&name).await.map_err(ie)?.is_none() {
        return Err(not_found("rekaman"));
    }
    let ver = st
        .db
        .set_verification(&name, &req.true_coffee_id, req.notes.as_deref())
        .await
        .map_err(|e| {
            let msg = format!("{e:#}");
            if msg.starts_with("KOPI_TIDAK_ADA") {
                (StatusCode::BAD_REQUEST, format!("coffee_id {} tidak ada di katalog", req.true_coffee_id))
            } else {
                ie(anyhow::anyhow!(msg))
            }
        })?;
    Ok(Json(ver).into_response())
}

async fn accuracy(State(st): State<AppState>) -> Result<Response, (StatusCode, String)> {
    Ok(Json(st.db.accuracy().await.map_err(ie)?).into_response())
}
