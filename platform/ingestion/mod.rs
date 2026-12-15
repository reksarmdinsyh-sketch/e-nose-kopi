//! ingestion — layanan langganan, penguraian, validasi, deduplikasi, simpan.
//!
//! Alur satu pesan (Gambar 11.1 panduan):
//!   broker → validasi skema (validasi.rs) → [gagal] surat mati
//!          → perangkat terdaftar? → [tidak] surat mati
//!          → V8 rentang (rentang.rs) → INSERT dengan UNIQUE (device_id, msg_id)
//!          → [duplikat] penghitung duplikat  /  [baru] penghitung diterima
//!          → perbarui keadaan perangkat (D1, D2) → umpan balik ke server OTA
//!
//! Perbaikan dari versi lama: setiap kali ConnAck diterima (termasuk setelah
//! broker restart), langganan DIPASANG ULANG. Versi lama hanya berlangganan
//! sekali saat start, sehingga setelah broker putus backend tersambung lagi
//! tetapi tidak menerima apa pun sampai di-restart manual.

pub mod rentang;
pub mod validasi;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::NaiveDateTime;
use rumqttc::{AsyncClient, Event, Incoming, QoS};
use serde_json::Value;
use sqlx::MySqlPool;

use crate::konfigurasi::Konfigurasi;
use crate::ota_server::OtaServer;
use crate::umum::{bersihkan_teks, jam_bulat, sekarang, urai_ts};
use validasi::{Jenis, Tolak, Topik, Validator, VERSI_DIHARAPKAN};

/// Langganan platform. ota/offer dan ota/chunk sengaja TIDAK dilanggani:
/// itu terbitan server OTA sendiri dan volumenya besar.
pub const LANGGANAN: &[&str] = &[
    "iot5/+/+/telemetry/+",
    "iot5/+/+/event/+",
    "iot5/+/+/state/+",
    "iot5/+/+/ota/status",
    "iot5/+/+/ota/ack",
];

pub struct Ingestion {
    db: MySqlPool,
    cfg: Konfigurasi,
    validator: Validator,
    ota: Arc<OtaServer>,
    pub terhubung: Arc<AtomicBool>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Hasil {
    Diterima,
    Duplikat,
    UlangRetained,
    Ditolak(&'static str),
}

/// Medan inti yang sudah diurai, dipakai semua tabel muatan.
struct Inti<'a> {
    t: &'a Topik,
    msg_id: &'a str,
    schema_version: &'a str,
    ts_perangkat: NaiveDateTime,
    ts_sync: bool,
    ts_terima: NaiveDateTime,
    ts_efektif: NaiveDateTime,
    uptime_ms: u64,
    fw_version: Option<&'a str>,
    mode: Option<&'a str>,
    synthetic: bool,
}

fn s<'a>(m: &'a Value, k: &str) -> Option<&'a str> {
    m.get(k).and_then(Value::as_str)
}

fn json_teks(m: &Value, k: &str) -> Option<String> {
    match m.get(k) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.to_string()),
    }
}

fn bangun_inti<'a>(t: &'a Topik, m: &'a Value, terima: NaiveDateTime) -> Inti<'a> {
    let ts_perangkat = urai_ts(s(m, "ts").unwrap_or_default()).unwrap_or(terima);
    let ts_sync = m["ts_sync"].as_bool().unwrap_or(false);
    // Pesan wasiat disusun saat sambung → ts-nya basi; pakai waktu terima.
    let wasiat = t.jenis == Jenis::Online && s(m, "alasan") == Some("will");
    let ts_efektif = if ts_sync && !wasiat { ts_perangkat } else { terima };
    Inti {
        t,
        msg_id: s(m, "msg_id").unwrap_or_default(),
        schema_version: s(m, "schema_version").unwrap_or_default(),
        ts_perangkat,
        ts_sync,
        ts_terima: terima,
        ts_efektif,
        uptime_ms: m["uptime_ms"].as_u64().unwrap_or(0),
        fw_version: s(m, "fw_version"),
        mode: s(m, "mode"),
        synthetic: m["synthetic"].as_bool().unwrap_or(false),
    }
}

impl Ingestion {
    pub fn baru(db: MySqlPool, cfg: Konfigurasi, ota: Arc<OtaServer>) -> anyhow::Result<Arc<Self>> {
        let validator = Validator::muat(&cfg.skema_path)?;
        Ok(Arc::new(Self {
            db,
            cfg,
            validator,
            ota,
            terhubung: Arc::new(AtomicBool::new(false)),
        }))
    }

