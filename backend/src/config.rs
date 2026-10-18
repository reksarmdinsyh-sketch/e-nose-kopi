//! config.rs — semua konfigurasi hidup di SATU struct.
//! Sumber nilai: file `.env` saat dev, environment variable mesin saat produksi.
//! Pola "12-factor app": kode sama, konfigurasi beda per lingkungan.

use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub db_url: String,
    pub mqtt_host: String,
    pub mqtt_port: u16,
    pub mqtt_client_id: String,
    // Kredensial broker (B7, Azure): kosong = anonim (dev lokal),
    // terisi = broker yang digembok password (produksi).
    pub mqtt_user: Option<String>,
    pub mqtt_pass: Option<String>,
    pub api_addr: String,
    /// Folder penyimpanan paket firmware OTA (B8).
    pub ota_dir: String,
    /// Alamat publik backend untuk diberitahukan KE ALAT (dipakai menyusun
    /// URL unduhan .bin di topik ota/assigned). Produksi: http://IP:8080.
    pub public_base_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        // Muat .env kalau ada; kalau tidak ada tidak apa-apa (pakai env asli).
        dotenvy::dotenv().ok();

        Ok(Self {
            // Wajib ada — backend tanpa DB tidak berguna.
            db_url: env::var("DATABASE_URL")
                .map_err(|_| anyhow::anyhow!("DATABASE_URL belum diisi di .env"))?,
            // Default masuk akal untuk dev lokal.
            mqtt_host: env::var("MQTT_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            mqtt_port: env::var("MQTT_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1883),
            mqtt_client_id: env::var("MQTT_CLIENT_ID")
                .unwrap_or_else(|_| "enose-backend".into()),
            mqtt_user: env::var("MQTT_USER").ok().filter(|s| !s.is_empty()),
            mqtt_pass: env::var("MQTT_PASS").ok().filter(|s| !s.is_empty()),
            // Alamat REST API. 127.0.0.1 = hanya laptop ini (aman untuk dev);
            // 0.0.0.0 = terima dari jaringan/Azure (diatur saat deploy).
            api_addr: env::var("API_ADDR")
                .unwrap_or_else(|_| "127.0.0.1:8080".into()),
            // B8-OTA: gudang .bin + alamat tampil untuk alat (lihat docs/13).
            ota_dir: env::var("OTA_DIR").unwrap_or_else(|_| "ota-files".into()),
            public_base_url: env::var("PUBLIC_BASE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8080".into()),
        })
    }
}
