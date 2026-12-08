//! rentang.rs — aturan V8: nilai numerik di luar rentang wajar DISIMPAN
//! tetapi ditandai `di_luar_rentang`, agar tidak hilang sekaligus tidak
//! mencemari statistik. Rentang mengikuti kontrak MQTT v1.0 §6.

use serde_json::Value;

use super::validasi::Jenis;

fn cek(catatan: &mut Vec<String>, nama: &str, v: Option<f64>, min: f64, maks: f64) {
    if let Some(x) = v {
        if !(min..=maks).contains(&x) || !x.is_finite() {
            catatan.push(format!("{nama}={x}"));
        }
    }
}

fn cek_larik(catatan: &mut Vec<String>, nama: &str, v: &Value, min: f64, maks: f64) {
    if let Some(a) = v.as_array() {
        for (i, x) in a.iter().enumerate() {
            cek(catatan, &format!("{nama}[{i}]"), x.as_f64(), min, maks);
        }
    }
}

/// Kembalikan daftar medan yang di luar rentang (kosong = semua wajar).
pub fn periksa(jenis: Jenis, m: &Value) -> Vec<String> {
    let mut c = Vec::new();
    match jenis {
        Jenis::Inferensi => {
            cek_larik(&mut c, "skor", &m["skor"], 0.0, 1.0);
            if let Some(o) = m["nilai"].as_object() {
                for (k, v) in o {
                    cek(&mut c, &format!("nilai.{k}"), v.as_f64(), 0.0, 100_000.0);
                }
            }
            cek(&mut c, "latensi_inferensi_us", m["latensi_inferensi_us"].as_f64(), 0.0, 10_000_000.0);
        }
        Jenis::Raw => {
            cek_larik(&mut c, "nilai_adc", &m["nilai_adc"], -32768.0, 65535.0);
            cek_larik(&mut c, "resistansi_kohm", &m["resistansi_kohm"], 0.0, 100_000.0);
            cek(&mut c, "suhu_c", m["suhu_c"].as_f64(), -40.0, 85.0);
            cek(&mut c, "kelembapan_rh", m["kelembapan_rh"].as_f64(), 0.0, 100.0);
            let nk = m["kanal"].as_array().map(|a| a.len());
            let na = m["nilai_adc"].as_array().map(|a| a.len());
            if nk != na {
                c.push(format!("panjang kanal {nk:?} != nilai_adc {na:?}"));
            }
        }
        Jenis::Health => {
            cek(&mut c, "rssi_dbm", m["rssi_dbm"].as_f64(), -120.0, 0.0);
        }
        _ => {}
    }
    c
}

#[cfg(test)]
mod uji {
    use super::*;
    use serde_json::json;

    #[test]
    fn skor_di_luar_rentang_ditandai() {
        let m = json!({"skor": [0.5, 1.7], "nilai": null, "latensi_inferensi_us": 10});
        assert_eq!(periksa(Jenis::Inferensi, &m), vec!["skor[1]=1.7".to_string()]);
    }

    #[test]
    fn raw_wajar_kosong() {
        let m = json!({"kanal": ["s00"], "nilai_adc": [1200], "resistansi_kohm": [12.5], "suhu_c": 25.0, "kelembapan_rh": 60.0});
        assert!(periksa(Jenis::Raw, &m).is_empty());
    }
}