    pub async fn jalankan(self: Arc<Self>) -> anyhow::Result<()> {
        let mut opsi = crate::opsi_mqtt(&self.cfg, "ingest", self.cfg.mqtt_user_ingest.clone(), self.cfg.mqtt_pass_ingest.clone())?;
        // Sesi persisten: pesan QoS 1 yang terbit saat platform mati diantrekan
        // broker dan dikirim saat platform tersambung lagi.
        opsi.set_clean_session(false);
        let (client, mut ev) = AsyncClient::new(opsi, 100);
        loop {
            match ev.poll().await {
                Ok(Event::Incoming(Incoming::ConnAck(_))) => {
                    for f in LANGGANAN {
                        if let Err(e) = client.try_subscribe(*f, QoS::AtLeastOnce) {
                            log::error!("gagal berlangganan {f}: {e}");
                        }
                    }
                    self.terhubung.store(true, Ordering::Relaxed);
                    log::info!("ingestion tersambung; berlangganan {} pola topik", LANGGANAN.len());
                }
                Ok(Event::Incoming(Incoming::Publish(p))) => {
                    let h = self.proses(&p.topic, &p.payload, p.retain).await;
                    log::debug!("{} → {h:?}", p.topic);
                }
                Ok(_) => {}
                Err(e) => {
                    self.terhubung.store(false, Ordering::Relaxed);
                    log::error!("ingestion putus dari broker: {e}; sambung ulang 3 dtk");
                    tokio::time::sleep(Duration::from_secs(3)).await;
                }
            }
        }
    }

    /// Proses satu pesan. Tidak pernah panik; galat basis data dicatat di log.
    pub async fn proses(&self, topik: &str, muatan: &[u8], retained: bool) -> Hasil {
        match self.proses_inti(topik, muatan, retained).await {
            Ok(h) => h,
            Err(e) => {
                log::error!("gagal memproses {topik}: {e:#}");
                Hasil::Ditolak("galat_internal")
            }
        }
    }

    async fn proses_inti(&self, topik: &str, muatan: &[u8], retained: bool) -> anyhow::Result<Hasil> {
        let terima = sekarang();
        let (t, m) = match self.validator.periksa(topik, muatan, self.cfg.batas_muatan_byte) {
            Ok(x) => x,
            Err(tolak) => return self.tolak(topik, muatan, terima, tolak).await,
        };

        // V5b — perangkat harus terdaftar, dengan tenant yang sama.
        if let Some(tolak) = self.cek_terdaftar(&t).await? {
            return self.tolak(topik, muatan, terima, tolak).await;
        }

        let inti = bangun_inti(&t, &m, terima);
        let luar = rentang::periksa(t.jenis, &m);

        let simpan = self.simpan(&inti, &m, &luar).await;
        match simpan {
            Ok(()) => {}
            Err(e) if e.as_database_error().is_some_and(|d| d.is_unique_violation()) => {
                // V7 — duplikat QoS 1. Pesan retained yang dikirim ulang broker
                // saat platform menyambung bukan pesan baru dari perangkat,
                // jadi tidak dihitung sebagai duplikat.
                if retained {
                    return Ok(Hasil::UlangRetained);
                }
                self.hitung(&t.device_id, terima, Hasil::Duplikat).await?;
                return Ok(Hasil::Duplikat);
            }
            Err(e) => return Err(e.into()),
        }
        self.hitung(&t.device_id, terima, Hasil::Diterima).await?;
        self.perbarui_perangkat(&inti, &m).await?;

        match t.jenis {
            Jenis::OtaStatus => self.ota.saat_status(&t.device_id, &m).await?,
            Jenis::OtaAck => self.ota.saat_ack(&t.device_id, &m).await?,
            _ => {}
        }
        Ok(Hasil::Diterima)
    }

    async fn cek_terdaftar(&self, t: &Topik) -> anyhow::Result<Option<Tolak>> {
        if !self.cfg.wajib_terdaftar {
            return Ok(None);
        }
        let tenant: Option<String> = sqlx::query_scalar("SELECT tenant FROM perangkat WHERE device_id = ?")
            .bind(&t.device_id)
            .fetch_optional(&self.db)
            .await?;
        let alasan = match tenant {
            None => Some(format!("device_id {} belum terdaftar", t.device_id)),
            Some(x) if x != t.tenant => Some(format!("tenant topik {} ≠ tenant terdaftar {x}", t.tenant)),
            _ => None,
        };
        Ok(alasan.map(|r| Tolak {
            alasan: "perangkat_tidak_terdaftar",
            rincian: r,
            tenant: Some(t.tenant.clone()),
            device_id: Some(t.device_id.clone()),
        }))
    }

