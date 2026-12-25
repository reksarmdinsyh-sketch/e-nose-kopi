//! api.rs — REST untuk dasbor (butir D1–D6) dan untuk alat bantu laporan.
//!
//! Endpoint baca terbuka; endpoint yang mengubah keadaan (unggah firmware,
//! kampanye OTA, pendaftaran perangkat, pengakuan alarm) wajib membawa
//! `Authorization: Bearer <ADMIN_TOKEN>`. Bila ADMIN_TOKEN tidak diatur,
//! endpoint tulis ditutup sama sekali.
//!
//! Dasbor adalah alat operasional, BUKAN sumber angka laporan (Bagian 11.4):
//! angka laporan diambil rantai laporan_otomatis/ langsung dari basis data.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, Query, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{Duration, NaiveDateTime};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sqlx::mysql::MySqlRow;
use sqlx::{Column, MySqlPool, Row, TypeInfo};
use tower_http::services::{ServeDir, ServeFile};

use crate::ingestion::Ingestion;
use crate::konfigurasi::Konfigurasi;
use crate::ota_server::{self, GalatOta, OtaServer, PermintaanKampanye};
use crate::umum::{pengenal_sah, sekarang, urai_ts, utc};

#[derive(Clone)]
pub struct Negara {
    pub db: MySqlPool,
    pub cfg: Konfigurasi,
    pub ota: Arc<OtaServer>,
    pub ingest: Arc<Ingestion>,
}

type Hasil = Result<Response, (StatusCode, String)>;

fn galat(e: impl std::fmt::Display) -> (StatusCode, String) {
    log::error!("API: {e}");
    (StatusCode::INTERNAL_SERVER_ERROR, "galat server; lihat log platform".into())
}

fn salah(pesan: impl Into<String>) -> (StatusCode, String) {
    (StatusCode::BAD_REQUEST, pesan.into())
}

impl From<GalatOta> for (StatusCode, String) {
    fn from(g: GalatOta) -> Self {
        match g {
            GalatOta::Klien(p) => salah(p),
            GalatOta::Server(e) => galat(format!("{e:#}")),
        }
    }
}

/// Ubah satu baris SQL menjadi objek JSON berdasarkan tipe kolomnya.
/// Kolom beralias `*_json` berisi teks JSON dan diurai menjadi nilai JSON.
pub fn ke_json(r: &MySqlRow) -> Value {
    let mut o = Map::new();
    for (i, c) in r.columns().iter().enumerate() {
        let nama = c.name();
        let tipe = c.type_info().name().to_ascii_uppercase();
        let v: Value = if nama.ends_with("_json") {
            r.try_get::<Option<String>, _>(i)
                .ok()
                .flatten()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or(Value::Null)
        } else if tipe.starts_with("DATETIME") || tipe == "TIMESTAMP" {
            r.try_get::<Option<NaiveDateTime>, _>(i).ok().flatten().map(|t| json!(utc(t))).unwrap_or(Value::Null)
        } else if tipe == "BOOLEAN" {
            r.try_get::<Option<bool>, _>(i).ok().flatten().map(Value::Bool).unwrap_or(Value::Null)
        } else if tipe.contains("UNSIGNED") {
            r.try_get::<Option<u64>, _>(i).ok().flatten().map(|x| json!(x)).unwrap_or(Value::Null)
        } else if tipe.contains("INT") {
            r.try_get::<Option<i64>, _>(i).ok().flatten().map(|x| json!(x)).unwrap_or(Value::Null)
        } else if tipe == "DOUBLE" || tipe == "FLOAT" {
            r.try_get::<Option<f64>, _>(i).ok().flatten().map(|x| json!(x)).unwrap_or(Value::Null)
        } else if tipe.contains("BLOB") || tipe.contains("BINARY") {
            r.try_get::<Option<Vec<u8>>, _>(i)
                .ok()
                .flatten()
                .map(|b| Value::String(String::from_utf8_lossy(&b).into_owned()))
                .unwrap_or(Value::Null)
        } else {
            r.try_get::<Option<String>, _>(i).ok().flatten().map(Value::String).unwrap_or(Value::Null)
        };
        o.insert(nama.trim_end_matches("_json").to_string(), v);
    }
    Value::Object(o)
}

