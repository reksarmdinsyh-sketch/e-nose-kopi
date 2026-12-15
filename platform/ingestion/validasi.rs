//! validasi.rs — validasi muatan terhadap skema yang DIDEKLARASIKAN
//! (`skema/muatan_v1.0.json`), bukan pemeriksaan ad hoc di kode.
//!
//! Urutan pemeriksaan mengikuti kontrak MQTT v1.0 §5. Aturan pertama yang
//! gagal menentukan alasan penolakan. Modul ini murni (tanpa I/O jaringan
//! atau basis data) sehingga seluruh aturannya diuji unit di bawah.

use std::collections::HashMap;

use jsonschema::error::ValidationErrorKind;
use serde_json::Value;

pub const VERSI_DIKENAL: &[&str] = &["1.0"];
pub const VERSI_DIHARAPKAN: &str = "1.0";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Jenis {
    Inferensi,
    Raw,
    Health,
    Alarm,
    Online,
    OtaStatus,
    OtaAck,
}

impl Jenis {
    pub const SEMUA: [Jenis; 7] = [
        Jenis::Inferensi,
        Jenis::Raw,
        Jenis::Health,
        Jenis::Alarm,
        Jenis::Online,
        Jenis::OtaStatus,
        Jenis::OtaAck,
    ];

    pub fn dari_topik(kategori: &str, subtopik: &str) -> Option<Self> {
        Some(match (kategori, subtopik) {
            ("telemetry", "inference") => Jenis::Inferensi,
            ("telemetry", "raw") => Jenis::Raw,
            ("telemetry", "health") => Jenis::Health,
            ("event", "alarm") => Jenis::Alarm,
            ("state", "online") => Jenis::Online,
            ("ota", "status") => Jenis::OtaStatus,
            ("ota", "ack") => Jenis::OtaAck,
            _ => return None,
        })
    }