    /// Proses ulang satu pesan surat mati dengan skema yang berlaku SEKARANG.
    ///
    /// Memakai validator, pemeriksaan pendaftaran, V8 rentang, dan INSERT yang
    /// sama dengan jalur langsung, dengan `ts_terima` = waktu terima ASLI pesan
    /// (latensi tetap benar). Sengaja TIDAK: menulis surat mati baru, mengubah
    /// penghitung penerimaan (riwayat saat tiba tetap "ditolak"), memperbarui
    /// keadaan perangkat (D1/D2), atau meneruskan ke server OTA — pesannya lama.
    /// `tulis = false`: hanya periksa (uji kering).
    pub async fn proses_ulang(
        &self,
        topik: &str,
        muatan: &[u8],
        terima: NaiveDateTime,
        tulis: bool,
    ) -> anyhow::Result<Result<Hasil, Tolak>> {
        let (t, m) = match self.validator.periksa(topik, muatan, self.cfg.batas_muatan_byte) {
            Ok(x) => x,
            Err(tolak) => return Ok(Err(tolak)),
        };
        if let Some(tolak) = self.cek_terdaftar(&t).await? {
            return Ok(Err(tolak));
        }
        if !tulis {
            return Ok(Ok(Hasil::Diterima));
        }
        let inti = bangun_inti(&t, &m, terima);
        let luar = rentang::periksa(t.jenis, &m);
        match self.simpan(&inti, &m, &luar).await {
            Ok(()) => Ok(Ok(Hasil::Diterima)),
            Err(e) if e.as_database_error().is_some_and(|d| d.is_unique_violation()) => Ok(Ok(Hasil::Duplikat)),
            Err(e) => Err(e.into()),
        }
    }

    async fn tolak(&self, topik: &str, muatan: &[u8], terima: NaiveDateTime, t: Tolak) -> anyhow::Result<Hasil> {
        let mut topik_simpan = topik.to_string();
        topik_simpan.truncate(255);
        let mut rincian = t.rincian.clone();
        rincian.truncate(500);
        sqlx::query(
            "INSERT INTO surat_mati (ts_terima, topik, tenant, device_id, alasan, rincian, versi_skema_diharapkan, ukuran_byte, muatan_utuh)
             VALUES (?,?,?,?,?,?,?,?,?)",
        )
        .bind(terima)
        .bind(&topik_simpan)
        .bind(&t.tenant)
        .bind(&t.device_id)
        .bind(t.alasan)
        .bind(&rincian)
        .bind(VERSI_DIHARAPKAN)
        .bind(muatan.len() as u32)
        .bind(muatan)
        .execute(&self.db)
        .await?;
        self.hitung(t.device_id.as_deref().unwrap_or("-"), terima, Hasil::Ditolak(t.alasan)).await?;
        log::warn!("DITOLAK {topik}: {} ({})", t.alasan, t.rincian);
        Ok(Hasil::Ditolak(t.alasan))
    }