fn ke_json_semua(rs: &[MySqlRow]) -> Value {
    Value::Array(rs.iter().map(ke_json).collect())
}

async fn wajib_admin(State(n): State<Negara>, req: Request, next: Next) -> Response {
    let Some(token) = n.cfg.admin_token.as_deref() else {
        return (StatusCode::FORBIDDEN, "endpoint tulis ditutup: ADMIN_TOKEN belum diatur di server").into_response();
    };
    let dikirim = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or_default();
    // Perbandingan panjang-tetap agar waktu tidak membocorkan isi token.
    let sama = dikirim.len() == token.len()
        && dikirim.bytes().zip(token.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0;
    if !sama {
        return (StatusCode::UNAUTHORIZED, "token admin salah atau tidak ada").into_response();
    }
    next.run(req).await
}

pub fn router(n: Negara) -> Router {
    let tulis = Router::new()
        .route("/api/perangkat", post(daftar_perangkat))
        .route("/api/alarm/{id}/akui", post(akui_alarm))
        .route(
            "/api/firmware",
            post(unggah_firmware).layer(DefaultBodyLimit::max(n.cfg.batas_firmware_byte + 64 * 1024)),
        )
        .route("/api/ota/kampanye", post(buat_kampanye))
        .route("/api/ota/kampanye/{id}/batal", post(batal_kampanye))
        .route("/api/surat-mati/proses-ulang", post(proses_ulang_surat_mati))
        .route_layer(middleware::from_fn_with_state(n.clone(), wajib_admin));

    let indeks = format!("{}/index.html", n.cfg.dasbor_dir);
    let statis = ServeDir::new(&n.cfg.dasbor_dir).fallback(ServeFile::new(indeks));

    Router::new()
        .route("/api/health", get(kesehatan))
        .route("/api/perangkat", get(perangkat))
        .route("/api/inferensi", get(inferensi))
        .route("/api/penerimaan", get(penerimaan))
        .route("/api/surat-mati", get(surat_mati))
        .route("/api/surat-mati.csv", get(surat_mati_csv))
        .route("/api/alarm", get(alarm))
        .route("/api/firmware", get(daftar_firmware))
        .route("/api/ota/registri.csv", get(registri_csv))
        .route("/api/ota/kampanye", get(daftar_kampanye))
        .route("/api/ota/kampanye/{id}", get(rinci_kampanye))
        .route("/api/ota/kampanye/{id}/log", get(log_kampanye))
        .route("/api/unduh/{nama}", get(unduh_berkas))
        .route("/api/laporan.pdf", get(crate::laporan::unduh_laporan))
        .merge(tulis)
        .fallback_service(statis)
        .with_state(n)
}

#[derive(Deserialize)]
struct QUnduh {
    token: Option<String>,
}

/// Unduh berkas bukti dari direktori UNDUH_DIR (mis. arsip dari kumpulkan_bukti.sh
/// atau PDF laporan) lewat browser: /api/unduh/<nama>?token=<ADMIN_TOKEN>.
/// Hanya nama berkas datar dengan karakter [A-Za-z0-9._-]; tanpa token admin ditolak.
async fn unduh_berkas(State(n): State<Negara>, Path(nama): Path<String>, Query(q): Query<QUnduh>) -> Hasil {
    let Some(benar) = n.cfg.admin_token.as_deref() else {
        return Err((StatusCode::FORBIDDEN, "ADMIN_TOKEN belum diatur di server".into()));
    };
    let diberi = q.token.unwrap_or_default();
    let sama = diberi.len() == benar.len() && diberi.bytes().zip(benar.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0;
    if !sama {
        return Err((StatusCode::UNAUTHORIZED, "token salah".into()));
    }
    if nama.is_empty() || nama.starts_with('.') || !nama.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) {
        return Err((StatusCode::BAD_REQUEST, "nama berkas tidak sah".into()));
    }
    let dir = std::env::var("UNDUH_DIR").unwrap_or_else(|_| "unduh".into());
    let isi = tokio::fs::read(format!("{dir}/{nama}"))
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, format!("{nama} tidak ada di {dir}")))?;
    Ok((
        [
            (axum::http::header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (axum::http::header::CONTENT_DISPOSITION, format!("attachment; filename=\"{nama}\"")),
        ],
        isi,
    )
        .into_response())
}

