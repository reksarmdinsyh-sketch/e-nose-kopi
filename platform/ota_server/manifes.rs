//! manifes.rs — pembangkit manifes dan pemotong biner (kontrak OTA v1.0 §2–3).
//! Murni: tidak menyentuh jaringan/basis data, sehingga diuji unit di bawah.

use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn jumlah_potongan(ukuran: u64, chunk: u32) -> u32 {
    ukuran.div_ceil(chunk as u64) as u32
}

/// Parameter yang disalin dari registri + kampanye ke manifes.
pub struct ParamManifes<'a> {
    pub campaign_id: &'a str,
    pub device_id: &'a str,
    pub ts: &'a str,
    pub fw_version: &'a str,
    pub fw_version_code: u32,
    pub fw_sha256: &'a str,
    pub fw_size_byte: u64,
    /// CRC32 (IEEE) seluruh biner — PELENGKAP untuk pustaka seperti esp-hal-ota
    /// yang meminta CRC di awal. Pemeriksaan wajib tetap fw_sha256.
    pub fw_crc32: u32,
    pub chunk_size_byte: u32,
    pub min_fw_version_code: u32,
    pub allow_downgrade: bool,
    pub timeout_unduh_s: u32,
    pub timeout_self_test_s: u32,
    pub catatan: &'a str,
}

pub fn manifes(p: &ParamManifes) -> Value {
    json!({
        "schema_version": "1.0",
        "campaign_id": p.campaign_id,
        "device_id": p.device_id,
        "ts": p.ts,
        "fw_version": p.fw_version,
        "fw_version_code": p.fw_version_code,
        "fw_sha256": p.fw_sha256,
        "fw_size_byte": p.fw_size_byte,
        "fw_crc32": p.fw_crc32,
        "chunk_size_byte": p.chunk_size_byte,
        "chunk_count": jumlah_potongan(p.fw_size_byte, p.chunk_size_byte),
        "chunk_encoding": "base64",
        "min_fw_version_code": p.min_fw_version_code,
        "allow_downgrade": p.allow_downgrade,
        "timeout_unduh_s": p.timeout_unduh_s,
        "timeout_self_test_s": p.timeout_self_test_s,
        "catatan": p.catatan,
    })
}

/// Muatan satu potongan. `seq` mulai 0; potongan terakhir boleh lebih pendek.
pub fn potongan(campaign_id: &str, device_id: &str, biner: &[u8], seq: u32, chunk_size: u32) -> Value {
    let total = jumlah_potongan(biner.len() as u64, chunk_size);
    let awal = seq as usize * chunk_size as usize;
    let akhir = (awal + chunk_size as usize).min(biner.len());
    let irisan = &biner[awal.min(biner.len())..akhir];
    json!({
        "schema_version": "1.0",
        "campaign_id": campaign_id,
        "device_id": device_id,
        "seq": seq,
        "total": total,
        "data": base64::engine::general_purpose::STANDARD.encode(irisan),
        "chunk_sha256": sha256_hex(irisan),
    })
}

/// Skenario T-OTA-02: hash manifes sengaja salah (digit pertama diubah).
pub fn rusak_hash(h: &str) -> String {
    let mut c: Vec<char> = h.chars().collect();
    if let Some(x) = c.first_mut() {
        *x = if *x == '0' { '1' } else { '0' };
    }
    c.into_iter().collect()
}

/// Urutan kirim. Normal: 0..n. Skenario T-OTA-07 (`potongan_ganda`): setiap
/// potongan dua kali dengan urutan teracak deterministik (benih dari
/// campaign_id) agar pengujian dapat diulang persis.
pub fn urutan_kirim(n: u32, ganda: bool, benih: u64) -> Vec<u32> {
    if !ganda {
        return (0..n).collect();
    }
    let mut v: Vec<u32> = (0..n).chain(0..n).collect();
    let mut s = benih | 1;
    for i in (1..v.len()).rev() {
        // xorshift64 — cukup untuk mengacak urutan uji, bukan kriptografi.
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let j = (s % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
    v
}

pub fn benih(teks: &str) -> u64 {
    teks.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

#[cfg(test)]
mod uji {
    use super::*;
    use std::collections::HashMap;

    fn biner(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 31 % 251) as u8).collect()
    }

    #[test]
    fn potongan_tersusun_ulang_sama_dengan_hash_utuh() {
        let b = biner(5000);
        let n = jumlah_potongan(b.len() as u64, 1024);
        assert_eq!(n, 5);
        let mut susun = vec![0u8; b.len()];
        // susun memakai offset seq × chunk_size, urutan acak + ganda (T-OTA-07)
        for seq in urutan_kirim(n, true, benih("ota-uji")) {
            let p = potongan("ota-uji", "g01-b01", &b, seq, 1024);
            let data = base64::engine::general_purpose::STANDARD
                .decode(p["data"].as_str().unwrap())
                .unwrap();
            assert_eq!(sha256_hex(&data), p["chunk_sha256"].as_str().unwrap());
            let off = seq as usize * 1024;
            susun[off..off + data.len()].copy_from_slice(&data);
        }
        assert_eq!(sha256_hex(&susun), sha256_hex(&b));
    }

    #[test]
    fn manifes_memuat_semua_medan_lampiran_b() {
        let m = manifes(&ParamManifes {
            campaign_id: "ota-1",
            device_id: "g01-b01",
            ts: "2027-01-15T08:30:00Z",
            fw_version: "1.1.0",
            fw_version_code: 10100,
            fw_sha256: &"a".repeat(64),
            fw_size_byte: 2049,
            fw_crc32: 0,
            chunk_size_byte: 1024,
            min_fw_version_code: 0,
            allow_downgrade: false,
            timeout_unduh_s: 300,
            timeout_self_test_s: 60,
            catatan: "",
        });
        for k in [
            "schema_version", "campaign_id", "device_id", "ts", "fw_version", "fw_version_code",
            "fw_sha256", "fw_size_byte", "fw_crc32", "chunk_size_byte", "chunk_count", "chunk_encoding",
            "min_fw_version_code", "allow_downgrade", "timeout_unduh_s", "timeout_self_test_s",
        ] {
            assert!(m.get(k).is_some(), "medan {k} hilang");
        }
        assert_eq!(m["chunk_count"], 3);
    }

    #[test]
    fn skenario_ganda_tiap_potongan_dua_kali_dan_teracak() {
        let u = urutan_kirim(50, true, benih("x"));
        let mut hit: HashMap<u32, u32> = HashMap::new();
        for s in &u {
            *hit.entry(*s).or_default() += 1;
        }
        assert!(hit.values().all(|&c| c == 2));
        assert_ne!(u[..50].to_vec(), (0..50).collect::<Vec<_>>());
        assert_eq!(urutan_kirim(4, false, 0), vec![0, 1, 2, 3]);
    }

    #[test]
    fn hash_rusak_berbeda() {
        let h = "a".repeat(64);
        assert_ne!(rusak_hash(&h), h);
        assert_eq!(rusak_hash(&h).len(), 64);
    }
}
