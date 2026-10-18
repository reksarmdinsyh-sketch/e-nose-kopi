# Panduan Firmware Rust untuk ESP32-S3 N8R2 (esp-rs)

> Tugas Besar Teknologi IoT · Trek firmware (menggantikan trek Arduino yang
> dilarang dosen). Target: kode ESP32-S3 100% Rust, jalan di atas ESP-IDF
> resmi Espressif — jadi ini **bukan** "Rust dari nol bare-metal", melainkan
> Rust yang memakai sistem operasi pabrikan chip: WiFi, MQTT, OTA semua sudah
> ada, kita tinggal memanggilnya dari Rust.

---

## 0. Cara kerjanya sekilas (penting dipahami dulu)

```
 Kode Rust kita (main.rs)
      │  memakai crate esp-idf-svc / esp-idf-hal / esp-idf-sys
      ▼
 ESP-IDF (C, resmi dari Espressif: WiFi driver, MQTT, OTA, dll.)
      ▼
 Perangkat keras ESP32-S3
```

esp-rs mengikat ESP-IDF ke Rust lewat FFI (foreign function interface).
Artinya: fitur yang biasa kamu kenal di Arduino pasti ada padanannya di
sini — tinggal belajar nama-nama crate-nya. Toolchain-nya juga beda:
tidak ada Arduino IDE; kita pakai **cargo** (manajer paket Rust) +
**espflash** (alat flash + Serial Monitor) dari PowerShell/CMD.

## 1. Milestone trek firmware

| Kode | Target | Bukti lulus |
|---|---|---|
| R0 ✅ | Toolchain + proyek `enose-firmware`, flash banner versi | **LULUS 2026-09-19** — banner `1.0.0` berjalan di ESP32-S3 N8R2 (COM9), log `hidup — versi 1.0.0` berulang tiap 2 dtk |
| R1 | WiFi + MQTT: publish telemetri dummy tiap 5 dtk | Pesan terlihat di subscriber/broker |
| R2 | OTA custom: trigger MQTT → unduh .bin dari backend → flash → reboot | Banner berubah 1.0.0 → 1.0.1 tanpa kabel |

R0 = isi panduan ini. R1 & R2 menyusul setelah backend (broker + endpoint
.bin) berdiri — OTA butuh "rumah" untuk mengambil firmware.

## 2. R0 — Setup toolchain (Windows, lakukan berurutan)

### 2.1 Prasyarat berat (unduhan besar, siapkan kuota)
1. **Visual Studio Build Tools** — komponen "Desktop development with C++"
   (compiler MSVC + Windows SDK; dibutuhkan rustup). Cara cepat:
   `winget install Microsoft.VisualStudio.2022.BuildTools` lalu di
   installer centang workload **Desktop development with C++**.