    /// Nama definisi di `$defs` berkas skema.
    pub fn nama_def(self) -> &'static str {
        match self {
            Jenis::Inferensi => "telemetry_inference",
            Jenis::Raw => "telemetry_raw",
            Jenis::Health => "telemetry_health",
            Jenis::Alarm => "event_alarm",
            Jenis::Online => "state_online",
            Jenis::OtaStatus => "ota_status",
            Jenis::OtaAck => "ota_ack",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topik {
    pub tenant: String,
    pub device_id: String,
    pub jenis: Jenis,
}

/// Penolakan: alasan baku kontrak + rincian yang dapat dibaca manusia.
#[derive(Debug, Clone)]
pub struct Tolak {
    pub alasan: &'static str,
    pub rincian: String,
    pub tenant: Option<String>,
    pub device_id: Option<String>,
}

pub struct Validator {
    per_jenis: HashMap<Jenis, jsonschema::Validator>,
}

/// Urai `iot5/{tenant}/{device_id}/{kategori}/{subtopik}` seketat kontrak.
/// Mengembalikan (tenant, device_id) walau kategori tidak dikenal, agar surat
/// mati tetap mencatat siapa pengirimnya.
pub fn urai_topik(topik: &str) -> (Option<(String, String)>, Option<Topik>) {
    let bagian: Vec<&str> = topik.split('/').collect();
    if bagian.len() != 5 || bagian[0] != "iot5" {
        return (None, None);
    }
    let (tenant, dev) = (bagian[1], bagian[2]);
    if !crate::umum::pengenal_sah(tenant, 1, 32) || !crate::umum::pengenal_sah(dev, 3, 32) {
        return (None, None);
    }
    let ids = Some((tenant.to_string(), dev.to_string()));
    match Jenis::dari_topik(bagian[3], bagian[4]) {
        Some(jenis) => (
            ids,
            Some(Topik {
                tenant: tenant.into(),
                device_id: dev.into(),
                jenis,
            }),
        ),
        None => (ids, None),
    }
}

impl Validator {
    /// Muat skema dan susun satu validator per subtopik dari `$defs`.
    pub fn dari_dokumen(dok: &Value) -> anyhow::Result<Self> {
        let mut per_jenis = HashMap::new();
        for jenis in Jenis::SEMUA {
            let def = jenis.nama_def();
            anyhow::ensure!(
                dok.pointer(&format!("/$defs/{def}")).is_some(),
                "skema tidak memuat $defs/{def}"
            );
            let mut akar = dok.clone();
            akar["$ref"] = Value::String(format!("#/$defs/{def}"));
            let v = jsonschema::validator_for(&akar)
                .map_err(|e| anyhow::anyhow!("skema $defs/{def} tidak sah: {e}"))?;
            per_jenis.insert(jenis, v);
        }
        Ok(Self { per_jenis })
    }

    pub fn muat(path: &str) -> anyhow::Result<Self> {
        let teks = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("gagal membaca skema {path}: {e}"))?;
        let dok: Value = serde_json::from_str(&teks)?;
        Self::dari_dokumen(&dok)
    }

    /// Jalankan V6, V0, V1, V2, V3/V4/V4b, V5. (V5b, V7, V8 butuh basis data
    /// atau dilakukan sesudahnya.)
    pub fn periksa(&self, topik: &str, muatan: &[u8], batas_byte: usize) -> Result<(Topik, Value), Tolak> {
        let (ids, t) = urai_topik(topik);
        let tolak = |alasan: &'static str, rincian: String| Tolak {
            alasan,
            rincian,
            tenant: ids.as_ref().map(|i| i.0.clone()),
            device_id: ids.as_ref().map(|i| i.1.clone()),
        };

        // V6 — ukuran diperiksa sebelum apa pun diurai.
        if muatan.len() > batas_byte {
            return Err(tolak("terlalu_besar", format!("{} byte > batas {batas_byte} byte", muatan.len())));
        }
        // V0 — topik.
        let Some(t) = t else {
            return Err(tolak("topik_tidak_dikenal", "topik tidak cocok pola iot5/{tenant}/{device_id}/{kategori}/{subtopik}".into()));
        };
        // V1 — JSON sah dan berupa objek.
        let nilai: Value = match serde_json::from_slice(muatan) {
            Ok(v @ Value::Object(_)) => v,
            Ok(_) => return Err(tolak("json_tidak_sah", "JSON sah tetapi bukan objek".into())),
            Err(e) => return Err(tolak("json_tidak_sah", format!("{e}"))),
        };
        // V2 — versi skema (hilang/tipe salah ditangani sebagai V3/V4).
        match nilai.get("schema_version") {
            None => return Err(tolak("medan_hilang", "schema_version".into())),
            Some(Value::String(v)) if !VERSI_DIKENAL.contains(&v.as_str()) => {
                return Err(tolak("versi_tidak_dikenal", format!("schema_version={v:?}; dikenal: {VERSI_DIKENAL:?}")))
            }
            Some(Value::String(_)) => {}
            Some(_) => return Err(tolak("tipe_salah", "/schema_version harus string".into())),
        }
        // V3/V4/V4b — validasi skema terdeklarasi.
        let v = &self.per_jenis[&t.jenis];
        let galat: Vec<_> = v.iter_errors(&nilai).collect();
        if !galat.is_empty() {
            let mut hilang = Vec::new();
            let mut tipe = Vec::new();
            let mut lain = Vec::new();
            for g in &galat {
                let jalur = g.instance_path().as_str().to_string();
                let jalur = if jalur.is_empty() { "/".to_string() } else { jalur };
                match g.kind() {
                    ValidationErrorKind::Required { property } => {
                        hilang.push(property.as_str().map(str::to_string).unwrap_or_else(|| property.to_string()))
                    }
                    ValidationErrorKind::Type { .. } => tipe.push(jalur),
                    _ => lain.push(format!("{jalur}: {g}")),
                }
            }
            hilang.sort();
            hilang.dedup();
            tipe.sort();
            tipe.dedup();
            if !hilang.is_empty() {
                return Err(tolak("medan_hilang", hilang.join(", ")));
            }
            if !tipe.is_empty() {
                return Err(tolak("tipe_salah", tipe.join(", ")));
            }
            lain.truncate(3);
            let mut r = lain.join("; ");
            r.truncate(480);
            return Err(tolak("nilai_tidak_diizinkan", r));
        }
        // V5 — device_id muatan harus sama dengan topik.
        let dev = nilai["device_id"].as_str().unwrap_or_default();
        if dev != t.device_id {
            return Err(tolak("id_tidak_cocok", format!("topik={} muatan={dev}", t.device_id)));
        }
        // ts harus tanggal yang mungkin (pola sudah dicek skema).
        if crate::umum::urai_ts(nilai["ts"].as_str().unwrap_or_default()).is_none() {
            return Err(tolak("nilai_tidak_diizinkan", "/ts bukan tanggal UTC yang sah".into()));
        }
        Ok((t, nilai))
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use serde_json::json;

    fn validator() -> Validator {
        let teks = include_str!("../skema/muatan_v1.0.json");
        Validator::dari_dokumen(&serde_json::from_str(teks).unwrap()).unwrap()
    }

    fn inferensi() -> Value {
        json!({
            "schema_version": "1.0", "device_id": "g01-b01", "msg_id": "g01-b01-1-1",
            "ts": "2027-01-15T08:30:00Z", "ts_sync": true, "uptime_ms": 10,
            "fw_version": "1.0.0", "mode": "replay", "synthetic": false,
            "model_id": "P2-v1", "model_sha256": "a".repeat(64), "tugas": "klasifikasi",
            "label": "etanol", "label_idx": 0, "skor": [0.9, 0.1], "nilai": null,
            "nilai_satuan": null, "latensi_inferensi_us": 1200,
            "sumber_cuplikan": "D2:batch08:baris00000"
        })
    }

    const T: &str = "iot5/kel-01/g01-b01/telemetry/inference";

    fn alasan(v: &Validator, topik: &str, m: &[u8]) -> &'static str {
        v.periksa(topik, m, 4096).err().map(|t| t.alasan).unwrap_or("LOLOS")
    }

