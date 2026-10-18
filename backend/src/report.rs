//! report.rs — merangkai laporan PDF untuk satu rekaman (dipanggil api.rs).
//! Desain v2 (B7c): dari "struk teks" menjadi INVOICE yang layak dibanggakan:
//!   pita header brand → strip info sesi → grid metadata 2 kolom →
//!   tabel sensor zebra → KARTU HASIL dengan lencana OK/DEGRADED berwarna.
//!
//! Masih memakai printpdf 0.8 + font bawaan PDF (Helvetica/Courier) sehingga
//! tidak butuh file font eksternal. Batasan: font bawaan hanya ASCII →
//! fungsi `clean()` mengganti karakter non-ASCII menjadi padanan aman.
//!
//! Pelajaran versi lama dipertahankan: tiap blok teks = section sendiri pada
//! POSISI ABSOLUT (SetTextCursor berulang dalam satu section hanya merender
//! baris pertama). Karena itu helper `text()` selalu membuka-menutup section.

use printpdf::*;

use crate::db::{MeasurementRow, PredictionRow, SensorStat};

// -------------------------- util dasar ------------------------------------

/// Font bawaan PDF hanya paham ASCII. Simbol umum diterjemahkan dulu ke
/// padanan ASCII (±→+/-, –/—→-); yang tetap asing menjadi '?'.
fn clean(s: &str) -> String {
    s.replace('±', "+/-")
        .replace('–', "-")
        .replace('—', "-")
        .chars()
        .map(|c| if c.is_ascii() { c } else { '?' })
        .collect()
}

/// mm → Pt (satuan dalam printpdf).
fn pt(mm: f32) -> Pt {
    Pt(mm * 2.83465)
}

/// Warna RGB (komponen 0.0–1.0).
fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::Rgb(Rgb { r, g, b, icc_profile: None })
}

// ------------------------- palet merek ------------------------------------
// UI refresh: selaras persis dengan design-token dashboard (index.css
// @theme) — espresso band + karamel aksen + kertas cream/beige.
const BRAND: (f32, f32, f32) = (0.227, 0.129, 0.078); // #3A2114 espresso (amber-900)
const ACCENT: (f32, f32, f32) = (0.639, 0.412, 0.227); // #A3693A karamel (amber-600)
const PAPER: (f32, f32, f32) = (0.980, 0.957, 0.925); // #FAF4EC cream (amber-50)
const LINE: (f32, f32, f32) = (0.910, 0.835, 0.741); // #E8D5BD latte (amber-200)
const TXT: (f32, f32, f32) = (0.180, 0.137, 0.106); // #2E231B dark coffee (stone-900)
const MUTED: (f32, f32, f32) = (0.549, 0.478, 0.400); // #8C7A66 latte tua (stone-500)
const OKG: (f32, f32, f32) = (0.016, 0.588, 0.412); // hijau OK
const OKBG: (f32, f32, f32) = (0.820, 0.980, 0.898); // hijau muda
const DEGR: (f32, f32, f32) = (0.725, 0.110, 0.110); // merah degraded
const DEGBG: (f32, f32, f32) = (0.996, 0.886, 0.886); // merah muda

fn col(c: (f32, f32, f32)) -> Color {
    rgb(c.0, c.1, c.2)
}

// ------------------------ primitif gambar ----------------------------------

/// Kotak persegi terisi warna dari titik (x, y) = KIRI-BAWAH; `border=Some(warna)`
/// membuanya fill+outline. Catatan: sengaja TIDAK memakai Rect::to_polygon()
/// — pada printpdf 0.8 titik-titiknya bergeser setinggi kotak ke bawah(!!);
/// kita rakit polygon manual agar posisi benar-benar sesuai hitungan.
fn rect(ops: &mut Vec<Op>, x: f32, y: f32, w: f32, h: f32, fill: (f32, f32, f32), border: Option<(f32, f32, f32)>) {
    ops.push(Op::SetFillColor { col: col(fill) });
    let mode = if border.is_some() { PaintMode::FillStroke } else { PaintMode::Fill };
    if let Some(bc) = border {
        ops.push(Op::SetOutlineColor { col: col(bc) });
        ops.push(Op::SetOutlineThickness { pt: Pt(0.6) });
    }
    let corner = |px: f32, py: f32| LinePoint { p: Point { x: pt(px), y: pt(py) }, bezier: false };
    ops.push(Op::DrawPolygon {
        polygon: Polygon {
            rings: vec![PolygonRing {
                points: vec![
                    corner(x, y),               // kiri-bawah
                    corner(x + w, y),           // kanan-bawah
                    corner(x + w, y + h),       // kanan-atas
                    corner(x, y + h),           // kiri-atas
                ],
            }],
            mode,
            winding_order: WindingOrder::NonZero,
        },
    });
}

