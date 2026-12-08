//! registri.rs — registri firmware: unggah, daftar, dan ekspor riwayat
//! (`hasil/registri_firmware.csv`, termasuk kampanye yang gagal).

use serde_json::{json, Value};
use sqlx::{MySqlPool, Row};

use super::{manifes::sha256_hex, GalatOta};
use crate::konfigurasi::Konfigurasi;
use crate::umum::{bersihkan_teks, kode_versi, sekarang, utc};

pub struct MetaUnggah {
    pub fw_version: String,
    pub fw_version_code: Option<u32>,
    pub kanal: String,
    pub catatan: Option<String>,
}

fn versi_sah(v: &str) -> bool {
    kode_versi(v).is_some()
        && v.len() <= 40
        && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

pub async fn simpan(db: &MySqlPool, cfg: &Konfigurasi, meta: MetaUnggah, biner: Vec<u8>) -> Result<Value, GalatOta> {
    if !versi_sah(&meta.fw_version) {
        return Err(GalatOta::Klien("fw_version harus semver MAJOR.MINOR.PATCH[-label], minor/patch ≤ 99".into()));
    }
    let kode = kode_versi(&meta.fw_version).unwrap();
    if let Some(k) = meta.fw_version_code {
        if k != kode {
            return Err(GalatOta::Klien(format!("fw_version_code {k} tidak sesuai aturan kontrak (harus {kode})")));
        }
    }
    if meta.kanal != "rilis" && meta.kanal != "uji" {
        return Err(GalatOta::Klien("kanal harus 'rilis' atau 'uji'".into()));
    }
    // Bagian 10.4 panduan: varian -failtest tidak pernah masuk registri kampanye biasa.
    if meta.fw_version.contains("failtest") && meta.kanal != "uji" {
        return Err(GalatOta::Klien("firmware -failtest wajib berkanal 'uji'".into()));
    }
    if biner.is_empty() {
        return Err(GalatOta::Klien("berkas firmware kosong".into()));
    }
    if biner.len() > cfg.batas_firmware_byte {
        return Err(GalatOta::Klien(format!("berkas {} byte melebihi batas {}", biner.len(), cfg.batas_firmware_byte)));
    }
    let ada: Option<u64> = sqlx::query_scalar("SELECT id FROM firmware WHERE fw_version = ?")
        .bind(&meta.fw_version)
        .fetch_optional(db)
        .await?;
    if ada.is_some() {
        return Err(GalatOta::Klien(format!("versi {} sudah ada di registri; naikkan versi", meta.fw_version)));
    }

    let sha = sha256_hex(&biner);
    let nama = format!("{}.bin", meta.fw_version);
    let dir = std::path::Path::new(&cfg.fw_dir);
    tokio::fs::create_dir_all(dir).await?;
    let sementara = dir.join(format!(".{nama}.tmp"));
    tokio::fs::write(&sementara, &biner).await?;
    tokio::fs::rename(&sementara, dir.join(&nama)).await?;

    let catatan = meta.catatan.map(|c| bersihkan_teks(&c, 500));
    let id = sqlx::query(
        "INSERT INTO firmware (fw_version, fw_version_code, kanal, sha256, ukuran_byte, nama_berkas, catatan_perubahan, diunggah_pada)
         VALUES (?,?,?,?,?,?,?,?)",
    )
    .bind(&meta.fw_version)
    .bind(kode)
    .bind(&meta.kanal)
    .bind(&sha)
    .bind(biner.len() as u64)
    .bind(&nama)
    .bind(&catatan)
    .bind(sekarang())
    .execute(db)
    .await?
    .last_insert_id();
    log::info!("registri: {} ({} byte, sha256 {sha}) kanal {}", meta.fw_version, biner.len(), meta.kanal);
    Ok(json!({ "id": id, "fw_version": meta.fw_version, "fw_version_code": kode, "sha256": sha, "ukuran_byte": biner.len() }))
}

pub async fn daftar(db: &MySqlPool) -> anyhow::Result<Value> {
    let baris = sqlx::query(
        "SELECT f.id, f.fw_version, f.fw_version_code, f.kanal, f.sha256, f.ukuran_byte, f.catatan_perubahan, f.diunggah_pada,
                (SELECT COUNT(*) FROM ota_kampanye k WHERE k.firmware_id = f.id) AS jumlah_kampanye
         FROM firmware f ORDER BY f.fw_version_code DESC, f.id DESC",
    )
    .fetch_all(db)
    .await?;
    let mut v = Vec::new();
    for r in baris {
        v.push(json!({
            "id": r.try_get::<u64, _>("id")?,
            "fw_version": r.try_get::<String, _>("fw_version")?,
            "fw_version_code": r.try_get::<u32, _>("fw_version_code")?,
            "kanal": r.try_get::<String, _>("kanal")?,
            "sha256": r.try_get::<String, _>("sha256")?,
            "ukuran_byte": r.try_get::<u64, _>("ukuran_byte")?,
            "catatan_perubahan": r.try_get::<Option<String>, _>("catatan_perubahan")?,
            "diunggah_pada": utc(r.try_get("diunggah_pada")?),
            "jumlah_kampanye": r.try_get::<i64, _>("jumlah_kampanye")?,
        }));
    }
    Ok(Value::Array(v))
}

fn sel(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Riwayat registri: satu baris per (firmware, kampanye, perangkat); firmware
/// yang belum pernah dikampanyekan tetap muncul satu baris.
pub async fn csv(db: &MySqlPool) -> anyhow::Result<String> {
    let baris = sqlx::query(
        "SELECT f.fw_version, f.fw_version_code, f.kanal, f.sha256, f.ukuran_byte, f.diunggah_pada,
                COALESCE(f.catatan_perubahan,'') AS catatan,
                COALESCE(k.campaign_id,'') AS campaign_id, COALESCE(k.skenario_uji,'') AS skenario_uji,
                CAST(COALESCE(k.sintetis, 0) AS SIGNED) AS sintetis, COALESCE(k.status,'') AS status_kampanye,
                k.dibuat_pada,
                COALESCE(kp.device_id,'') AS device_id, COALESCE(kp.hasil,'') AS hasil,
                COALESCE(kp.state,'') AS state_terakhir, COALESCE(kp.alasan,'') AS alasan,
                COALESCE(kp.fw_sebelum,'') AS fw_sebelum, COALESCE(kp.fw_sesudah,'') AS fw_sesudah,
                CAST(COALESCE(kp.chunk_diterima,0) AS SIGNED) AS chunk_diterima, CAST(COALESCE(kp.chunk_total,0) AS SIGNED) AS chunk_total,
                CAST(COALESCE(kp.mandek,0) AS SIGNED) AS mandek, kp.selesai_pada
         FROM firmware f
         LEFT JOIN ota_kampanye k ON k.firmware_id = f.id
         LEFT JOIN ota_kampanye_perangkat kp ON kp.campaign_id = k.campaign_id
         ORDER BY f.id, k.dibuat_pada, kp.device_id",
    )
    .fetch_all(db)
    .await?;
    let mut out = String::from(
        "fw_version,fw_version_code,kanal,sha256,ukuran_byte,diunggah_pada,catatan_perubahan,campaign_id,skenario_uji,sintetis,status_kampanye,kampanye_dibuat,device_id,hasil,state_terakhir,alasan,fw_sebelum,fw_sesudah,chunk_diterima,chunk_total,mandek,selesai_pada\n",
    );
    let fmt = |t: Option<chrono::NaiveDateTime>| t.map(|t| utc(t).to_rfc3339()).unwrap_or_default();
    for r in baris {
        let kolom = [
            r.try_get::<String, _>("fw_version")?,
            r.try_get::<u32, _>("fw_version_code")?.to_string(),
            r.try_get::<String, _>("kanal")?,
            r.try_get::<String, _>("sha256")?,
            r.try_get::<u64, _>("ukuran_byte")?.to_string(),
            fmt(r.try_get("diunggah_pada")?),
            r.try_get::<String, _>("catatan")?,
            r.try_get::<String, _>("campaign_id")?,
            r.try_get::<String, _>("skenario_uji")?,
            r.try_get::<i64, _>("sintetis")?.to_string(),
            r.try_get::<String, _>("status_kampanye")?,
            fmt(r.try_get("dibuat_pada")?),
            r.try_get::<String, _>("device_id")?,
            r.try_get::<String, _>("hasil")?,
            r.try_get::<String, _>("state_terakhir")?,
            r.try_get::<String, _>("alasan")?,
            r.try_get::<String, _>("fw_sebelum")?,
            r.try_get::<String, _>("fw_sesudah")?,
            r.try_get::<i64, _>("chunk_diterima")?.to_string(),
            r.try_get::<i64, _>("chunk_total")?.to_string(),
            r.try_get::<i64, _>("mandek")?.to_string(),
            fmt(r.try_get("selesai_pada")?),
        ];
        out.push_str(&kolom.iter().map(|k| sel(k)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    Ok(out)
}