pub async fn layani(n: Negara) -> anyhow::Result<()> {
    let addr = n.cfg.api_addr.clone();
    let l = tokio::net::TcpListener::bind(&addr).await?;
    log::info!("REST + dasbor di http://{addr}");
    axum::serve(l, router(n)).await?;
    Ok(())
}

// ---------------------------------------------------------------------
// Kesehatan
// ---------------------------------------------------------------------

async fn kesehatan(State(n): State<Negara>) -> Hasil {
    let db = sqlx::query("SELECT 1").fetch_one(&n.db).await.is_ok();
    Ok(Json(json!({
        "ok": db && n.ingest.terhubung.load(Ordering::Relaxed),
        "basis_data": db,
        "mqtt_ingestion": n.ingest.terhubung.load(Ordering::Relaxed),
        "mqtt_ota": n.ota.terhubung.load(Ordering::Relaxed),
        "versi_platform": env!("CARGO_PKG_VERSION"),
        "versi_kontrak": "1.0",
        "waktu": utc(sekarang()),
    }))
    .into_response())
}

// ---------------------------------------------------------------------
// D1, D2 — perangkat
// ---------------------------------------------------------------------

async fn perangkat(State(n): State<Negara>) -> Hasil {
    let rs = sqlx::query(
        "SELECT p.device_id, p.tenant, p.jenis, p.keterangan, p.terakhir_terlihat,
                p.fw_version, p.fw_dilaporkan_pada, p.mode_terakhir, p.slot_aktif,
                p.status_online, p.status_alasan, p.status_sejak,
                h.rssi_dbm, h.heap_bebas_byte, h.reconnect_count, h.ts_efektif AS kesehatan_pada,
                (SELECT kp.campaign_id FROM ota_kampanye_perangkat kp
                   WHERE kp.device_id = p.device_id AND kp.hasil = 'berjalan' LIMIT 1) AS kampanye_aktif
         FROM perangkat p
         LEFT JOIN (SELECT device_id, MAX(id) AS mid FROM telemetri_health GROUP BY device_id) hx
           ON hx.device_id = p.device_id
         LEFT JOIN telemetri_health h ON h.id = hx.mid
         ORDER BY p.tenant, p.device_id",
    )
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    Ok(Json(ke_json_semua(&rs)).into_response())
}

#[derive(Deserialize)]
struct PerangkatBaru {
    device_id: String,
    tenant: String,
    #[serde(default = "fisik")]
    jenis: String,
    keterangan: Option<String>,
}
fn fisik() -> String {
    "fisik".into()
}

async fn daftar_perangkat(State(n): State<Negara>, Json(p): Json<PerangkatBaru>) -> Hasil {
    if !pengenal_sah(&p.device_id, 3, 32) || !pengenal_sah(&p.tenant, 1, 32) {
        return Err(salah("device_id/tenant hanya huruf kecil, angka, tanda hubung"));
    }
    if p.jenis != "fisik" && p.jenis != "tiruan" {
        return Err(salah("jenis harus 'fisik' atau 'tiruan'"));
    }
    let ket = p.keterangan.map(|k| crate::umum::bersihkan_teks(&k, 120));
    sqlx::query(
        "INSERT INTO perangkat (device_id, tenant, jenis, keterangan) VALUES (?,?,?,?)
         ON DUPLICATE KEY UPDATE tenant = VALUES(tenant), jenis = VALUES(jenis), keterangan = VALUES(keterangan)",
    )
    .bind(&p.device_id)
    .bind(&p.tenant)
    .bind(&p.jenis)
    .bind(ket)
    .execute(&n.db)
    .await
    .map_err(galat)?;
    Ok(Json(json!({"ok": true, "device_id": p.device_id})).into_response())
}