    #[test]
    fn muatan_sah_lolos() {
        let v = validator();
        let (t, _) = v.periksa(T, inferensi().to_string().as_bytes(), 4096).unwrap();
        assert_eq!(t.jenis, Jenis::Inferensi);
        assert_eq!(t.device_id, "g01-b01");
    }

    #[test]
    fn label_campuran_bertitik_lolos_karakter_latex_ditolak() {
        // label kelas dataset 5A (muatan nyata g07-b01, 11 Des 2026)
        let v = validator();
        for lab in ["ace-0.1", "ace-0.1-eth-0.3", "etanol"] {
            let mut m = inferensi();
            m["label"] = json!(lab);
            assert_eq!(alasan(&v, T, m.to_string().as_bytes()), "LOLOS", "{lab}");
        }
        for lab in ["etanol\\input{x}", "Etanol", "ace 0.1", "a$b"] {
            let mut m = inferensi();
            m["label"] = json!(lab);
            assert_eq!(alasan(&v, T, m.to_string().as_bytes()), "nilai_tidak_diizinkan", "{lab}");
        }
    }

    #[test]
    fn v1_bukan_json() {
        assert_eq!(alasan(&validator(), T, b"{bukan json"), "json_tidak_sah");
        assert_eq!(alasan(&validator(), T, b"[1,2]"), "json_tidak_sah");
    }

    #[test]
    fn v2_versi_tidak_dikenal() {
        let mut m = inferensi();
        m["schema_version"] = json!("9.9");
        assert_eq!(alasan(&validator(), T, m.to_string().as_bytes()), "versi_tidak_dikenal");
    }