/// Garis horizontal tipis (pemisah tabel/header).
fn hline(ops: &mut Vec<Op>, x1: f32, x2: f32, y: f32, thick: f32, c: (f32, f32, f32)) {
    ops.push(Op::SetOutlineColor { col: col(c) });
    ops.push(Op::SetOutlineThickness { pt: pt(thick) });
    ops.push(Op::DrawLine {
        line: Line {
            points: vec![
                LinePoint { p: Point { x: pt(x1), y: pt(y) }, bezier: false },
                LinePoint { p: Point { x: pt(x2), y: pt(y) }, bezier: false },
            ],
            is_closed: false,
        },
    });
}

/// Satu blok teks pada posisi absolut (x, y dalam mm dari kiri-bawah halaman).
fn text(ops: &mut Vec<Op>, x: f32, y: f32, font: BuiltinFont, size: f32, c: (f32, f32, f32), s: &str) {
    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor { pos: Point::new(Mm(x), Mm(y)) });
    ops.push(Op::SetFillColor { col: col(c) });
    ops.push(Op::SetFontSizeBuiltinFont { size: Pt(size), font: font.clone() });
    ops.push(Op::WriteTextBuiltinFont { items: vec![TextItem::Text(clean(s))], font });
    ops.push(Op::EndTextSection);
}

/// Sepasang label-abu + nilai-tebal (sel grid metadata).
fn field(ops: &mut Vec<Op>, x: f32, x_val: f32, y: f32, label: &str, value: &str) {
    text(ops, x, y, BuiltinFont::Helvetica, 8.0, MUTED, label);
    text(ops, x_val, y, BuiltinFont::HelveticaBold, 9.0, TXT, value);
}

// ------------------------------ laporan ------------------------------------

fn fmt_opt<T: std::fmt::Display>(v: &Option<T>) -> String {
    v.as_ref().map(|x| x.to_string()).unwrap_or_else(|| "-".into())
}