// ---------------------------------------------------------------------
// D3 — deret hasil inferensi
// ---------------------------------------------------------------------

#[derive(Deserialize)]
struct QInferensi {
    device_id: Option<String>,
    dari: Option<String>,
    sampai: Option<String>,
    #[serde(default)]
    sintetis: u8,
    batas: Option<u32>,
}

fn rentang_waktu(dari: Option<&str>, sampai: Option<&str>, bawaan_jam: i64) -> Result<(NaiveDateTime, NaiveDateTime), (StatusCode, String)> {
    let akhir = match sampai {
        Some(s) => urai_ts(s).ok_or_else(|| salah("sampai harus ISO 8601 UTC, mis. 2027-01-15T08:00:00Z"))?,
        None => sekarang(),
    };
    let awal = match dari {
        Some(s) => urai_ts(s).ok_or_else(|| salah("dari harus ISO 8601 UTC"))?,
        None => akhir - Duration::hours(bawaan_jam),
    };
    if awal > akhir {
        return Err(salah("dari harus sebelum sampai"));
    }
    Ok((awal, akhir))
}

async fn inferensi(State(n): State<Negara>, Query(q): Query<QInferensi>) -> Hasil {
    let (awal, akhir) = rentang_waktu(q.dari.as_deref(), q.sampai.as_deref(), 1)?;
    let batas = q.batas.unwrap_or(2000).min(10_000);
    let rs = sqlx::query(
        "SELECT device_id, ts_efektif, ts_sync, mode, synthetic, di_luar_rentang, fw_version, model_id, tugas,
                label, label_idx, CAST(skor AS CHAR) AS skor_json, CAST(nilai AS CHAR) AS nilai_json,
                nilai_satuan, latensi_inferensi_us
         FROM telemetri_inferensi
         WHERE ts_efektif BETWEEN ? AND ? AND (? IS NULL OR device_id = ?) AND (synthetic = FALSE OR ? = 1)
         ORDER BY ts_efektif DESC LIMIT ?",
    )
    .bind(awal)
    .bind(akhir)
    .bind(&q.device_id)
    .bind(&q.device_id)
    .bind(q.sintetis)
    .bind(batas)
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    let mut v: Vec<Value> = rs.iter().map(ke_json).collect();
    v.reverse();
    Ok(Json(json!({"dari": utc(awal), "sampai": utc(akhir), "baris": v})).into_response())
}

// ---------------------------------------------------------------------
// D5 — kesehatan penerimaan + surat mati
// ---------------------------------------------------------------------

#[derive(Deserialize)]
struct QJam {
    jam: Option<i64>,
}

async fn penerimaan(State(n): State<Negara>, Query(q): Query<QJam>) -> Hasil {
    let jam = q.jam.unwrap_or(24).clamp(1, 24 * 31);
    let awal = crate::umum::jam_bulat(sekarang()) - Duration::hours(jam - 1);
    let jumlah = "CAST(SUM(masuk) AS SIGNED) AS masuk, CAST(SUM(diterima) AS SIGNED) AS diterima,
                  CAST(SUM(ditolak) AS SIGNED) AS ditolak, CAST(SUM(duplikat) AS SIGNED) AS duplikat";
    let total = sqlx::query(&format!("SELECT {jumlah} FROM penghitung_penerimaan WHERE jam >= ?"))
        .bind(awal)
        .fetch_one(&n.db)
        .await
        .map_err(galat)?;
    let per_jam = sqlx::query(&format!("SELECT jam, {jumlah} FROM penghitung_penerimaan WHERE jam >= ? GROUP BY jam ORDER BY jam"))
        .bind(awal)
        .fetch_all(&n.db)
        .await
        .map_err(galat)?;
    let per_perangkat = sqlx::query(&format!(
        "SELECT device_id, {jumlah} FROM penghitung_penerimaan WHERE jam >= ? GROUP BY device_id ORDER BY device_id"
    ))
    .bind(awal)
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    let alasan = sqlx::query("SELECT alasan, COUNT(*) AS jumlah FROM surat_mati WHERE ts_terima >= ? GROUP BY alasan ORDER BY jumlah DESC")
        .bind(awal)
        .fetch_all(&n.db)
        .await
        .map_err(galat)?;
    Ok(Json(json!({
        "sejak": utc(awal),
        "jam": jam,
        "total": ke_json(&total),
        "per_jam": ke_json_semua(&per_jam),
        "per_perangkat": ke_json_semua(&per_perangkat),
        "alasan_penolakan": ke_json_semua(&alasan),
    }))
    .into_response())
}

