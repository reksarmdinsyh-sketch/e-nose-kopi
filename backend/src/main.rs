//! main.rs — "kabel utama" backend E-Nose Kopi.
//! Tugas file ini HANYA merangkai: baca konfigurasi -> sambung MySQL ->
//! jalankan DUA layanan berdampingan:
//!   1) mqtt_ingest = pintu masuk (kuping ke broker MQTT)
//!   2) api         = pintu keluar (REST: JSON/CSV/PDF untuk dunia luar)
//! Logika bisnis tidak tinggal di sini (lihat modul).
//!
//! Menjalankan:  cargo run   (butuh .env; broker Mosquitto & MySQL sudah hidup)

mod api;
mod config;
mod db;
mod models;
mod mqtt_ingest;
mod ota;
mod report;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // PENTING: .env harus dimuat SEBELUM logger menyala — kalau tidak,
    // RUST_LOG di .env tidak pernah dibaca env_logger.
    dotenvy::dotenv().ok();

    // logger membaca RUST_LOG dari .env (default info)
    env_logger::init();

    let cfg = config::Config::from_env()?;
    log::info!(
        "backend E-Nose Kopi menyala — broker {}:{}",
        cfg.mqtt_host, cfg.mqtt_port
    );

    // Gagal connect MySQL = backend memang tidak boleh hidup (fail-fast).
    let db = db::Db::connect(&cfg.db_url).await?;
    log::info!("MySQL tersambung ✔");

    // B8-OTA: gudang paket firmware harus ada sebelum API menyala.
    tokio::fs::create_dir_all(&cfg.ota_dir).await?;
    log::info!("gudang OTA siap di ./{} ✔", cfg.ota_dir);
    let ota_handle = ota::spawn_publisher(&cfg);

    // Dua layanan jalan bersamaan; kalau salah satu mati, backend ikut mati
    // (try_join) — lebih baik teriak jelas daripada setengah hidup.
    tokio::try_join!(
        mqtt_ingest::run(cfg.clone(), db.clone()),
        api::serve(cfg.api_addr.clone(), db, ota_handle),
    )?;
    Ok(())
}