pub fn build_pdf(
    m: &MeasurementRow,
    stats: &[SensorStat],
    preds: &[PredictionRow],
) -> anyhow::Result<Vec<u8>> {
    const B: BuiltinFont = BuiltinFont::HelveticaBold;
    const R: BuiltinFont = BuiltinFont::Helvetica;
    const MO: BuiltinFont = BuiltinFont::Courier;
    const MOB: BuiltinFont = BuiltinFont::CourierBold;

    let mut o: Vec<Op> = Vec::new();

    // ===== PITA HEADER (brand) — penuh lebar, menempel tepi atas kertas =====
    rect(&mut o, 0.0, 259.0, 210.0, 38.0, BRAND, None);
    rect(&mut o, 0.0, 256.5, 210.0, 2.5, ACCENT, None); // strip amber
    let white = (1.0, 1.0, 1.0);
    text(&mut o, 14.0, 284.0, B, 19.0, white, "E-NOSE KOPI");
    text(&mut o, 14.0, 275.5, R, 8.5, white,
         "Sistem E-Nose Klasifikasi Aroma Kopi - laporan sesi rekaman");
    text(&mut o, 146.0, 284.0, B, 11.0, white, "LAPORAN REKAMAN");
    text(&mut o, 146.0, 276.5, MO, 7.0, white, &format!("No: {}", m.name));

    // ===== STRIP INFO SESI / PENERBITAN =====
    let terbit = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    text(&mut o, 14.0, 249.5, R, 8.5, MUTED,
         &format!("Sesi: {}", m.started_at.format("%Y-%m-%d")));
    text(&mut o, 146.0, 249.5, R, 8.5, MUTED, &format!("Diterbitkan: {terbit}"));

    // ===== 1  -  METADATA REKAMAN (grid label-nilai 2 kolom) =====
    text(&mut o, 14.0, 241.0, B, 10.5, ACCENT, "1 - METADATA REKAMAN");
    hline(&mut o, 14.0, 196.0, 238.7, 0.5, ACCENT);

    let rows: [(&str, String, &str, String); 7] = [
        ("DAQ", m.daq_id.clone(),
         "Batch / Grup",
         format!("{} / {}", m.batch_id.clone().unwrap_or_else(|| "-".into()), fmt_opt(&m.group_no))),
        ("Kopi (ID)", m.coffee_id.clone().unwrap_or_else(|| "-".into()),
         "Aliquot", m.aliquot_id.clone().unwrap_or_else(|| "-".into())),
        ("Spesies / Bentuk",
         format!("{} / {}", m.species.clone().unwrap_or_else(|| "-".into()),
                 m.bean_state.clone().unwrap_or_else(|| "-".into())),
         "Massa", format!("{} g", fmt_opt(&m.mass_g))),
        ("Ruangan",
         format!("{} C / {} %", fmt_opt(&m.room_t_c), fmt_opt(&m.room_rh_pct)),
         "Pemanasan / Durasi", format!("{} s / {} s", m.heating_s, m.duration_s)),
        ("Laju sampling", format!("{:.1} Hz", m.fs_hz),
         "PGA / Pembagi",
         format!("{} / {}", m.pga_fsr_v.clone().unwrap_or_else(|| "-".into()),
                 m.divider_ratio.clone().unwrap_or_else(|| "-".into()))),
        ("Mulai", m.started_at.format("%Y-%m-%d %H:%M:%S").to_string(),
         "Selesai", m.ended_at
             .map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string())
             .unwrap_or_else(|| "-".into())),
        ("Status (sampel)",
         format!("{} ({}/{})", m.status, m.actual_count, fmt_opt(&m.expected_count)),
         "Operator / QC flag",
         format!("{} / {}", m.operator.clone().unwrap_or_else(|| "-".into()), m.qc_flag)),
    ];
    for (i, (l1, v1, l2, v2)) in rows.iter().enumerate() {
        let y = 233.0 - i as f32 * 6.0;
        field(&mut o, 14.0, 14.0 + 34.0, y, l1, v1);
        field(&mut o, 110.0, 110.0 + 42.0, y, l2, v2);
    }
    if let Some(n) = &m.notes {
        text(&mut o, 14.0, 233.0 - 7.0 * 6.0, R, 8.0, MUTED, &format!("Catatan: {n}"));
    }

    // ===== 2  -  STATISTIK KANAL SENSOR (tabel zebra) =====
    text(&mut o, 14.0, 186.0, B, 10.5, ACCENT, "2 - STATISTIK KANAL SENSOR (VOLT)");
    // kepala tabel
    rect(&mut o, 14.0, 174.0, 182.0, 7.0, PAPER, None);
    for (x, h) in [(18.0, "Kanal"), (112.0, "Min (V)"), (140.0, "Rata2 (V)"), (168.0, "Maks (V)")] {
        text(&mut o, x, 176.2, B, 8.0, MUTED, h);
    }
    hline(&mut o, 14.0, 196.0, 174.0, 0.4, LINE);
    // baris zebra
    stats.iter().enumerate().for_each(|(i, s)| {
        let y = 168.0 - i as f32 * 6.0;
        if i % 2 == 1 {
            rect(&mut o, 14.0, y - 1.8, 182.0, 6.0, PAPER, None);
        }
        let f = |v: &Option<f32>| v.map(|x| format!("{x:+.4}")).unwrap_or_else(|| "-".into());
        text(&mut o, 18.0, y, B, 8.5, TXT, &s.label);
        text(&mut o, 112.0, y, MO, 8.5, TXT, &f(&s.min));
        text(&mut o, 140.0, y, MO, 8.5, TXT, &f(&s.avg));
        text(&mut o, 168.0, y, MO, 8.5, TXT, &f(&s.max));
        hline(&mut o, 14.0, 196.0, y - 1.8, 0.3, LINE);
    });

    // ===== 3  -  KARTU HASIL KLASIFIKASI (lencana OK / DEGRADED) =====
    text(&mut o, 14.0, 112.0, B, 10.5, ACCENT, "3 - HASIL KLASIFIKASI MODEL");
    match preds.first() {
        None => {
            rect(&mut o, 14.0, 80.0, 182.0, 26.0, LINE, None);
            text(&mut o, 20.0, 90.5, R, 10.0, MUTED,
                 "Belum ada prediksi tercatat untuk rekaman ini.");
        }
        Some(pr) => {
            let degraded = pr.warmed_up == Some(false) || pr.features_in_range == Some(false);
            let ada_bendera = pr.warmed_up.is_some() || pr.features_in_range.is_some();
            let (bg, fg) = match (ada_bendera, degraded) {
                (true, true) => (DEGBG, DEGR),
                (true, false) => (OKBG, OKG),
                _ => (LINE, MUTED),
            };
            rect(&mut o, 14.0, 80.0, 182.0, 26.0, bg, Some(fg));
            text(&mut o, 20.0, 98.5, R, 7.5, MUTED, "PREDIKSI");
            text(&mut o, 20.0, 88.5, B, 17.0, BRAND, &pr.prediction.to_uppercase());
            text(&mut o, 20.0, 81.5, R, 8.5, TXT, &format!(
                "confidence {:.1}%   -   latensi {} ms   -   pukul {}",
                pr.confidence * 100.0,
                pr.inference_time_ms.map(|t| t.to_string()).unwrap_or_else(|| "-".into()),
                pr.ts.format("%H:%M:%S"),
            ));
            // lencana kualitas (kanan)
            let label = if !ada_bendera { "v2.0" } else if degraded { "DEGRADED" } else { "OK" };
            let bw = (label.len() as f32 * 2.4).max(22.0) + 8.0;
            rect(&mut o, 196.0 - 6.0 - bw, 87.0, bw, 9.5, fg, None);
            text(&mut o, 196.0 - 6.0 - bw + 4.0, 90.0, B, 9.0, (1.0, 1.0, 1.0), label);
            if preds.len() > 1 {
                text(&mut o, 14.0, 74.5, R, 7.5, MUTED,
                     &format!("(+{} prediksi lain pada sesi ini)", preds.len() - 1));
            }
        }
    }

    // ===== CATATAN KECIL + KAKI HALAMAN =====
    text(&mut o, 14.0, 64.0, R, 7.5, MUTED,
         "Catatan: confidence = keyakinan model pada sesi ini, bukan akurasi keseluruhan.");
    text(&mut o, 14.0, 59.5, R, 7.5, MUTED,
         "Status DEGRADED berarti sensor belum stabil / fitur di luar rentang data latih.");
    hline(&mut o, 14.0, 196.0, 20.0, 0.4, LINE);
    text(&mut o, 14.0, 14.0, R, 7.5, MUTED, &format!(
        "Dihasilkan otomatis oleh enose-backend (Kelas C) - {terbit}   -   sumber: MQTT + MySQL (Azure)"
    ));
    text(&mut o, 192.0, 14.0, B, 7.5, MUTED, "1/1");

    // Rakit dokumen: satu halaman A4.
    let mut doc = PdfDocument::new(&format!("Laporan E-Nose Kopi - {}", m.name));
    let page = PdfPage::new(Mm(210.0), Mm(297.0), o);
    let bytes = doc
        .with_pages(vec![page])
        .save(&PdfSaveOptions::default(), &mut Vec::new());
    Ok(bytes)
}