    #[test]
    fn v3_medan_hilang_menyebut_nama() {
        let mut m = inferensi();
        m.as_object_mut().unwrap().remove("msg_id");
        let e = validator().periksa(T, m.to_string().as_bytes(), 4096).unwrap_err();
        assert_eq!(e.alasan, "medan_hilang");
        assert!(e.rincian.contains("msg_id"), "{}", e.rincian);
    }

    #[test]
    fn v4_tipe_salah() {
        let mut m = inferensi();
        m["uptime_ms"] = json!("sepuluh");
        let e = validator().periksa(T, m.to_string().as_bytes(), 4096).unwrap_err();
        assert_eq!(e.alasan, "tipe_salah");
        assert!(e.rincian.contains("/uptime_ms"));
    }

    #[test]
    fn v4b_nilai_tidak_diizinkan() {
        let mut m = inferensi();
        m["mode"] = json!("simulasi");
        assert_eq!(alasan(&validator(), T, m.to_string().as_bytes()), "nilai_tidak_diizinkan");
        // label dengan karakter LaTeX/shell ditolak oleh pola (daftar karakter diizinkan)
        let mut m = inferensi();
        m["label"] = json!("etanol\\input{x}");
        assert_eq!(alasan(&validator(), T, m.to_string().as_bytes()), "nilai_tidak_diizinkan");
    }

    #[test]
    fn v5_id_tidak_cocok() {
        let mut m = inferensi();
        m["device_id"] = json!("g09-b09");
        assert_eq!(alasan(&validator(), T, m.to_string().as_bytes()), "id_tidak_cocok");
    }

    #[test]
    fn v6_terlalu_besar_tanpa_diurai() {
        let besar = vec![b'x'; 5000];
        assert_eq!(alasan(&validator(), T, &besar), "terlalu_besar");
    }

    #[test]
    fn v0_topik() {
        let m = inferensi().to_string();
        assert_eq!(alasan(&validator(), "iot5/kel-01/g01-b01/telemetry/lain", m.as_bytes()), "topik_tidak_dikenal");
        assert_eq!(alasan(&validator(), "enose/g01/telemetry", m.as_bytes()), "topik_tidak_dikenal");
        let (ids, t) = urai_topik("iot5/kel-01/g01-b01/xx/yy");
        assert!(t.is_none());
        assert_eq!(ids.unwrap().1, "g01-b01");
    }

    #[test]
    fn regresi_wajib_nilai() {
        let mut m = inferensi();
        m["tugas"] = json!("regresi");
        // masih membawa label/skor klasifikasi → ditolak
        assert_ne!(alasan(&validator(), T, m.to_string().as_bytes()), "LOLOS");
        m["label"] = Value::Null;
        m["label_idx"] = Value::Null;
        m["skor"] = Value::Null;
        m["nilai"] = json!({"etilena": 12.5, "co": 80.0});
        m["nilai_satuan"] = json!("ppm");
        assert_eq!(alasan(&validator(), T, m.to_string().as_bytes()), "LOLOS");
    }

    #[test]
    fn ota_status_tanpa_mode_boleh() {
        let m = json!({
            "schema_version": "1.0", "device_id": "g01-b01", "msg_id": "g01-b01-ota-1",
            "ts": "2027-01-15T08:30:00Z", "ts_sync": true, "uptime_ms": 0, "synthetic": false,
            "campaign_id": "ota-20270115-01", "state": "DOWNLOADING", "state_sebelumnya": "OFFERED",
            "alasan": null, "chunk_diterima": 0, "chunk_total": 10,
            "fw_version_berjalan": "1.0.0", "fw_version_sasaran": "1.1.0",
            "slot_aktif": "A", "slot_sasaran": "B"
        });
        assert_eq!(alasan(&validator(), "iot5/kel-01/g01-b01/ota/status", m.to_string().as_bytes()), "LOLOS");
        let mut salah = m.clone();
        salah["state"] = json!("SUCCESS");
        assert_eq!(
            alasan(&validator(), "iot5/kel-01/g01-b01/ota/status", salah.to_string().as_bytes()),
            "nilai_tidak_diizinkan"
        );
    }
}
