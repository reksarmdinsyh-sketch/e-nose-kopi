//! laporan.rs — unduh laporan otomatis (PDF) langsung dari dasbor.
//!
//! GET /api/laporan.pdf?awal=<UTC>&akhir=<UTC>
//!
//! Menjalankan rantai laporan_otomatis/jalankan.sh yang SAMA dengan laporan resmi
//! (kueri → statistik → gnuplot → nilai.tex → pdflatex), tetapi di salinan
//! direktori sementara agar berkas perantara laporan resmi tidak tertimpa.
//! Endpoint ini hanya membaca basis data, jadi terbuka tanpa token; untuk
//! menjaga beban server hanya satu laporan dibangkitkan pada satu waktu dan
//! periode dibatasi.

use std::path::{Path as JalurFs, PathBuf};
use std::sync::OnceLock;
use std::time::Duration as Lama;

use axum::{
    extract::Query,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde::Deserialize;
use tokio::sync::Mutex;

const MAKS_HARI: i64 = 31;
const BATAS_WAKTU_S: u64 = 300;
const ISI_DISALIN: [&str; 5] = ["jalankan.sh", "gnuplot", "query", "templat", "tools"];

fn kunci() -> &'static Mutex<()> {
    static K: OnceLock<Mutex<()>> = OnceLock::new();
    K.get_or_init(|| Mutex::new(()))
}

#[derive(Deserialize)]
pub struct QLaporan {
    awal: Option<String>,
    akhir: Option<String>,
}

/// Terima `YYYY-MM-DD` atau `YYYY-MM-DDTHH:MM[:SS]Z`; kembalikan waktu UTC.
/// Tanggal saja untuk `akhir` berarti sampai akhir hari itu (sama dengan agregasi.py).
fn urai_waktu(s: &str, akhir: bool) -> Option<NaiveDateTime> {
    let s = s.trim();
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        let t = d.and_hms_opt(0, 0, 0)?;
        return Some(if akhir { t + chrono::Duration::days(1) } else { t });
    }
    DateTime::parse_from_rfc3339(s).ok().map(|t| t.with_timezone(&Utc).naive_utc())
}

fn salah(p: impl Into<String>) -> Response {
    (StatusCode::BAD_REQUEST, p.into()).into_response()
}

fn salin(dari: &JalurFs, ke: &JalurFs) -> std::io::Result<()> {
    if dari.is_dir() {
        std::fs::create_dir_all(ke)?;
        for e in std::fs::read_dir(dari)? {
            let e = e?;
            let nama = e.file_name();
            if nama == "__pycache__" {
                continue;
            }
            salin(&e.path(), &ke.join(nama))?;
        }
    } else {
        std::fs::copy(dari, ke)?;
    }
    Ok(())
}

pub async fn unduh_laporan(Query(q): Query<QLaporan>) -> Response {
    let (Some(a), Some(b)) = (q.awal.as_deref(), q.akhir.as_deref()) else {
        return salah("parameter awal dan akhir wajib diisi (UTC, mis. 2026-12-19T13:00:00Z)");
    };
    let (Some(awal), Some(akhir)) = (urai_waktu(a, false), urai_waktu(b, true)) else {
        return salah("format waktu tidak sah; pakai YYYY-MM-DD atau YYYY-MM-DDTHH:MM:SSZ");
    };
    if akhir <= awal {
        return salah("akhir harus sesudah awal");
    }
    if akhir - awal > chrono::Duration::days(MAKS_HARI) {
        return salah(format!("periode maksimum {MAKS_HARI} hari"));
    }

    let Ok(_giliran) = kunci().try_lock() else {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "laporan lain sedang dibuat; coba lagi sekitar satu menit lagi",
        )
            .into_response();
    };

    let sumber = PathBuf::from(std::env::var("LAPORAN_DIR").unwrap_or_else(|_| "../laporan_otomatis".into()));
    let kerja = std::env::temp_dir().join(format!("iot5_laporan_{}", Utc::now().format("%Y%m%dT%H%M%S%f")));
    let fmt = |t: NaiveDateTime| t.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let (awal_s, akhir_s) = (fmt(awal), fmt(akhir));

    let hasil = bangkitkan(&sumber, &kerja, &awal_s, &akhir_s).await;
    let _ = tokio::fs::remove_dir_all(&kerja).await;

    match hasil {
        Ok(pdf) => {
            let nama = format!(
                "laporan_otomatis_{}_{}.pdf",
                awal.format("%Y%m%dT%H%MZ"),
                akhir.format("%Y%m%dT%H%MZ")
            );
            (
                [
                    (header::CONTENT_TYPE, "application/pdf".to_string()),
                    (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{nama}\"")),
                    (header::CACHE_CONTROL, "no-store".to_string()),
                ],
                pdf,
            )
                .into_response()
        }
        Err(e) => {
            log::error!("laporan {awal_s}..{akhir_s}: {e:#}");
            (StatusCode::INTERNAL_SERVER_ERROR, format!("laporan gagal dibuat: {e}")).into_response()
        }
    }
}

async fn bangkitkan(sumber: &JalurFs, kerja: &JalurFs, awal: &str, akhir: &str) -> anyhow::Result<Vec<u8>> {
    {
        let (s, k) = (sumber.to_path_buf(), kerja.to_path_buf());
        tokio::task::spawn_blocking(move || -> std::io::Result<()> {
            std::fs::create_dir_all(&k)?;
            for n in ISI_DISALIN {
                salin(&s.join(n), &k.join(n))?;
            }
            Ok(())
        })
        .await??;
    }

    let anak = tokio::process::Command::new("bash")
        .arg(kerja.join("jalankan.sh"))
        .arg(awal)
        .arg(akhir)
        .current_dir(kerja)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let keluar = tokio::time::timeout(Lama::from_secs(BATAS_WAKTU_S), anak.wait_with_output())
        .await
        .map_err(|_| anyhow::anyhow!("melewati batas waktu {BATAS_WAKTU_S} s"))??;

    if !keluar.status.success() {
        // Log pembangkitan ada di hasil/log_pembangkitan_*.txt; ekornya dicatat ke log server.
        if let Ok(mut rd) = std::fs::read_dir(kerja.join("hasil")) {
            while let Some(Ok(e)) = rd.next() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with("log_pembangkitan_") {
                    let isi = std::fs::read_to_string(e.path()).unwrap_or_default();
                    let ekor: Vec<&str> = isi.lines().rev().take(25).collect();
                    log::error!("ekor log laporan:\n{}", ekor.into_iter().rev().collect::<Vec<_>>().join("\n"));
                }
            }
        }
        anyhow::bail!("rantai laporan berhenti dengan galat (lihat log platform)");
    }

    let mut rd = tokio::fs::read_dir(kerja.join("hasil")).await?;
    while let Some(e) = rd.next_entry().await? {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.starts_with("laporan_") && n.ends_with(".pdf") {
            return Ok(tokio::fs::read(e.path()).await?);
        }
    }
    anyhow::bail!("PDF tidak ditemukan setelah rantai selesai")
}