// --- Uji format & DEMO visual (tanpa database): cargo test -----------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{MeasurementRow, SensorStat};

    fn dummy_measurement() -> MeasurementRow {
        MeasurementRow {
            id: 1,
            name: "DAQ03_B29_C12_A02_M41".into(),
            daq_id: "DAQ03".into(),
            batch_id: Some("B29".into()),
            group_no: Some(7),
            coffee_id: Some("C12".into()),
            aliquot_id: Some("A02".into()),
            species: Some("Robusta".into()),
            bean_state: Some("ground".into()),
            mass_g: Some(10.0),
            room_t_c: Some(29.8),
            room_rh_pct: Some(63.9),
            warmup_min: Some(10),
            heating_s: 300,
            duration_s: 500,
            fs_hz: 1.0,
            pga_fsr_v: Some("±4.096".into()), // sengaja non-ASCII: uji clean()
            divider_ratio: Some("1/2".into()),
            protocol_ver: Some("1.0".into()),
            operator: Some("Kel7".into()),
            qc_flag: "OK".into(),
            notes: Some("sesi demo invoice".into()),
            started_at: chrono::NaiveDate::from_ymd_opt(2026, 9, 29)
                .unwrap()
                .and_hms_opt(12, 0, 0)
                .unwrap(),
            ended_at: chrono::NaiveDate::from_ymd_opt(2026, 9, 29)
                .unwrap()
                .and_hms_opt(12, 8, 20),
            expected_count: Some(500),
            actual_count: 500,
            status: "done".into(),
            fw_version: Some("sim-2.1.0".into()),
        }
    }

    fn dummy_stats() -> Vec<SensorStat> {
        [
            ("MQ-3", 0.030, 0.0311, 0.032),
            ("MQ-6", 0.008, 0.0084, 0.009),
            ("MQ-7", -0.002, -0.0012, -0.001),
            ("MQ-135", 0.513, 0.5488, 0.587),
            ("TGS-2600", 0.470, 0.4913, 0.513),
            ("TGS-2602", 0.749, 0.8101, 0.878),
            ("TGS-2611", 0.016, 0.0170, 0.018),
            ("TGS-2620", 0.002, 0.0031, 0.004),
        ]
        .iter()
        .map(|(l, mn, av, mx)| SensorStat {
            label: l.to_string(),
            min: Some(*mn as f32),
            avg: Some(*av as f32),
            max: Some(*mx as f32),
        })
        .collect()
    }

    fn pred(warmed: bool, in_range: bool) -> PredictionRow {
        PredictionRow {
            ts: chrono::NaiveDate::from_ymd_opt(2026, 9, 29)
                .unwrap()
                .and_hms_opt(12, 8, 25)
                .unwrap(),
            device_id: "DAQ03".into(),
            measurement_name: Some("DAQ03_B29_C12_A02_M41".into()),
            coffee_id: Some("C12".into()),
            prediction: "Robusta".into(),
            confidence: 0.910,
            temperature: Some(29.8),
            humidity: Some(63.9),
            inference_time_ms: Some(88),
            model_version: Some("dummy-clf-v2".into()),
            warmed_up: Some(warmed),
            features_in_range: Some(in_range),
        }
    }

    #[test]
    fn simbol_umum_diterjemahkan_ke_ascii() {
        assert_eq!(clean("±4.096"), "+/-4.096");
        assert_eq!(clean("suhu –05"), "suhu -05");
        assert_eq!(clean("grinning"), "grinning"); // kontrol: ASCII lolos apa adanya
    }

    #[test]
    fn pdf_valid_dan_tidak_kosong() {
        let bytes = build_pdf(&dummy_measurement(), &dummy_stats(), &[pred(true, true)]).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 1000);
    }

    /// Menulis 2 PDF DEMO ke /tmp untuk inspeksi visual:
    /// /tmp/demo-ok.pdf (lencana OK) dan /tmp/demo-degraded.pdf (lencana DEGRADED).
    #[test]
    fn tulis_pdf_demo_untuk_inspeksi_visual() {
        let ok = build_pdf(&dummy_measurement(), &dummy_stats(), &[pred(true, true)]).unwrap();
        std::fs::write("/tmp/demo-ok.pdf", &ok).unwrap();
        let deg = build_pdf(&dummy_measurement(), &dummy_stats(), &[pred(false, false)]).unwrap();
        std::fs::write("/tmp/demo-degraded.pdf", &deg).unwrap();
        assert!(ok.len() > 1000 && deg.len() > 1000);
    }
}