#[derive(Deserialize)]
struct QSuratMati {
    batas: Option<u32>,
    dari: Option<String>,
    sampai: Option<String>,
}

async fn surat_mati(State(n): State<Negara>, Query(q): Query<QSuratMati>) -> Hasil {
    let rs = sqlx::query(
        "SELECT id, ts_terima, topik, tenant, device_id, alasan, rincian, versi_skema_diharapkan, ukuran_byte,
                SUBSTRING(muatan_utuh, 1, 400) AS cuplikan_muatan, diproses_ulang_pada, hasil_proses_ulang
         FROM surat_mati ORDER BY id DESC LIMIT ?",
    )
    .bind(q.batas.unwrap_or(50).min(500))
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    Ok(Json(ke_json_semua(&rs)).into_response())
}

#[derive(Deserialize)]
struct PermintaanProsesUlang {
    device_id: Option<String>,
    alasan: Option<String>,
    dari: Option<String>,
    sampai: Option<String>,
    batas: Option<u32>,
    #[serde(default)]
    uji_saja: bool,
}

/// Proses ulang surat mati dengan skema yang berlaku sekarang (mis. setelah
/// kontrak dilonggarkan). Baris surat mati TIDAK dihapus: hasilnya dicatat di
/// `diproses_ulang_pada` / `hasil_proses_ulang` sebagai jejak audit. Baris yang
/// sudah berhasil (diterima/duplikat) tidak diproses dua kali.
async fn proses_ulang_surat_mati(State(n): State<Negara>, Json(p): Json<PermintaanProsesUlang>) -> Hasil {
    use crate::ingestion::Hasil as H;
    let (awal, akhir) = rentang_waktu(p.dari.as_deref(), p.sampai.as_deref(), 24 * 365)?;
    let batas = p.batas.unwrap_or(5000).clamp(1, 50_000);
    let rs = sqlx::query(
        "SELECT id, topik, ts_terima, muatan_utuh FROM surat_mati
         WHERE ts_terima BETWEEN ? AND ?
           AND (? IS NULL OR device_id = ?) AND (? IS NULL OR alasan = ?)
           AND (hasil_proses_ulang IS NULL OR hasil_proses_ulang NOT IN ('diterima', 'duplikat'))
         ORDER BY id LIMIT ?",
    )
    .bind(awal)
    .bind(akhir)
    .bind(&p.device_id)
    .bind(&p.device_id)
    .bind(&p.alasan)
    .bind(&p.alasan)
    .bind(batas)
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;

    let (mut diterima, mut duplikat) = (0u64, 0u64);
    let mut tetap: Map<String, Value> = Map::new();
    let mut contoh: Vec<Value> = Vec::new();
    for r in &rs {
        let id: u64 = r.get("id");
        let topik: String = r.get("topik");
        let terima: NaiveDateTime = r.get("ts_terima");
        let muatan: Vec<u8> = r.get("muatan_utuh");
        let hasil = n.ingest.proses_ulang(&topik, &muatan, terima, !p.uji_saja).await.map_err(galat)?;
        let label = match &hasil {
            Ok(H::Duplikat) => {
                duplikat += 1;
                "duplikat"
            }
            Ok(_) => {
                diterima += 1;
                "diterima"
            }
            Err(t) => {
                let c = tetap.entry(t.alasan.to_string()).or_insert(json!(0));
                *c = json!(c.as_u64().unwrap_or(0) + 1);
                if contoh.len() < 5 {
                    contoh.push(json!({"id": id, "alasan": t.alasan, "rincian": t.rincian}));
                }
                t.alasan
            }
        };
        if !p.uji_saja {
            sqlx::query("UPDATE surat_mati SET diproses_ulang_pada = ?, hasil_proses_ulang = ? WHERE id = ?")
                .bind(sekarang())
                .bind(label)
                .bind(id)
                .execute(&n.db)
                .await
                .map_err(galat)?;
        }
    }
    log::info!("proses ulang surat mati: {} diperiksa, {diterima} diterima, {duplikat} duplikat (uji_saja={})", rs.len(), p.uji_saja);
    Ok(Json(json!({
        "uji_saja": p.uji_saja,
        "diperiksa": rs.len(),
        "diterima": diterima,
        "duplikat": duplikat,
        "tetap_ditolak": tetap,
        "contoh_tetap_ditolak": contoh,
        "catatan": "penghitung penerimaan tidak diubah (riwayat saat tiba); keadaan perangkat dan OTA tidak diubah",
    }))
    .into_response())
}

