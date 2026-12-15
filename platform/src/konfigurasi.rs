//! konfigurasi.rs — seluruh pengaturan platform dibaca dari variabel lingkungan.
//!
//! Nilai rahasia (kata sandi MQTT, kata sandi basis data, token admin) TIDAK
//! pernah ditulis di kode maupun di berkas yang di-commit. Saat pengembangan,
//! nilainya dibaca dari `.env` (tercantum di .gitignore); contoh kosongnya ada
//! di `.env.contoh`. Lihat Bagian 17.1 panduan.

use std::env;

#[derive(Clone, Debug)]
pub struct Konfigurasi {
    pub database_url: String,

    pub mqtt_host: String,
    pub mqtt_port: u16,
    /// Berkas CA untuk TLS. Kosong = tanpa TLS (hanya untuk broker uji lokal).
    pub mqtt_ca_file: Option<String>,
    /// Identitas ingestion: hanya berlangganan.
    pub mqtt_user_ingest: Option<String>,
    pub mqtt_pass_ingest: Option<String>,
    /// Identitas server OTA: satu-satunya yang boleh terbit ke ota/offer & ota/chunk.
    pub mqtt_user_ota: Option<String>,
    pub mqtt_pass_ota: Option<String>,
    pub mqtt_client_prefix: String,

    pub api_addr: String,
    /// Token untuk endpoint yang mengubah keadaan (unggah firmware, kampanye,
    /// pendaftaran perangkat, pengakuan alarm). Kosong = endpoint tulis ditutup.
    pub admin_token: Option<String>,
    pub dasbor_dir: String,

    pub skema_path: String,
    pub batas_muatan_byte: usize,
    /// true = pesan dari device_id yang tidak terdaftar ditolak ke surat mati.
    pub wajib_terdaftar: bool,
    /// Jendela alarm aktif (menit) untuk butir D6.
    pub alarm_aktif_menit: i64,

    pub fw_dir: String,
    pub batas_firmware_byte: usize,
    pub ota_chunk_size_byte: u32,
    pub ota_laju_chunk_per_s: u32,
    pub ota_timeout_unduh_s: u32,
    pub ota_timeout_self_test_s: u32,
    pub ota_maks_putaran: u32,
    pub ota_jeda_putaran_s: u64,
}

fn opsional(nama: &str) -> Option<String> {
    env::var(nama).ok().filter(|s| !s.trim().is_empty())
}

fn angka<T: std::str::FromStr>(nama: &str, bawaan: T) -> T {
    env::var(nama).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(bawaan)
}

impl Konfigurasi {
    pub fn dari_lingkungan() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: env::var("DATABASE_URL")
                .map_err(|_| anyhow::anyhow!("DATABASE_URL belum diisi (lihat .env.contoh)"))?,
            mqtt_host: env::var("MQTT_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            mqtt_port: angka("MQTT_PORT", 1883),
            mqtt_ca_file: opsional("MQTT_CA_FILE"),
            mqtt_user_ingest: opsional("MQTT_USER_INGEST"),
            mqtt_pass_ingest: opsional("MQTT_PASS_INGEST"),
            mqtt_user_ota: opsional("MQTT_USER_OTA"),
            mqtt_pass_ota: opsional("MQTT_PASS_OTA"),
            mqtt_client_prefix: env::var("MQTT_CLIENT_PREFIX").unwrap_or_else(|_| "iot5-platform".into()),
            api_addr: env::var("API_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into()),
            admin_token: opsional("ADMIN_TOKEN"),
            dasbor_dir: env::var("DASBOR_DIR").unwrap_or_else(|_| "dasbor/dist".into()),
            skema_path: env::var("SKEMA_PATH").unwrap_or_else(|_| "skema/muatan_v1.0.json".into()),
            batas_muatan_byte: angka("BATAS_MUATAN_BYTE", 4096),
            wajib_terdaftar: angka("WAJIB_TERDAFTAR", 1u8) == 1,
            alarm_aktif_menit: angka("ALARM_AKTIF_MENIT", 10),
            fw_dir: env::var("FW_DIR").unwrap_or_else(|_| "data_firmware".into()),
            batas_firmware_byte: angka("BATAS_FIRMWARE_BYTE", 4 * 1024 * 1024), // slot OTA papan 5A (kontrak OTA §11)
            ota_chunk_size_byte: angka("OTA_CHUNK_SIZE_BYTE", 2048),
            ota_laju_chunk_per_s: angka("OTA_LAJU_CHUNK_PER_S", 20).max(1),
            ota_timeout_unduh_s: angka("OTA_TIMEOUT_UNDUH_S", 300),
            ota_timeout_self_test_s: angka("OTA_TIMEOUT_SELF_TEST_S", 90),
            ota_maks_putaran: angka("OTA_MAKS_PUTARAN", 3).max(1),
            ota_jeda_putaran_s: angka("OTA_JEDA_PUTARAN_S", 5),
        })
    }
}