    async fn hitung(&self, device_id: &str, terima: NaiveDateTime, h: Hasil) -> anyhow::Result<()> {
        let (d, t, u) = match h {
            Hasil::Diterima => (1, 0, 0),
            Hasil::Ditolak(_) => (0, 1, 0),
            Hasil::Duplikat => (0, 0, 1),
            Hasil::UlangRetained => return Ok(()),
        };
        sqlx::query(
            "INSERT INTO penghitung_penerimaan (jam, device_id, masuk, diterima, ditolak, duplikat) VALUES (?,?,1,?,?,?)
             ON DUPLICATE KEY UPDATE masuk = masuk + 1, diterima = diterima + VALUES(diterima),
               ditolak = ditolak + VALUES(ditolak), duplikat = duplikat + VALUES(duplikat)",
        )
        .bind(jam_bulat(terima))
        .bind(device_id)
        .bind(d)
        .bind(t)
        .bind(u)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn simpan(&self, i: &Inti<'_>, m: &Value, luar: &[String]) -> Result<(), sqlx::Error> {
        let di_luar = !luar.is_empty();
        let mut catatan = luar.join("; ");
        catatan.truncate(255);
        let catatan = (!catatan.is_empty()).then_some(catatan);

        macro_rules! inti_perangkat {
            ($q:expr) => {
                $q.bind(&i.t.device_id)
                    .bind(&i.t.tenant)
                    .bind(i.msg_id)
                    .bind(i.schema_version)
                    .bind(i.ts_perangkat)
                    .bind(i.ts_sync)
                    .bind(i.ts_terima)
                    .bind(i.ts_efektif)
                    .bind(i.uptime_ms)
                    .bind(i.fw_version)
                    .bind(i.mode)
                    .bind(i.synthetic)
            };
        }
        const KOLOM: &str = "device_id, tenant, msg_id, schema_version, ts_perangkat, ts_sync, ts_terima, ts_efektif, uptime_ms, fw_version, mode, synthetic";

        match i.t.jenis {
            Jenis::Inferensi => {
                let q = format!(
                    "INSERT INTO telemetri_inferensi ({KOLOM}, di_luar_rentang, catatan_rentang, model_id, model_sha256, tugas,
                       label, label_idx, skor, nilai, nilai_satuan, latensi_inferensi_us, sumber_cuplikan)
                     VALUES (?,?,?,?,?,?,?,?,?,?,?,?, ?,?,?,?,?, ?,?,?,?,?,?,?)"
                );
                inti_perangkat!(sqlx::query(&q))
                    .bind(di_luar)
                    .bind(&catatan)
                    .bind(s(m, "model_id"))
                    .bind(s(m, "model_sha256"))
                    .bind(s(m, "tugas"))
                    .bind(s(m, "label"))
                    .bind(m["label_idx"].as_u64().map(|x| x as u32))
                    .bind(json_teks(m, "skor"))
                    .bind(json_teks(m, "nilai"))
                    .bind(s(m, "nilai_satuan"))
                    .bind(m["latensi_inferensi_us"].as_u64())
                    .bind(s(m, "sumber_cuplikan"))
                    .execute(&self.db)
                    .await?;
            }
            Jenis::Raw => {
                let q = format!(
                    "INSERT INTO telemetri_raw ({KOLOM}, di_luar_rentang, catatan_rentang, kanal, nilai_adc, nilai_satuan,
                       resistansi_kohm, suhu_c, kelembapan_rh)
                     VALUES (?,?,?,?,?,?,?,?,?,?,?,?, ?,?,?,?,?, ?,?,?)"
                );
                inti_perangkat!(sqlx::query(&q))
                    .bind(di_luar)
                    .bind(&catatan)
                    .bind(json_teks(m, "kanal"))
                    .bind(json_teks(m, "nilai_adc"))
                    .bind(s(m, "nilai_satuan"))
                    .bind(json_teks(m, "resistansi_kohm"))
                    .bind(m["suhu_c"].as_f64())
                    .bind(m["kelembapan_rh"].as_f64())
                    .execute(&self.db)
                    .await?;
            }
            Jenis::Health => {
                let q = format!(
                    "INSERT INTO telemetri_health ({KOLOM}, di_luar_rentang, catatan_rentang, heap_bebas_byte, rssi_dbm,
                       reconnect_count, publish_gagal_count, reset_reason, slot_aktif)
                     VALUES (?,?,?,?,?,?,?,?,?,?,?,?, ?,?,?,?,?,?,?,?)"
                );
                inti_perangkat!(sqlx::query(&q))
                    .bind(di_luar)
                    .bind(&catatan)
                    .bind(m["heap_bebas_byte"].as_u64())
                    .bind(m["rssi_dbm"].as_i64())
                    .bind(m["reconnect_count"].as_u64())
                    .bind(m["publish_gagal_count"].as_u64())
                    .bind(s(m, "reset_reason"))
                    .bind(s(m, "slot_aktif"))
                    .execute(&self.db)
                    .await?;
            }
            Jenis::Alarm => {
                let asli = s(m, "pesan").unwrap_or_default();
                let q = format!(
                    "INSERT INTO kejadian_alarm ({KOLOM}, jenis, tingkat, nilai_pemicu, ambang, pesan_asli, pesan_bersih)
                     VALUES (?,?,?,?,?,?,?,?,?,?,?,?, ?,?,?,?,?,?)"
                );
                inti_perangkat!(sqlx::query(&q))
                    .bind(s(m, "jenis"))
                    .bind(s(m, "tingkat"))
                    .bind(m["nilai_pemicu"].as_f64())
                    .bind(m["ambang"].as_f64())
                    .bind(asli)
                    .bind(bersihkan_teks(asli, 160))
                    .execute(&self.db)
                    .await?;
            }
            Jenis::Online => {
                let q = format!(
                    "INSERT INTO kejadian_online ({KOLOM}, status, alasan, slot_aktif) VALUES (?,?,?,?,?,?,?,?,?,?,?,?, ?,?,?)"
                );
                inti_perangkat!(sqlx::query(&q))
                    .bind(s(m, "status"))
                    .bind(s(m, "alasan"))
                    .bind(s(m, "slot_aktif"))
                    .execute(&self.db)
                    .await?;
            }
            Jenis::OtaStatus => {
                sqlx::query(
                    "INSERT INTO ota_status_log (device_id, tenant, msg_id, schema_version, ts_perangkat, ts_sync, ts_terima, ts_efektif,
                       uptime_ms, synthetic, campaign_id, state, state_sebelumnya, alasan, chunk_diterima, chunk_total,
                       fw_version_berjalan, fw_version_sasaran, slot_aktif, slot_sasaran)
                     VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                )
                .bind(&i.t.device_id)
                .bind(&i.t.tenant)
                .bind(i.msg_id)
                .bind(i.schema_version)
                .bind(i.ts_perangkat)
                .bind(i.ts_sync)
                .bind(i.ts_terima)
                .bind(i.ts_efektif)
                .bind(i.uptime_ms)
                .bind(i.synthetic)
                .bind(s(m, "campaign_id"))
                .bind(s(m, "state"))
                .bind(s(m, "state_sebelumnya"))
                .bind(s(m, "alasan"))
                .bind(m["chunk_diterima"].as_u64())
                .bind(m["chunk_total"].as_u64())
                .bind(s(m, "fw_version_berjalan"))
                .bind(s(m, "fw_version_sasaran"))
                .bind(s(m, "slot_aktif"))
                .bind(s(m, "slot_sasaran"))
                .execute(&self.db)
                .await?;
            }
            Jenis::OtaAck => {
                sqlx::query(
                    "INSERT INTO ota_ack_log (device_id, tenant, msg_id, schema_version, ts_terima, synthetic, campaign_id, seq, diterima, chunk_hash_cocok)
                     VALUES (?,?,?,?,?,?,?,?,?,?)",
                )
                .bind(&i.t.device_id)
                .bind(&i.t.tenant)
                .bind(i.msg_id)
                .bind(i.schema_version)
                .bind(i.ts_terima)
                .bind(i.synthetic)
                .bind(s(m, "campaign_id"))
                .bind(m["seq"].as_u64())
                .bind(m["diterima"].as_bool())
                .bind(m["chunk_hash_cocok"].as_bool())
                .execute(&self.db)
                .await?;
            }
        }
        Ok(())
    }

    /// D1/D2: perbarui ringkasan perangkat dari pesan yang DITERIMA.
    async fn perbarui_perangkat(&self, i: &Inti<'_>, m: &Value) -> anyhow::Result<()> {
        // Versi firmware dari telemetri (bukan dari registri unggahan).
        let fw = i.fw_version.or_else(|| s(m, "fw_version_berjalan"));
        let slot = s(m, "slot_aktif");
        sqlx::query(
            "UPDATE perangkat SET terakhir_terlihat = ?,
               fw_version = COALESCE(?, fw_version),
               fw_dilaporkan_pada = IF(? IS NULL, fw_dilaporkan_pada, ?),
               mode_terakhir = COALESCE(?, mode_terakhir),
               slot_aktif = COALESCE(?, slot_aktif)
             WHERE device_id = ?",
        )
        .bind(i.ts_terima)
        .bind(fw)
        .bind(fw)
        .bind(i.ts_terima)
        .bind(i.mode)
        .bind(slot)
        .bind(&i.t.device_id)
        .execute(&self.db)
        .await?;

        if i.t.jenis == Jenis::Online {
            let status = match (s(m, "status"), s(m, "alasan")) {
                (Some("online"), _) => "online",
                (Some("offline"), Some("will")) => "hilang_kontak",
                _ => "offline_terkendali",
            };
            // Hanya perbarui bila kejadian ini lebih baru dari keadaan tersimpan
            // (pesan retained lama yang tiba belakangan tidak menimpa).
            sqlx::query(
                "UPDATE perangkat SET status_online = ?, status_alasan = ?, status_sejak = ?
                 WHERE device_id = ? AND (status_sejak IS NULL OR status_sejak <= ?)",
            )
            .bind(status)
            .bind(s(m, "alasan"))
            .bind(i.ts_efektif)
            .bind(&i.t.device_id)
            .bind(i.ts_efektif)
            .execute(&self.db)
            .await?;
        }
        Ok(())
    }
}