fn sel_csv(v: &Value) -> String {
    let s = match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        x => x.to_string(),
    };
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

async fn surat_mati_csv(State(n): State<Negara>, Query(q): Query<QSuratMati>) -> Hasil {
    let (awal, akhir) = rentang_waktu(q.dari.as_deref(), q.sampai.as_deref(), 24 * 365)?;
    let rs = sqlx::query(
        "SELECT id, ts_terima, topik, tenant, device_id, alasan, rincian, versi_skema_diharapkan, ukuran_byte, muatan_utuh,
                diproses_ulang_pada, hasil_proses_ulang
         FROM surat_mati WHERE ts_terima BETWEEN ? AND ? ORDER BY id",
    )
    .bind(awal)
    .bind(akhir)
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    let kolom = ["id", "ts_terima", "topik", "tenant", "device_id", "alasan", "rincian", "versi_skema_diharapkan", "ukuran_byte", "muatan_utuh",
                 "diproses_ulang_pada", "hasil_proses_ulang"];
    let mut out = kolom.join(",") + "\n";
    for r in &rs {
        let o = ke_json(r);
        out += &kolom.iter().map(|k| sel_csv(&o[*k])).collect::<Vec<_>>().join(",");
        out.push('\n');
    }
    Ok(csv(out, "surat_mati.csv"))
}

fn csv(isi: String, nama: &str) -> Response {
    Response::builder()
        .header(header::CONTENT_TYPE, "text/csv; charset=utf-8")
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{nama}\""))
        .body(Body::from(isi))
        .unwrap()
}

// ---------------------------------------------------------------------
// D6 — alarm
// ---------------------------------------------------------------------

#[derive(Deserialize)]
struct QAlarm {
    status: Option<String>,
    batas: Option<u32>,
}

