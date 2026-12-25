//! main.rs — platform IoT5 Kelas 5C.
//!
//! Merangkai tiga layanan dalam satu proses:
//!   1. ingestion  : langganan telemetri/kejadian/status → validasi → basis data
//!   2. ota_server : registri, kampanye, pengirim potongan, pemindai mandek
//!   3. api        : REST untuk dasbor + berkas statis dasbor
//!
//! Menjalankan: `cargo run --release` di folder platform/ (butuh .env, lihat
//! .env.contoh). Skema basis data: basisdata/skema.sql.

#[path = "../ingestion/mod.rs"]
mod ingestion;
#[path = "../ota_server/mod.rs"]
mod ota_server;

mod api;
mod konfigurasi;
mod laporan;
mod umum;

use std::time::Duration;

use rumqttc::{MqttOptions, TlsConfiguration, Transport};

/// Opsi MQTT bersama untuk kedua identitas (ingestion & server OTA).
pub fn opsi_mqtt(
    cfg: &konfigurasi::Konfigurasi,
    peran: &str,
    user: Option<String>,
    pass: Option<String>,
) -> anyhow::Result<MqttOptions> {
    let mut o = MqttOptions::new(format!("{}-{peran}", cfg.mqtt_client_prefix), cfg.mqtt_host.clone(), cfg.mqtt_port);
    o.set_keep_alive(Duration::from_secs(30));
    // Muatan > batas kontrak tetap harus DITERIMA agar dapat dicatat di surat
    // mati (V6). Tanpa ini rumqttc memutus sambungan pada paket besar.
    o.set_max_packet_size(1024 * 1024, 1024 * 1024);
    if let (Some(u), Some(p)) = (user, pass) {
        o.set_credentials(u, p);
    }
    if let Some(ca) = &cfg.mqtt_ca_file {
        let ca = std::fs::read(ca).map_err(|e| anyhow::anyhow!("MQTT_CA_FILE {ca}: {e}"))?;
        o.set_transport(Transport::Tls(TlsConfiguration::Simple {
            ca,
            alpn: None,
            client_auth: None,
        }));
    }
    Ok(o)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let cfg = konfigurasi::Konfigurasi::dari_lingkungan()?;
    log::info!(
        "platform IoT5 {} — broker {}:{}{}, kontrak v1.0",
        env!("CARGO_PKG_VERSION"),
        cfg.mqtt_host,
        cfg.mqtt_port,
        if cfg.mqtt_ca_file.is_some() { " (TLS)" } else { " (TANPA TLS)" }
    );
    if cfg.admin_token.is_none() {
        log::warn!("ADMIN_TOKEN kosong: endpoint tulis (unggah firmware, kampanye) DITUTUP");
    }

    let db = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&cfg.database_url)
        .await?;
    sqlx::query("SELECT versi FROM versi_skema_db WHERE versi = 1")
        .fetch_one(&db)
        .await
        .map_err(|e| anyhow::anyhow!("skema basis data belum diterapkan (basisdata/skema.sql): {e}"))?;
    log::info!("basis data siap");

    tokio::fs::create_dir_all(&cfg.fw_dir).await?;
    let ota = ota_server::OtaServer::mulai(db.clone(), cfg.clone())?;
    let ingest = ingestion::Ingestion::baru(db.clone(), cfg.clone(), ota.clone())?;
    log::info!("skema validasi dimuat dari {}", cfg.skema_path);

    let negara = api::Negara {
        db,
        cfg,
        ota,
        ingest: ingest.clone(),
    };
    tokio::select! {
        r = ingest.jalankan() => r?,
        r = api::layani(negara) => r?,
        _ = tokio::signal::ctrl_c() => log::info!("berhenti (Ctrl-C)"),
    }
    Ok(())
}
