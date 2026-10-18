//! ota.rs — jalur B8: toko firmware di cloud kita (pengganti ThingsBoard).
//! Dua peran:
//!   1) `spawn_publisher` → klien MQTT kedua (id "…-ota-admin") yang tugasnya
//!      MENERBITKAN topik retained `enose/<id>/ota/assigned` — papan
//!      pengumuman tertempel agar alat yang baru nyala langsung melihat
//!      versi yang ditugaskan untuknya. (Klien pertama kan hanya subscribe.)
//!   2) `publish_assigned` → menyusun payload kontrak (docs/13) dan mempublish.
//!
//! rumqttc mewajibkan eventloop dipoll terus supaya perintah publish benar-
//! benar terkirim — maka klien ini punya task poller latar belakang sendiri.

use rumqttc::{AsyncClient, MqttOptions, QoS};
use std::time::Duration;

use crate::{config::Config, db::OtaPackageRow};

/// Pegangan yang dibawa AppState: klien publish + alamat publik untuk URL.
#[derive(Clone)]
pub struct OtaHandle {
    pub client: AsyncClient,
    pub public_base_url: String,
}

/// Buat klien MQTT kedua khusus menerbitkan assigned; poller dipasang spawn.
pub fn spawn_publisher(cfg: &Config) -> OtaHandle {
    let mut opts = MqttOptions::new(
        format!("{}-ota-admin", cfg.mqtt_client_id),
        cfg.mqtt_host.clone(),
        cfg.mqtt_port,
    );
    opts.set_keep_alive(Duration::from_secs(30));
    if let (Some(u), Some(p)) = (cfg.mqtt_user.clone(), cfg.mqtt_pass.clone()) {
        opts.set_credentials(u, p);
    }
    let (client, mut ev) = AsyncClient::new(opts, 10);
    tokio::spawn(async move {
        loop {
            if let Err(e) = ev.poll().await {
                log::error!("ota-publisher putus dari broker: {e}; sambung ulang 3 dtk…");
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    });
    OtaHandle {
        client,
        public_base_url: cfg.public_base_url.clone(),
    }
}

/// Susun payload JSON kontrak (docs/13 §2.1) dari baris paket di DB.
pub fn assigned_payload(pkg: &OtaPackageRow, public_base_url: &str) -> serde_json::Value {
    serde_json::json!({
        "schema": "2.1",
        "fw_title": pkg.fw_title,
        "fw_version": pkg.fw_version,
        "size": pkg.size_bytes,
        "crc32": pkg.crc32,
        "url": format!("{}/ota/pkg/{}.bin", public_base_url.trim_end_matches('/'), pkg.id),
        "assigned_ts": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
    })
}

/// Terbitkan assigned ke alat (retained, QoS1) sesuai docs/13 §2.1.
pub async fn publish_assigned(
    h: &OtaHandle,
    device_id: &str,
    pkg: &OtaPackageRow,
) -> anyhow::Result<()> {
    let topic = format!("enose/{device_id}/ota/assigned");
    let payload = serde_json::to_vec(&assigned_payload(pkg, &h.public_base_url))?;
    h.client
        .publish(&topic, QoS::AtLeastOnce, true, payload)
        .await?;
    log::info!("OTA assigned → {topic} ({} v{}, {} byte)", pkg.fw_title, pkg.fw_version, pkg.size_bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_assigned_sesuai_kontrak() {
        let pkg = OtaPackageRow {
            id: 3,
            fw_title: "coffee-enose".into(),
            fw_version: "2.2.0".into(),
            notes: None,
            size_bytes: 619520,
            crc32: "571b2cae".into(),
            sha256: "a".repeat(64),
            file_name: "fw.bin".into(),
            uploaded_at: chrono::NaiveDate::from_ymd_opt(2026, 10, 1)
                .unwrap()
                .and_hms_opt(9, 0, 0)
                .unwrap(),
        };
        let p = assigned_payload(&pkg, "http://85.211.192.117:8080/");
        assert_eq!(p["fw_version"], "2.2.0");
        assert_eq!(p["size"], 619520);
        assert_eq!(p["crc32"], "571b2cae");
        assert_eq!(p["url"], "http://85.211.192.117:8080/ota/pkg/3.bin");
        assert_eq!(p["schema"], "2.1");
    }

    #[test]
    fn sidik_jari_paket_dihitung_benar() {
        // CRC32 IEEE atas byte "hello" adalah 0x3610a686 (nilai referensi umum);
        // SHA-256 "hello" punya digest terkenal — dua-duanya diverifikasi.
        let data = b"hello";
        assert_eq!(format!("{:08x}", crc32fast::hash(data)), "3610a686");
        let sha = {
            use sha2::Digest;
            format!("{:x}", sha2::Sha256::digest(data))
        };
        assert_eq!(
            sha,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }
}