async fn alarm(State(n): State<Negara>, Query(q): Query<QAlarm>) -> Hasil {
    let aktif = q.status.as_deref() == Some("aktif");
    let batas_waktu = sekarang() - Duration::minutes(n.cfg.alarm_aktif_menit);
    // pesan_asli TIDAK pernah dikirim ke dasbor; hanya pesan_bersih.
    let rs = sqlx::query(
        "SELECT id, device_id, ts_efektif, ts_terima, jenis, tingkat, nilai_pemicu, ambang, pesan_bersih AS pesan,
                synthetic, mode, diakui_pada,
                (diakui_pada IS NULL AND ts_efektif >= ?) AS aktif
         FROM kejadian_alarm
         WHERE (? = FALSE OR (diakui_pada IS NULL AND ts_efektif >= ?))
         ORDER BY ts_efektif DESC LIMIT ?",
    )
    .bind(batas_waktu)
    .bind(aktif)
    .bind(batas_waktu)
    .bind(q.batas.unwrap_or(100).min(1000))
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    let v: Vec<Value> = rs
        .iter()
        .map(|r| {
            let mut o = ke_json(r);
            // ekspresi boolean MySQL bertipe BIGINT
            o["aktif"] = Value::Bool(o["aktif"].as_i64() == Some(1));
            o
        })
        .collect();
    Ok(Json(json!({"jendela_aktif_menit": n.cfg.alarm_aktif_menit, "baris": v})).into_response())
}

async fn akui_alarm(State(n): State<Negara>, Path(id): Path<u64>) -> Hasil {
    let k = sqlx::query("UPDATE kejadian_alarm SET diakui_pada = ? WHERE id = ? AND diakui_pada IS NULL")
        .bind(sekarang())
        .bind(id)
        .execute(&n.db)
        .await
        .map_err(galat)?
        .rows_affected();
    Ok(Json(json!({"ok": k == 1})).into_response())
}

// ---------------------------------------------------------------------
// Registri firmware + kampanye OTA (D4)
// ---------------------------------------------------------------------

async fn daftar_firmware(State(n): State<Negara>) -> Hasil {
    Ok(Json(ota_server::registri::daftar(&n.db).await.map_err(galat)?).into_response())
}

async fn unggah_firmware(State(n): State<Negara>, mut mp: Multipart) -> Hasil {
    let mut biner = None;
    let mut versi = None;
    let mut kode = None;
    let mut kanal = "rilis".to_string();
    let mut catatan = None;
    while let Some(f) = mp.next_field().await.map_err(|e| salah(format!("multipart: {e}")))? {
        let nama = f.name().unwrap_or_default().to_string();
        match nama.as_str() {
            "berkas" => biner = Some(f.bytes().await.map_err(|e| salah(format!("berkas: {e}")))?.to_vec()),
            "fw_version" => versi = Some(f.text().await.unwrap_or_default().trim().to_string()),
            "fw_version_code" => kode = f.text().await.ok().and_then(|t| t.trim().parse().ok()),
            "kanal" => kanal = f.text().await.unwrap_or_default().trim().to_string(),
            "catatan" => catatan = f.text().await.ok().filter(|t| !t.trim().is_empty()),
            _ => {}
        }
    }
    let (Some(biner), Some(fw_version)) = (biner, versi) else {
        return Err(salah("wajib ada medan 'berkas' dan 'fw_version'"));
    };
    let meta = ota_server::registri::MetaUnggah {
        fw_version,
        fw_version_code: kode,
        kanal,
        catatan,
    };
    let v = ota_server::registri::simpan(&n.db, &n.cfg, meta, biner).await?;
    Ok((StatusCode::CREATED, Json(v)).into_response())
}

async fn registri_csv(State(n): State<Negara>) -> Hasil {
    Ok(csv(ota_server::registri::csv(&n.db).await.map_err(galat)?, "registri_firmware.csv"))
}

async fn daftar_kampanye(State(n): State<Negara>) -> Hasil {
    let rs = sqlx::query(
        "SELECT k.campaign_id, k.dibuat_pada, k.status, k.selesai_pada, k.skenario_uji, k.sintetis,
                k.chunk_count, f.fw_version,
                COUNT(kp.device_id) AS target,
                CAST(SUM(kp.hasil = 'berhasil') AS SIGNED) AS berhasil,
                CAST(SUM(kp.hasil = 'gagal') AS SIGNED) AS gagal,
                CAST(SUM(kp.hasil = 'rollback') AS SIGNED) AS rollback,
                CAST(SUM(kp.hasil = 'berjalan') AS SIGNED) AS berjalan,
                CAST(SUM(kp.mandek) AS SIGNED) AS mandek
         FROM ota_kampanye k JOIN firmware f ON f.id = k.firmware_id
         LEFT JOIN ota_kampanye_perangkat kp ON kp.campaign_id = k.campaign_id
         GROUP BY k.campaign_id ORDER BY k.dibuat_pada DESC LIMIT 100",
    )
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    Ok(Json(ke_json_semua(&rs)).into_response())
}

