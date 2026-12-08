//! ota_server — registri firmware, kampanye, pengirim potongan, pemantau.
//!
//! Tanggung jawab 5C pada Bagian 10.3 panduan:
//!   * menyimpan biner + metadata di registri (registri.rs);
//!   * membangkitkan manifes (Lampiran B) dan menerbitkannya ke ota/offer;
//!   * memotong biner dan menerbitkannya ke ota/chunk dengan pengendalian laju;
//!   * memantau ota/status dan ota/ack, mendeteksi perangkat mandek;
//!   * mencatat riwayat lengkap setiap kampanye, termasuk yang gagal.
//!
//! Server OTA memakai identitas MQTT sendiri (MQTT_USER_OTA) — hanya
//! identitas ini yang diberi hak terbit ke ota/offer dan ota/chunk oleh ACL.

pub mod manifes;
pub mod registri;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rumqttc::{AsyncClient, Event, Incoming, QoS};
use serde::Deserialize;
use serde_json::Value;
use sqlx::{MySqlPool, Row};

use crate::konfigurasi::Konfigurasi;
use crate::umum::{bersihkan_teks, kode_versi, sekarang};

/// Galat yang dibedakan untuk API: salah permintaan (400) vs galat server (500).
#[derive(Debug)]
pub enum GalatOta {
    Klien(String),
    Server(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for GalatOta {
    fn from(e: E) -> Self {
        GalatOta::Server(e.into())
    }
}

fn klien<T>(pesan: impl Into<String>) -> Result<T, GalatOta> {
    Err(GalatOta::Klien(pesan.into()))
}

#[derive(Deserialize)]
pub struct PermintaanKampanye {
    pub firmware_id: u64,
    pub device_ids: Vec<String>,
    #[serde(default)]
    pub allow_downgrade: bool,
    /// Wajib true untuk firmware kanal `uji` atau bila `skenario_uji` diisi.
    #[serde(default)]
    pub kampanye_uji: bool,
    pub skenario_uji: Option<String>,
    pub timeout_unduh_s: Option<u32>,
    pub timeout_self_test_s: Option<u32>,
    pub min_fw_version_code: Option<u32>,
}

struct SesiKirim {
    total: u32,
    diakui: Mutex<HashSet<u32>>,
    batal: AtomicBool,
}

pub struct OtaServer {
    db: MySqlPool,
    cfg: Konfigurasi,
    client: AsyncClient,
    pub terhubung: Arc<AtomicBool>,
    sesi: Mutex<HashMap<(String, String), Arc<SesiKirim>>>,
}

const TERMINAL: [&str; 3] = ["CONFIRMED", "FAILED", "ROLLED_BACK"];

impl OtaServer {
    pub fn mulai(db: MySqlPool, cfg: Konfigurasi) -> anyhow::Result<Arc<Self>> {
        let opsi = crate::opsi_mqtt(&cfg, "ota", cfg.mqtt_user_ota.clone(), cfg.mqtt_pass_ota.clone())?;
        let (client, mut ev) = AsyncClient::new(opsi, 64);
        let terhubung = Arc::new(AtomicBool::new(false));
        let t2 = terhubung.clone();
        tokio::spawn(async move {
            loop {
                match ev.poll().await {
                    Ok(Event::Incoming(Incoming::ConnAck(_))) => {
                        t2.store(true, Ordering::Relaxed);
                        log::info!("server OTA tersambung ke broker");
                    }
                    Ok(_) => {}
                    Err(e) => {
                        t2.store(false, Ordering::Relaxed);
                        log::error!("server OTA putus dari broker: {e}; sambung ulang 3 dtk");
                        tokio::time::sleep(Duration::from_secs(3)).await;
                    }
                }
            }
        });
        let s = Arc::new(Self {
            db,
            cfg,
            client,
            terhubung,
            sesi: Mutex::new(HashMap::new()),
        });
        tokio::spawn(s.clone().pindai_mandek());
        Ok(s)
    }

    // ------------------------------------------------------------------
    // Kampanye
    // ------------------------------------------------------------------

    pub async fn buat_kampanye(&self, req: PermintaanKampanye) -> Result<String, GalatOta> {
        if req.device_ids.is_empty() || req.device_ids.len() > 50 {
            return klien("device_ids wajib berisi 1–50 perangkat");
        }
        let skenario = match req.skenario_uji.as_deref() {
            None | Some("") => None,
            Some(s @ ("hash_salah" | "potongan_ganda" | "turun_versi")) => Some(s.to_string()),
            Some(s) => return klien(format!("skenario_uji tidak dikenal: {s}")),
        };
        if skenario.is_some() && !req.kampanye_uji {
            return klien("skenario_uji hanya boleh dipakai bila kampanye_uji = true");
        }

        let fw = sqlx::query(
            "SELECT id, fw_version, fw_version_code, kanal, sha256, ukuran_byte, catatan_perubahan, nama_berkas
             FROM firmware WHERE id = ?",
        )
        .bind(req.firmware_id)
        .fetch_optional(&self.db)
        .await?;
        let Some(fw) = fw else {
            return klien("firmware tidak ada di registri");
        };
        let fw_version: String = fw.try_get("fw_version")?;
        let fw_code: u32 = fw.try_get("fw_version_code")?;
        let kanal: String = fw.try_get("kanal")?;
        let sha: String = fw.try_get("sha256")?;
        let ukuran: u64 = fw.try_get("ukuran_byte")?;
        let catatan: Option<String> = fw.try_get("catatan_perubahan")?;
        let nama_berkas: String = fw.try_get("nama_berkas")?;
        // Baca biner sekali: pastikan berkas di disk masih identik dengan registri,
        // dan hitung CRC32 pelengkap untuk manifes.
        let biner = tokio::fs::read(std::path::Path::new(&self.cfg.fw_dir).join(&nama_berkas))
            .await
            .map_err(|e| GalatOta::Server(anyhow::anyhow!("berkas firmware {nama_berkas} tidak terbaca: {e}")))?;
        if manifes::sha256_hex(&biner) != sha {
            return Err(GalatOta::Server(anyhow::anyhow!("SHA-256 berkas {nama_berkas} tidak cocok dengan registri")));
        }
        let crc = crc32fast::hash(&biner);
        if kanal == "uji" && !req.kampanye_uji {
            return klien(format!(
                "firmware {fw_version} berkanal 'uji' (mis. -failtest) dan tidak boleh dipakai kampanye biasa"
            ));
        }

        let mut target = Vec::new();
        let mut sintetis = false;
        for d in &req.device_ids {
            let r = sqlx::query("SELECT tenant, jenis, fw_version FROM perangkat WHERE device_id = ?")
                .bind(d)
                .fetch_optional(&self.db)
                .await?;
            let Some(r) = r else {
                return klien(format!("perangkat {d} belum terdaftar"));
            };
            let tenant: String = r.try_get("tenant")?;
            let jenis: String = r.try_get("jenis")?;
            let fw_dev: Option<String> = r.try_get("fw_version")?;
            sintetis |= jenis == "tiruan";
            let sibuk: Option<String> = sqlx::query_scalar(
                "SELECT campaign_id FROM ota_kampanye_perangkat WHERE device_id = ? AND hasil = 'berjalan' LIMIT 1",
            )
            .bind(d)
            .fetch_optional(&self.db)
            .await?;
            if let Some(c) = sibuk {
                return klien(format!("perangkat {d} masih dalam kampanye {c}"));
            }
            if let Some(kode_dev) = fw_dev.as_deref().and_then(kode_versi) {
                let turun = fw_code <= kode_dev;
                if turun && !req.allow_downgrade && skenario.as_deref() != Some("turun_versi") {
                    return klien(format!(
                        "{d} menjalankan {} (kode {kode_dev}); firmware {fw_version} (kode {fw_code}) tidak lebih tinggi. \
                         Pakai allow_downgrade atau skenario_uji=turun_versi.",
                        fw_dev.unwrap_or_default()
                    ));
                }
            }
            target.push((d.clone(), tenant, fw_dev));
        }

        let chunk = self.cfg.ota_chunk_size_byte;
        let n = manifes::jumlah_potongan(ukuran, chunk);
        let t_unduh = req.timeout_unduh_s.unwrap_or(self.cfg.ota_timeout_unduh_s);
        let t_uji = req.timeout_self_test_s.unwrap_or(self.cfg.ota_timeout_self_test_s);
        let min_code = req.min_fw_version_code.unwrap_or(0);

        let kini = sekarang();
        let hari = kini.format("%Y%m%d").to_string();
        let ke: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ota_kampanye WHERE campaign_id LIKE ?")
            .bind(format!("ota-{hari}-%"))
            .fetch_one(&self.db)
            .await?;
        let cid = format!("ota-{hari}-{:02}", ke + 1);

        let mut tx = self.db.begin().await?;
        sqlx::query(
            "INSERT INTO ota_kampanye (campaign_id, firmware_id, dibuat_pada, chunk_size_byte, chunk_count,
               timeout_unduh_s, timeout_self_test_s, allow_downgrade, min_fw_version_code, skenario_uji, sintetis)
             VALUES (?,?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(&cid)
        .bind(req.firmware_id)
        .bind(kini)
        .bind(chunk)
        .bind(n)
        .bind(t_unduh)
        .bind(t_uji)
        .bind(req.allow_downgrade)
        .bind(min_code)
        .bind(&skenario)
        .bind(sintetis)
        .execute(&mut *tx)
        .await?;
        for (d, _, fw_dev) in &target {
            sqlx::query(
                "INSERT INTO ota_kampanye_perangkat (campaign_id, device_id, state_sejak, chunk_total, kemajuan_terakhir, fw_sebelum)
                 VALUES (?,?,?,?,?,?)",
            )
            .bind(&cid)
            .bind(d)
            .bind(kini)
            .bind(n)
            .bind(kini)
            .bind(fw_dev)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;

        let fw_sha_manifes = if skenario.as_deref() == Some("hash_salah") {
            manifes::rusak_hash(&sha)
        } else {
            sha.clone()
        };
        let ts = crate::umum::utc(kini).format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let catatan = bersihkan_teks(catatan.as_deref().unwrap_or(""), 120);
        for (d, tenant, _) in &target {
            let m = manifes::manifes(&manifes::ParamManifes {
                campaign_id: &cid,
                device_id: d,
                ts: &ts,
                fw_version: &fw_version,
                fw_version_code: fw_code,
                fw_sha256: &fw_sha_manifes,
                fw_size_byte: ukuran,
                fw_crc32: crc,
                chunk_size_byte: chunk,
                min_fw_version_code: min_code,
                allow_downgrade: req.allow_downgrade,
                timeout_unduh_s: t_unduh,
                timeout_self_test_s: t_uji,
                catatan: &catatan,
            });
            let topik = format!("iot5/{tenant}/{d}/ota/offer");
            self.client
                .publish(&topik, QoS::AtLeastOnce, false, serde_json::to_vec(&m)?)
                .await?;
            log::info!("OTA {cid}: manifes {fw_version} → {topik}{}", skenario.as_deref().map(|s| format!(" [uji:{s}]")).unwrap_or_default());
        }
        Ok(cid)
    }

    pub async fn batalkan(&self, cid: &str) -> Result<(), GalatOta> {
        let kini = sekarang();
        let n = sqlx::query("UPDATE ota_kampanye SET status='dibatalkan', selesai_pada=? WHERE campaign_id=? AND status='berjalan'")
            .bind(kini)
            .bind(cid)
            .execute(&self.db)
            .await?
            .rows_affected();
        if n == 0 {
            return klien("kampanye tidak ada atau sudah tidak berjalan");
        }
        sqlx::query(
            "UPDATE ota_kampanye_perangkat SET hasil='gagal', alasan='dibatalkan_server', selesai_pada=?
             WHERE campaign_id=? AND hasil='berjalan'",
        )
        .bind(kini)
        .bind(cid)
        .execute(&self.db)
        .await?;
        for ((c, _), s) in self.sesi.lock().unwrap().iter() {
            if c == cid {
                s.batal.store(true, Ordering::Relaxed);
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Umpan balik dari perangkat (dipanggil ingestion SETELAH baris tersimpan,
    // sehingga duplikat QoS 1 tidak pernah sampai ke sini).
    // ------------------------------------------------------------------

    pub async fn saat_status(self: &Arc<Self>, device_id: &str, m: &Value) -> anyhow::Result<()> {
        let Some(cid) = m["campaign_id"].as_str() else {
            return Ok(());
        };
        let state = m["state"].as_str().unwrap_or_default();
        let alasan = m["alasan"].as_str();
        let chunk_diterima = m["chunk_diterima"].as_u64().unwrap_or(0) as u32;
        let fw_jalan = m["fw_version_berjalan"].as_str();
        let baris = sqlx::query("SELECT hasil FROM ota_kampanye_perangkat WHERE campaign_id=? AND device_id=?")
            .bind(cid)
            .bind(device_id)
            .fetch_optional(&self.db)
            .await?;
        let Some(baris) = baris else {
            log::warn!("ota/status {device_id}: kampanye {cid} tidak dikenal (tetap tercatat di log)");
            return Ok(());
        };
        let hasil: String = baris.try_get("hasil")?;
        let kini = sekarang();

        if hasil == "berjalan" {
            let hasil_baru = match (state, alasan) {
                ("CONFIRMED", Some("rollback_selesai")) => "rollback",
                ("CONFIRMED", _) => "berhasil",
                ("FAILED", _) => "gagal",
                ("ROLLED_BACK", _) => "rollback",
                _ => "berjalan",
            };
            let terminal = hasil_baru != "berjalan";
            sqlx::query(
                "UPDATE ota_kampanye_perangkat SET state=?, state_sejak=?, alasan=?, chunk_diterima=GREATEST(chunk_diterima, ?),
                   kemajuan_terakhir=?, mandek=FALSE, mandek_sejak=NULL, hasil=?,
                   selesai_pada=IF(?, ?, selesai_pada), fw_sesudah=IF(?, ?, fw_sesudah)
                 WHERE campaign_id=? AND device_id=?",
            )
            .bind(state)
            .bind(kini)
            .bind(alasan)
            .bind(chunk_diterima)
            .bind(kini)
            .bind(hasil_baru)
            .bind(terminal)
            .bind(kini)
            .bind(terminal)
            .bind(fw_jalan)
            .bind(cid)
            .bind(device_id)
            .execute(&self.db)
            .await?;
        } else {
            // Setelah hasil final: catat keadaan terakhir (mis. IDLE, CONFIRMED
            // rollback_selesai) tanpa mengubah hasil dan alasan kegagalan.
            sqlx::query(
                "UPDATE ota_kampanye_perangkat SET state=?, state_sejak=?, fw_sesudah=COALESCE(?, fw_sesudah)
                 WHERE campaign_id=? AND device_id=?",
            )
            .bind(state)
            .bind(kini)
            .bind(fw_jalan)
            .bind(cid)
            .bind(device_id)
            .execute(&self.db)
            .await?;
        }

        let kunci = (cid.to_string(), device_id.to_string());
        if state == "DOWNLOADING" && hasil == "berjalan" {
            let baru = {
                let mut peta = self.sesi.lock().unwrap();
                if peta.contains_key(&kunci) {
                    None
                } else {
                    let total: u32 = m["chunk_total"].as_u64().unwrap_or(0) as u32;
                    let s = Arc::new(SesiKirim {
                        total,
                        diakui: Mutex::new(HashSet::new()),
                        batal: AtomicBool::new(false),
                    });
                    peta.insert(kunci.clone(), s.clone());
                    Some(s)
                }
            };
            if let Some(s) = baru {
                tokio::spawn(self.clone().pengirim(kunci.0.clone(), kunci.1.clone(), s));
            }
        } else if state == "VERIFYING" || TERMINAL.contains(&state) || state == "IDLE" {
            if let Some(s) = self.sesi.lock().unwrap().get(&kunci) {
                s.batal.store(true, Ordering::Relaxed);
            }
        }

        sqlx::query(
            "UPDATE ota_kampanye SET status='selesai', selesai_pada=?
             WHERE campaign_id=? AND status='berjalan'
               AND NOT EXISTS (SELECT 1 FROM ota_kampanye_perangkat WHERE campaign_id=? AND hasil='berjalan')",
        )
        .bind(kini)
        .bind(cid)
        .bind(cid)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn saat_ack(&self, device_id: &str, m: &Value) -> anyhow::Result<()> {
        let cid = m["campaign_id"].as_str().unwrap_or_default();
        let seq = m["seq"].as_u64().unwrap_or(u64::MAX) as u32;
        let baik = m["diterima"].as_bool() == Some(true) && m["chunk_hash_cocok"].as_bool() == Some(true);
        let kunci = (cid.to_string(), device_id.to_string());
        let sesi = self.sesi.lock().unwrap().get(&kunci).cloned();
        let jumlah = match sesi {
            Some(s) => {
                if seq >= s.total {
                    return Ok(());
                }
                let mut d = s.diakui.lock().unwrap();
                if baik {
                    d.insert(seq);
                } else {
                    d.remove(&seq); // akan dikirim ulang pada putaran berikutnya
                }
                d.len() as u32
            }
            None => sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(DISTINCT seq) FROM ota_ack_log WHERE campaign_id=? AND device_id=? AND diterima AND chunk_hash_cocok",
            )
            .bind(cid)
            .bind(device_id)
            .fetch_one(&self.db)
            .await? as u32,
        };
        // Tulis kemajuan ke basis data secara berkala, bukan tiap ack.
        if jumlah % 10 == 0 || !baik {
            sqlx::query(
                "UPDATE ota_kampanye_perangkat SET chunk_diterima=GREATEST(chunk_diterima, ?), kemajuan_terakhir=?, mandek=FALSE, mandek_sejak=NULL
                 WHERE campaign_id=? AND device_id=? AND hasil='berjalan'",
            )
            .bind(jumlah)
            .bind(sekarang())
            .bind(cid)
            .bind(device_id)
            .execute(&self.db)
            .await?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Pengirim potongan: satu tugas per (kampanye, perangkat).
    // ------------------------------------------------------------------

    async fn pengirim(self: Arc<Self>, cid: String, dev: String, sesi: Arc<SesiKirim>) {
        if let Err(e) = self.kirim_semua(&cid, &dev, &sesi).await {
            log::error!("OTA {cid}/{dev}: pengirim berhenti karena galat: {e:#}");
        }
        self.sesi.lock().unwrap().remove(&(cid, dev));
    }

    async fn kirim_semua(&self, cid: &str, dev: &str, sesi: &SesiKirim) -> anyhow::Result<()> {
        let r = sqlx::query(
            "SELECT p.tenant, f.nama_berkas, f.sha256, k.chunk_size_byte, k.skenario_uji
             FROM ota_kampanye k JOIN firmware f ON f.id = k.firmware_id
             JOIN perangkat p ON p.device_id = ?
             WHERE k.campaign_id = ?",
        )
        .bind(dev)
        .bind(cid)
        .fetch_one(&self.db)
        .await?;
        let tenant: String = r.try_get("tenant")?;
        let berkas: String = r.try_get("nama_berkas")?;
        let sha: String = r.try_get("sha256")?;
        let chunk: u32 = r.try_get("chunk_size_byte")?;
        let skenario: Option<String> = r.try_get("skenario_uji")?;

        let biner = tokio::fs::read(std::path::Path::new(&self.cfg.fw_dir).join(&berkas)).await?;
        // Berkas di disk harus identik dengan yang tercatat di registri.
        if manifes::sha256_hex(&biner) != sha {
            sqlx::query("UPDATE ota_kampanye_perangkat SET alasan='berkas_registri_rusak', mandek=TRUE, mandek_sejak=? WHERE campaign_id=? AND device_id=?")
                .bind(sekarang())
                .bind(cid)
                .bind(dev)
                .execute(&self.db)
                .await?;
            anyhow::bail!("SHA-256 berkas {berkas} tidak cocok dengan registri; pengiriman dibatalkan");
        }
        let n = manifes::jumlah_potongan(biner.len() as u64, chunk);

        // Pulihkan ack yang sudah ada (mis. platform sempat restart).
        let sudah: Vec<u32> = sqlx::query_scalar(
            "SELECT DISTINCT seq FROM ota_ack_log WHERE campaign_id=? AND device_id=? AND diterima AND chunk_hash_cocok",
        )
        .bind(cid)
        .bind(dev)
        .fetch_all(&self.db)
        .await?;
        sesi.diakui.lock().unwrap().extend(sudah);

        let topik = format!("iot5/{tenant}/{dev}/ota/chunk");
        let ganda = skenario.as_deref() == Some("potongan_ganda");
        let mut jeda = tokio::time::interval(Duration::from_secs_f64(1.0 / self.cfg.ota_laju_chunk_per_s as f64));
        jeda.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let terkirim = AtomicU32::new(0);

        for putaran in 1..=self.cfg.ota_maks_putaran {
            let sasaran: Vec<u32> = {
                let d = sesi.diakui.lock().unwrap();
                if putaran == 1 {
                    manifes::urutan_kirim(n, ganda, manifes::benih(cid))
                        .into_iter()
                        .filter(|s| !d.contains(s))
                        .collect()
                } else {
                    (0..n).filter(|s| !d.contains(s)).collect()
                }
            };
            if sasaran.is_empty() {
                break;
            }
            log::info!("OTA {cid}/{dev}: putaran {putaran}, {} potongan", sasaran.len());
            for (i, seq) in sasaran.iter().enumerate() {
                if sesi.batal.load(Ordering::Relaxed) {
                    return Ok(());
                }
                jeda.tick().await;
                let p = manifes::potongan(cid, dev, &biner, *seq, chunk);
                self.client
                    .publish(&topik, QoS::AtLeastOnce, false, serde_json::to_vec(&p)?)
                    .await?;
                let t = terkirim.fetch_add(1, Ordering::Relaxed) + 1;
                if i % 50 == 0 {
                    self.catat_kirim(cid, dev, t, putaran).await?;
                }
            }
            self.catat_kirim(cid, dev, terkirim.load(Ordering::Relaxed), putaran).await?;
            // Tunggu ack menyusul sebelum menentukan potongan yang hilang.
            let batas = tokio::time::Instant::now() + Duration::from_secs(self.cfg.ota_jeda_putaran_s);
            while tokio::time::Instant::now() < batas {
                if sesi.batal.load(Ordering::Relaxed) || sesi.diakui.lock().unwrap().len() as u32 >= n {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
        }
        let jumlah = sesi.diakui.lock().unwrap().len() as u32;
        sqlx::query("UPDATE ota_kampanye_perangkat SET chunk_diterima=GREATEST(chunk_diterima, ?) WHERE campaign_id=? AND device_id=?")
            .bind(jumlah)
            .bind(cid)
            .bind(dev)
            .execute(&self.db)
            .await?;
        if jumlah < n && !sesi.batal.load(Ordering::Relaxed) {
            log::warn!("OTA {cid}/{dev}: {jumlah}/{n} potongan di-ack setelah {} putaran", self.cfg.ota_maks_putaran);
        }
        Ok(())
    }

    async fn catat_kirim(&self, cid: &str, dev: &str, terkirim: u32, putaran: u32) -> anyhow::Result<()> {
        sqlx::query("UPDATE ota_kampanye_perangkat SET chunk_terkirim=?, putaran_kirim=? WHERE campaign_id=? AND device_id=?")
            .bind(terkirim)
            .bind(putaran)
            .bind(cid)
            .bind(dev)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // Pemindai perangkat mandek (butir D4, pertanyaan pertahanan C9).
    // ------------------------------------------------------------------

    async fn pindai_mandek(self: Arc<Self>) {
        let mut t = tokio::time::interval(Duration::from_secs(10));
        loop {
            t.tick().await;
            if let Err(e) = self.pindai_sekali().await {
                log::warn!("pemindai mandek: {e:#}");
            }
        }
    }

    async fn pindai_sekali(&self) -> anyhow::Result<()> {
        let baris = sqlx::query(
            "SELECT kp.campaign_id, kp.device_id, kp.state, kp.state_sejak, kp.kemajuan_terakhir,
                    k.timeout_unduh_s, k.timeout_self_test_s
             FROM ota_kampanye_perangkat kp JOIN ota_kampanye k USING (campaign_id)
             WHERE kp.hasil = 'berjalan' AND kp.mandek = FALSE",
        )
        .fetch_all(&self.db)
        .await?;
        let kini = sekarang();
        for r in baris {
            let state: String = r.try_get("state")?;
            let sejak: chrono::NaiveDateTime = r.try_get("state_sejak")?;
            let maju: chrono::NaiveDateTime = r.try_get("kemajuan_terakhir")?;
            let t_unduh: u32 = r.try_get("timeout_unduh_s")?;
            let t_uji: u32 = r.try_get("timeout_self_test_s")?;
            if let Some(ambang) = mandek(&state, kini, sejak, maju, t_unduh, t_uji) {
                let cid: String = r.try_get("campaign_id")?;
                let dev: String = r.try_get("device_id")?;
                sqlx::query("UPDATE ota_kampanye_perangkat SET mandek=TRUE, mandek_sejak=? WHERE campaign_id=? AND device_id=?")
                    .bind(kini)
                    .bind(&cid)
                    .bind(&dev)
                    .execute(&self.db)
                    .await?;
                log::warn!("OTA {cid}/{dev}: MANDEK di {state} > {ambang} s tanpa kemajuan");
            }
        }
        Ok(())
    }
}

/// Aturan mandek (kontrak OTA §8). Mengembalikan ambang (detik) yang
/// terlampaui, atau None bila perangkat masih wajar.
///   DOWNLOADING : tanpa kemajuan (ack/status) > 60 s, ATAU total di keadaan
///                 ini > timeout_unduh_s + 30 s
///   SELF_TEST   : > timeout_self_test_s + 30 s
///   REBOOTING   : > timeout_self_test_s + 60 s (boot + uji mandiri)
///   lainnya     : > 120 s
pub fn mandek(
    state: &str,
    kini: chrono::NaiveDateTime,
    sejak: chrono::NaiveDateTime,
    maju: chrono::NaiveDateTime,
    t_unduh: u32,
    t_uji: u32,
) -> Option<i64> {
    let di_state = (kini - sejak).num_seconds();
    let diam = (kini - maju).num_seconds();
    match state {
        "DOWNLOADING" => {
            if diam > 60 {
                Some(60)
            } else if di_state > t_unduh as i64 + 30 {
                Some(t_unduh as i64 + 30)
            } else {
                None
            }
        }
        "SELF_TEST" => (di_state > t_uji as i64 + 30).then_some(t_uji as i64 + 30),
        "REBOOTING" => (di_state > t_uji as i64 + 60).then_some(t_uji as i64 + 60),
        _ => (di_state > 120).then_some(120),
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn aturan_mandek() {
        let t0 = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
        let s = |d: i64| t0 + chrono::Duration::seconds(d);
        // DOWNLOADING masih ada kemajuan 10 s lalu → wajar
        assert_eq!(mandek("DOWNLOADING", s(200), s(0), s(190), 300, 60), None);
        // DOWNLOADING diam 15 menit (pertanyaan C9) → mandek
        assert_eq!(mandek("DOWNLOADING", s(900), s(0), s(0), 300, 60), Some(60));
        // DOWNLOADING terus maju tapi melewati batas total
        assert_eq!(mandek("DOWNLOADING", s(400), s(0), s(395), 300, 60), Some(330));
        assert_eq!(mandek("SELF_TEST", s(91), s(0), s(0), 300, 60), Some(90));
        assert_eq!(mandek("OFFERED", s(100), s(0), s(0), 300, 60), None);
    }
}
