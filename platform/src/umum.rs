//! umum.rs — fungsi kecil yang dipakai bersama: waktu, versi, pembersih teks.

use chrono::{DateTime, NaiveDateTime, Timelike, Utc};

/// Waktu sekarang (UTC) dengan presisi milidetik, sesuai kolom DATETIME(3).
pub fn sekarang() -> NaiveDateTime {
    let t = Utc::now().naive_utc();
    t.with_nanosecond((t.nanosecond() / 1_000_000) * 1_000_000).unwrap_or(t)
}

/// Awal jam UTC untuk penghitung per jam.
pub fn jam_bulat(t: NaiveDateTime) -> NaiveDateTime {
    t.with_minute(0)
        .and_then(|t| t.with_second(0))
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(t)
}

/// Urai `ts` kontrak (ISO 8601 UTC berakhiran Z). Pola sudah dicek skema;
/// fungsi ini tetap mengembalikan None bila tanggalnya mustahil (mis. 30 Feb).
pub fn urai_ts(s: &str) -> Option<NaiveDateTime> {
    DateTime::parse_from_rfc3339(s).ok().map(|d| d.with_timezone(&Utc).naive_utc())
}

/// Ubah NaiveDateTime (UTC) menjadi DateTime<Utc> agar JSON API berakhiran Z.
pub fn utc(t: NaiveDateTime) -> DateTime<Utc> {
    t.and_utc()
}

/// `MAJOR.MINOR.PATCH[-pra]` → MAJOR×10000 + MINOR×100 + PATCH (kontrak OTA §2).
pub fn kode_versi(v: &str) -> Option<u32> {
    let inti = v.split('-').next()?;
    let mut it = inti.split('.');
    let a: u32 = it.next()?.parse().ok()?;
    let b: u32 = it.next()?.parse().ok()?;
    let c: u32 = it.next()?.parse().ok()?;
    if it.next().is_some() || b > 99 || c > 99 {
        return None;
    }
    Some(a * 10_000 + b * 100 + c)
}

/// Pembersih teks berbasis DAFTAR KARAKTER YANG DIIZINKAN (bukan daftar
/// larangan), Bagian 11.5 panduan. Karakter lain diganti '?'. Hasil aman
/// ditampilkan di dasbor dan, setelah penyandian LaTeX, di laporan.
pub fn bersihkan_teks(s: &str, maks: usize) -> String {
    s.chars()
        .take(maks)
        .map(|c| {
            if c.is_ascii_alphanumeric() || " .,:;_-()%/+=".contains(c) {
                c
            } else {
                '?'
            }
        })
        .collect()
}

/// Pola pengenal tenant/device_id: huruf kecil, angka, tanda hubung.
pub fn pengenal_sah(s: &str, min: usize, maks: usize) -> bool {
    (min..=maks).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn kode_versi_monoton() {
        assert_eq!(kode_versi("1.2.0"), Some(10200));
        assert_eq!(kode_versi("1.2.3-failtest"), Some(10203));
        assert!(kode_versi("1.10.0").unwrap() > kode_versi("1.9.9").unwrap());
        assert_eq!(kode_versi("1.2"), None);
        assert_eq!(kode_versi("1.100.0"), None);
    }

    #[test]
    fn pembersih_menetralkan_karakter_khusus() {
        let jahat = r"$(rm -rf /) \input{/etc/passwd} & `id` <script>";
        let b = bersihkan_teks(jahat, 160);
        for c in ['$', '\\', '{', '}', '&', '`', '<', '>'] {
            assert!(!b.contains(c), "karakter {c} lolos: {b}");
        }
        assert_eq!(bersihkan_teks("Suhu 85% ok", 160), "Suhu 85% ok");
        assert_eq!(bersihkan_teks("abcdef", 3), "abc");
    }

    #[test]
    fn ts_kontrak() {
        assert!(urai_ts("2027-01-15T08:30:00Z").is_some());
        assert!(urai_ts("2027-01-15T08:30:00.123Z").is_some());
        assert!(urai_ts("2027-02-30T08:30:00Z").is_none());
    }

    #[test]
    fn pengenal() {
        assert!(pengenal_sah("g01-b01", 3, 32));
        assert!(!pengenal_sah("G01", 3, 32));
        assert!(!pengenal_sah("a/b", 1, 32));
    }
}
