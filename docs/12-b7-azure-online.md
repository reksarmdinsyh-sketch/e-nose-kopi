# Bab 12 — B7: Sistem Online di Azure (catatan produksi)

> Status: **LIVE** sejak 28 Sep 2026 · Dashboard publik: `http://85.211.192.117:8080`
> Dokumen ini catatan operasional "gedung awan" — apa yang terpasang, di mana,
> dan kalau rusak, diperbaiki dengan cara apa. Tulisan untuk diri sendiri di
> masa depan (dan dosen yang penasaran).

---

## 1. Peta komponen produksi

| Komponen | Lokasi | Keterangan |
|---|---|---|
| VM Azure | `enose-vm` (Ubuntu 24.04, B-series, Malaysia West) | IP publik `85.211.192.117` |
| Backend | `/home/azureuser/enose/backend/target/release/enose-backend` | Rust — MQTT→MySQL + REST + static |
| Systemd unit | `/etc/systemd/system/enose-backend.service` | `Restart=always`, After mysql+mosquitto |
| Dashboard | `/home/azureuser/enose/dashboard-dist/` | hasil `npm run build` SPA |
| Konfigurasi backend | `/home/azureuser/enose/.env` | dotenvy terikat **WorkingDirectory** `/home/azureuser/enose` |
| Broker | Mosquitto 2.0.18 | conf: `/etc/mosquitto/conf.d/enose.conf` (salinan repo: `deploy/mosquitto-enose.conf`) |
| Database | MySQL `enose_kopi` | user `enose` |
| Pintu NSG | 22 ssh · 80 http · 1883 mqtt · 8080 http-api · **18083 mqtt-alt** (priority 370) |

Health check napas: `curl http://85.211.192.117:8080/api/health`.

## 2. Pola broker dua pintu (per_listener_settings)

```
per_listener_settings true
listener 1883 0.0.0.0
allow_anonymous false
password_file /etc/mosquitto/passwd
listener 18083 0.0.0.0
allow_anonymous false
password_file /etc/mosquitto/passwd
```

- Pintu 1883: backend lokal + alat Kelas A.
- Pintu 18083: jalan tikus bila jaringan pengirim menyaring 1883.
- **HUKUM BESI:** `allow_anonymous`/`password_file` hanya boleh satu tulisan
  per listener dan wajib `per_listener_settings true`. Kalau lupa, Mosquitto
  gagal start → `journalctl -xeu mosquitto` dan log asli di
  `/var/log/mosquitto/mosquitto.log`.
- Ganti/tambah user: `sudo mosquitto_passwd /etc/mosquitto/passwd <nama>`
  (**TANPA `-c`** — `-c` menimpa file, menghapus user lain!), lalu
  `sudo systemctl reload mosquitto`.

## 3. Buku manual kasus 1 Okt 2026 (lompat-lompat, tapi tiap error jujur)

| Gejala | Sebab sebenarnya | Obat |
|---|---|---|
| `Connection refused: Not authorized` dari laptop | `.env` placeholder → password broker != backend (awal) | samakan password broker & `.env` via `mosquitto_passwd` + nano |
| error sama padahal password sudah sama | MQTTX manual lolos ⇒ paket laptop memang anonim | **publisher.js versi lama tidak membaca env auth** → timpa dengan file repo |
| broker gagal start setelah tambah listener | allow_anonymous/password_file tercetak dua kali | lebur jadi 1 file + `per_listener_settings true` + `systemctl reset-failed` sebelum restart |
| publisher OK, dashboard kosong, Alat merah | backend kehilangan broker sejak drama restart | `sudo systemctl restart enose-backend` → tunggu lima centang |
| `command not found` saat set `$env:` | perintah PowerShell diketik DI SSH | bedakan prompt: `PS C:\...` (laptop) vs `azureuser@enose-vm:~$` (VM) |

**Detektif wajib:** buku tamu Mosquitto = `sudo tail -25 /var/log/mosquitto/mosquitto.log`
(Connection dari siapa, diterima/ditolak, sebagai user apa — `u'enose'`).

## 4. Uji asap backend (lima centang)

`journalctl -u enose-backend -n 15 --no-pager` setelah (re)start:
startup → `MySQL tersambung ✔` → `subscribe enose/# ✔` → `file statis ✔` → `REST API 0.0.0.0:8080 ✔`

## 5. Prosedur rutin

**Deploy backend baru (incremental):**
```
scp <patch> ke VM → cp ke src → source $HOME/.cargo/env && cd ~/enose/backend
cargo build --release   # hanya file berubah → ±1–2 mnt
sudo systemctl restart enose-backend
```

**Isi data dummy dari mana pun:**
```powershell
$env:BROKER_URL="mqtt://85.211.192.117:18083"  # atau :1883 bila jaringan aman
$env:MQTT_USER="enose"; $env:MQTT_PASS="…"; $env:HURRY="1"
node publisher.js   # HURRY memadatkan sesi → instan
```

**PDF invoice:** dashboard → Data Library → klik rekaman → Unduh PDF
(per sesi; generatornya di `backend/src/report.rs`, diuji via `cargo test report`).

## 6. Jurus Deallocate (hemat kredit Azure Student)

- VM tetap makan kredit saat **Running**. Saat libur/tidur panjang:
  Portal → `enose-vm` → **🛑 Stop** → pastikan status **"Stopped (deallocated)"**
  (kalau tulisannya hanya "Stopped", kredit komputasi masih berjalan!).
- Nyalakan kembali: **Start** → tunggu ±2 menit → cek dashboard.
- ⚠️ **RISIKO IP BERUBAH:** kalau IP publik bersifat *Dynamic*, nilai
  `85.211.192.117` bisa berubah setelah siklus deallocate–start. Cek:
  Portal → VM → Networking → Public IP → *Static* (disarankan diubah agar
  dashboard/kontrak Kelas A tidak pindah-pindah alamat).
- Selama deallocated: disk & data **AMAN** (hanya komputasi yang berhenti);
  saat start ulang, systemd membangunkan backend + broker + MySQL otomatis.