2. **Rust**: `winget install Rustlang.Rustup` (atau rustup-init dari
   https://rustup.rs). Cek: `rustc --version`.

### 2.2 Perkakas khusus ESP (di PowerShell)
```powershell
cargo install espup            # pemasang toolchain Rust-xtensa milik esp-rs
espup install                  # unduh fork Rust + LLVM Xtensa (besar & lama!)
. $env:USERPROFILE\export-esp.ps1   # aktifkan environment (WAJIB tiap PowerShell baru)
cargo install espflash cargo-espflash ldproxy cargo-generate
```
- `espup install` mengunduh beberapa GB — jalankan saat WiFi longgar.
- `export-esp.ps1` = "saklar" environment; tanpa ini build gagal
  ("error: linker `ldproxy` not found" dsb).

### 2.3 Buat proyek
```powershell
cargo generate esp-rs/esp-idf-template
#   Project name : enose-firmware
#   MCU          : esp32s3        (chip! board N8R2 tidak perlu setting khusus)
#   Advanced     : false          (default: std library = true)
cd enose-firmware
cargo build                    # build PERTAMA 10–20 menit (mengompilasi ESP-IDF)
```

### 2.4 Banner versi — penanda OTA kita (main.rs)
Ganti `fn main()` di `src/main.rs` menjadi:
```rust
const FW_VERSION: &str = "1.0.0"; // naikkan ke "1.0.1" saat uji OTA nanti

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    log::info!("===== E-NOSE (Rust) — FIRMWARE VERSI {FW_VERSION} =====");
    loop {
        log::info!("hidup — versi {FW_VERSION}");
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}
```
Konsep sama dengan PoC Arduino kemarin: banner = bukti kasat mata update.

### 2.5 Flash + Serial Monitor
```powershell
cargo espflash flash --monitor
```
- Build → flash → buka serial otomatis. Keluar monitor: **Ctrl+R Ctrl+C**
  (atau tutup terminal).
- Port tidak terdeteksi → tahan **BOOT** → tekan **RST** → lepas BOOT,
  ulangi perintah.
- LULUS R0 = muncul banner `FIRMWARE VERSI 1.0.0` + baris "hidup" berulang.

## 3. Hubungan dengan trek lain

- **Backend (Rust)**: menyediakan broker (Mosquitto), database, dan nanti
  endpoint penyimpan `.bin` + REST report CSV/JSON. R1 publish ke broker ini.
- **OTA (R2)**: alurnya `backend simpan .bin → MQTT: enose/cmd/ota
  {version,url,sha256} → firmware unduh → esp_ota → reboot`.
- **Model AI (nanti)**: keluaran Edge Impulse masuk sebagai komponen C/C++
  ESP-IDF (bukan Arduino) — aplikasi tetap Rust (lihat Revisi v4 desain).

## 4. Troubleshooting klasik

| Gejala | Sebab umum | Obat |
|---|---|---|
| `ldproxy not found` / link error | `export-esp.ps1` belum di-source | Jalankan `. $env:USERPROFILE\export-esp.ps1` di sesi itu |
| `espup install` gagal unduh | kuota/jaringan | ulangi; dia resume—besar memang |
| Build pertama error `cmake`/`ninja` | Build Tools C++ belum lengkap | instal ulang workload "Desktop development with C++" |
| Flash gagal, port hilang | mode download tidak masuk | BOOT+RST dance; coba port `COM` yang lain muncul |
| Serial kosong setelah flash | pakai port USB-OTG native S3 dan baud/log | pastikan `--monitor` jalan; tekan RST pada board |
| `export-esp.ps1` tidak ditemukan | `espup install` belum (selesai) dijalankan | jalankan `espup install` sampai selesai; file lahir di `%USERPROFILE%` |
| `Too long output directory …` saat `Compiling esp-idf-sys` | batas panjang path Windows (260 char) | tambah `target-dir = "C:/enf"` **di dalam seksi `[build]` yang sudah ada** di `.cargo/config.toml` (menambah seksi `[build]` kedua ⇒ error `duplicate key`); hapus folder `target` lama |
| Berhenti di `Blocking waiting for file lock on build directory` | proses cargo lain masih memegang kunci build dir | tutup terminal lain yang kompilasi; bila misterius: End task `cargo.exe`/`rustc.exe`/`espflash.exe` di Task Manager |
| `Python was not found … Failed to locate python` (build `esp-idf-sys`) | installer ESP-IDF butuh Python | `winget install Python.Python.3.12`; buka PowerShell BARU; bila tetap kesamber Store: matikan alias `python.exe`/`python3.exe` di Settings → Apps → Advanced app settings → App execution aliases |

### Catatan lingkungan yang terbukti bekerja (2026-09-19)
- Windows 11, PowerShell; Python 3.12 (winget); toolchain espup 0.17; proyek
  di `C:\Users\Lenovo\enose-firmware`; hasil build dialihkan ke `C:\enf`
  (`target-dir`); tools embuild mengunduh ke `C:\.embuild\espressif`.
- Board: ESP32-S3 N8R2 di **COM9** (USB Serial Device). Keluar monitor
  espflash: `Ctrl+C`.