async fn rinci_kampanye(State(n): State<Negara>, Path(id): Path<String>) -> Hasil {
    let k = sqlx::query(
        "SELECT k.*, f.fw_version, f.fw_version_code, f.sha256, f.ukuran_byte, f.kanal
         FROM ota_kampanye k JOIN firmware f ON f.id = k.firmware_id WHERE k.campaign_id = ?",
    )
    .bind(&id)
    .fetch_optional(&n.db)
    .await
    .map_err(galat)?
    .ok_or((StatusCode::NOT_FOUND, "kampanye tidak ada".to_string()))?;
    let kini = sekarang();
    let rs = sqlx::query(
        "SELECT device_id, state, state_sejak, alasan, chunk_diterima, chunk_total, chunk_terkirim, putaran_kirim,
                kemajuan_terakhir, fw_sebelum, fw_sesudah, hasil, mandek, mandek_sejak, selesai_pada,
                TIMESTAMPDIFF(SECOND, state_sejak, ?) AS detik_di_state
         FROM ota_kampanye_perangkat WHERE campaign_id = ? ORDER BY device_id",
    )
    .bind(kini)
    .bind(&id)
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    Ok(Json(json!({"kampanye": ke_json(&k), "perangkat": ke_json_semua(&rs)})).into_response())
}

/// Riwayat ota/status satu kampanye sebagai teks — disimpan sebagai
/// hasil/ota_status_T-OTA-0x.log (bukti matriks pengujian).
async fn log_kampanye(State(n): State<Negara>, Path(id): Path<String>) -> Hasil {
    let rs = sqlx::query(
        "SELECT ts_terima, ts_perangkat, ts_sync, device_id, msg_id, state_sebelumnya, state, alasan,
                chunk_diterima, chunk_total, fw_version_berjalan, fw_version_sasaran, slot_aktif, slot_sasaran, synthetic
         FROM ota_status_log WHERE campaign_id = ? ORDER BY ts_terima, id",
    )
    .bind(&id)
    .fetch_all(&n.db)
    .await
    .map_err(galat)?;
    let mut out = format!("# riwayat ota/status kampanye {id}\n# ts_terima | ts_perangkat(sync) | device | msg_id | dari -> ke | alasan | potongan | fw berjalan -> sasaran | slot | synthetic\n");
    for r in &rs {
        let o = ke_json(r);
        let t = |k: &str| match &o[k] {
            Value::Null => "-".to_string(),
            Value::String(s) => s.clone(),
            x => x.to_string(),
        };
        out += &format!(
            "{} | {}({}) | {} | {} | {} -> {} | {} | {}/{} | {} -> {} | {}->{} | {}\n",
            t("ts_terima"), t("ts_perangkat"), t("ts_sync"), t("device_id"), t("msg_id"),
            t("state_sebelumnya"), t("state"), t("alasan"), t("chunk_diterima"), t("chunk_total"),
            t("fw_version_berjalan"), t("fw_version_sasaran"), t("slot_aktif"), t("slot_sasaran"), t("synthetic"),
        );
    }
    Ok(([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], out).into_response())
}

async fn buat_kampanye(State(n): State<Negara>, Json(req): Json<PermintaanKampanye>) -> Hasil {
    let cid = n.ota.buat_kampanye(req).await?;
    Ok((StatusCode::CREATED, Json(json!({"campaign_id": cid}))).into_response())
}

async fn batal_kampanye(State(n): State<Negara>, Path(id): Path<String>) -> Hasil {
    n.ota.batalkan(&id).await?;
    Ok(Json(json!({"ok": true})).into_response())
}
