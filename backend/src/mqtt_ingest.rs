//! mqtt_ingest.rs — telinga backend: subscribe `enose/#` lalu serahkan tiap
//! pesan ke parser (models) dan penulis (db).
//!
//! Pola pikir: topic = "alamat", payload = "surat". Di sini kita hanya
//! membaca alamatnya untuk tahu surat model apa isinya, lalu menyerahkannya
//! ke penerjemah yang tepat. Reconnect otomatis kalau broker kedip.
//!
//! v2: kanal sesuai Kontrak v2 (docs/05 §4):
//!   enose/{daq}/measurement/start|stop · enose/{daq}/samples
//!   enose/{daq}/inference · enose/{daq}/telemetry · enose/{daq}/status

use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use tokio::time::{sleep, Duration};

use crate::{config::Config, db::Db, models::*};

pub async fn run(cfg: Config, db: Db) -> anyhow::Result<()> {
    let mut opts = MqttOptions::new(&cfg.mqtt_client_id, cfg.mqtt_host.clone(), cfg.mqtt_port);
    opts.set_keep_alive(Duration::from_secs(30));
    // Broker bergembok password (Azure): tunjukkan kredensial kalau disediakan;
    // tidak disediakan = sambung anonim (dev lokal, broker tanpa password).
    if let (Some(u), Some(p)) = (cfg.mqtt_user.clone(), cfg.mqtt_pass.clone()) {
        opts.set_credentials(u, p);
    }

    let (client, mut eventloop) = AsyncClient::new(opts, 10);
    client.subscribe("enose/#", QoS::AtLeastOnce).await?;
    log::info!("subscribe enose/# ✔ — menunggu pesan…");

    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Incoming::Publish(p))) => {
                // Satu pesan rusak TIDAK boleh membunuh backend → error cukup
                // dicatat (warn), loop jalan terus.
                if let Err(e) = handle(&db, &p.topic, &p.payload).await {
                    log::warn!("pesan {} diabaikan: {e:#}", p.topic);
                }
            }
            Ok(_) => {} // event lain (ConnAck, dsb.) — abaikan
            Err(e) => {
                // Broker mati/restart → tunggu lalu biarkan rumqttc menyambung ulang.
                log::error!("broker bermasalah: {e}; mencoba ulang dalam 3 dtk…");
                sleep(Duration::from_secs(3)).await;
            }
        }
    }
}

/// Router pesan: pecah topic `enose/{daq}/{kanal}[/sub]`.
async fn handle(db: &Db, topic: &str, payload: &[u8]) -> anyhow::Result<()> {
    let mut it = topic.split('/');
    let _enose = it.next(); // selalu "enose"
    let daq = it.next().unwrap_or("?"); // device_id si pengirim
    let channel = it.next().unwrap_or("?");
    let sub = it.next();

    match (channel, sub) {
        ("measurement", Some("start")) => {
            let m: MeasurementStart = serde_json::from_slice(payload)?;
            db.start_measurement(&m).await?;
            log::info!(
                "rekaman dibuka: {} (kopi {:?}, device {})",
                m.measurement_id, m.coffee_id, m.daq_id
            );
        }
        ("measurement", Some("stop")) => {
            let m: MeasurementStop = serde_json::from_slice(payload)?;
            db.stop_measurement(&m).await?;
            log::info!("rekaman ditutup: {}", m.measurement_id);
        }
        ("inference", None) => {
            let m: Inference = serde_json::from_slice(payload)?;
            // v2.1: tandai "degraded" kalau alat jujur bilang datanya belum
            // layak (modul: jangan tampilkan hasil sebelum stabil apa adanya).
            let degraded = m.quality.is_some_and(|q| {
                q.warmed_up == Some(false) || q.features_in_range == Some(false)
            });
            let tersimpan = db.record_inference(&m).await?;
            if tersimpan {
                log::info!(
                    "inferensi {}: {} ({:.1}%){}",
                    m.device_id,
                    m.prediction,
                    m.confidence * 100.0,
                    if degraded { " [DEGRADED]" } else { "" }
                );
            } else {
                log::info!(
                    "inferensi {}: seq {:?} duplikat → terserap (idempoten)",
                    m.device_id, m.seq
                );
            }
        }
        ("samples", None) => {
            let b: SamplesBatch = serde_json::from_slice(payload)?;
            // Peringatan dini evolusi skema: versi lebih baru dari yang kita
            // pahami? Parse tetap dicoba; field asing otomatis diabaikan serde.
            if let Some(v) = &b.schema {
                if v != SCHEMA_VER {
                    log::warn!("samples skema v{v} (backend paham v{SCHEMA_VER}) — parse sebisanya");
                }
            }
            let n = db.insert_samples(&b).await?;
            log::info!("samples rekaman {}: +{n} baris", b.measurement_id);
        }
        ("telemetry", None) => {
            let m: Telemetry = serde_json::from_slice(payload)?;
            db.record_telemetry(&m).await?;
        }
        ("status", None) => {
            // Retained + LWT juga mendarat di sini — satu handler untuk semua.
            let st: Status = serde_json::from_slice(payload)?;
            db.device_seen_ip(&st.device_id, st.fw_version.as_deref(), st.ip.as_deref(), st.online)
                .await?;
            log::info!(
                "status {} → online={} fw={:?}",
                st.device_id, st.online, st.fw_version
            );
        }
        // --- B8-OTA (docs/13) ---
        ("ota", Some("assigned")) => {
            // Terbitan milik cloud sendiri (retained) — bukan data alat; lewati.
            log::debug!("ota/assigned milik cloud — diabaikan oleh ingest");
        }
        ("ota", Some("state")) => {
            let m: OtaStateMsg = serde_json::from_slice(payload)?;
            let detail = m
                .error
                .clone()
                .or(m.reason.clone());
            let ada = db
                .ota_update_state(daq, &m.state, m.progress_pct.unwrap_or(0), detail.as_deref())
                .await?;
            if m.state == "success" {
                if let Some(v) = &m.fw_version {
                    db.ota_mark_fw(daq, v).await?;
                }
            }
            log::info!(
                "OTA {} → {}{}{}",
                daq,
                m.state,
                m.progress_pct.map(|p| format!(" {p}%")).unwrap_or_default(),
                if ada { "" } else { " (tanpa assignment?)" }
            );
        }
        // Topic asing di bawah enose/ (mis. kanal baru Kelas A) → abaikan
        // dengan tenang; forward-compatibility namanya.
        _ => {
            log::debug!("topic tak dikenal, dilewati: {topic}");
        }
    }
    Ok(())
}
