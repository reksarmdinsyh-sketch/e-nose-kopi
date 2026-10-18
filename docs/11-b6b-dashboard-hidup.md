# Dok 11 — B6b: Halaman Dashboard Dihidupkan (27-Sep-2026)

## Apa yang berubah

Halaman Dashboard (sebelumnya 100% data dummy) kini membaca **data asli** dari backend REST → MySQL, sama seperti Data Library pada B6a.

### Empat area yang dihidupkan

| Area | Sumber data | Interval poll |
|---|---|---|
| Indikator **Backend** di header | `GET /api/health` | 5 dtk |
| Indikator **DAQ03** di header | `GET /api/devices` → kolom `is_online` (ditulis subscriber dari status MQTT; offline mendadak ditangkap via LWT broker) | 10 dtk |
| Panel **Deteksi Terkini** (hero) | `GET /api/predictions?device=DAQ03&limit=20` → baris pertama | 10 dtk |
| 8 kartu sensor | `GET /api/measurements?limit=1` lalu `GET /api/measurements/{name}/samples` → ringkasan min→maks (V) + sparkline 60 titik | 30 dtk |
| Grafik deret waktu | samples rekaman terbaru (volt, `yDomain=[0,"auto"]`) | 30 dtk |
| **Riwayat Klasifikasi** | 20 prediksi terakhir, kolom Kualitas dari `warmed_up`/`features_in_range` | 10 dtk |

### Keputusan tampilan (disetujui pengguna)

1. **Panel Top-3 probabilitas DIBUANG** — model hanya melaporkan Top-1 di kontrak payload; menampilkan kelas lain berarti mengarang angka. Kursinya diganti **badge kualitas data** (stabil / degraded / payload lawas tanpa bendera).
2. **Kartu sensor = ringkasan rekaman terbaru** — bukan angka ADC sesaat, melainkan rentang **min–maks volt** + arah naik/turun + sparkline deretnya. Ini menjawab pertanyaan "seberapa besar respons sensor selama rekaman ini?"
3. Rekaman yang ditampilkan **selalu yang terbaru**: sesi baru mulai → dashboard ikut bergeser pada poll berikutnya (deps `[latestName]` pada `usePoll`).

### File yang berubah (dashboard/src/)

- `pages/DashboardPage.jsx` — **ditulis ulang**: mock dihapus total, tiga `usePoll` (predictions, measurements, samples).
- `components/layout/Header.jsx` — indikator hidup: `usePoll(api.health)` + `usePoll(api.devices)`; label alat diambil dari id perangkat (DAQ03) + hint firmware & last_seen.
- `components/detection/DetectionPanel.jsx` — **ditulis ulang**: menerima bentuk prediksi backend (ts, prediction, confidence, warmed_up, features_in_range, measurement_name); kolom kanan = `QualityBadge` + kalimat penjelasan.
- `components/sensors/SensorCard.jsx` — **ditulis ulang**: satuan "ADC" → "V", tampil min–maks, sparkline menerima min/max data asli.
- `components/sensors/Sparkline.jsx` — patch pembagian-nol (span=0 pada kanal datar) dan tetap menerima min/max kustom.
- `components/history/HistoryTable.jsx` — **ditulis ulang**: kolom Kualitas (badge) + Sesi rekaman; baris kosong → "Belum ada inferensi".
- `components/history/ExportButtons.jsx` — kolom ekspor disesuaikan dengan log inferensi (tambah Warmed, Fitur-dalam-rentang, Sesi; kolom sensor dihapus karena log inferensi memang tidak menyimpan 8 kanal); meta JSON → "log inferensi asli dari MySQL via backend REST".

### File yang DIHAPUS (sudah tak dirujuk siapa pun)

- `data/mockSeries.js`, `data/mockHistory.js`, `data/contract.js` — sisa era dummy.
- `components/detection/TopClasses.jsx` — sesuai keputusan 1.
- `components/charts/AromaRadar.jsx` — fitur radar sudah dicoret dari proyek sejak kontrak; tidak ada pengimpor.

`grep -rn "TopClasses|AromaRadar|mockSeries|mockHistory|EXAMPLE_PAYLOAD|contract"` → **bersih**.

## Verifikasi di sandbox

- `npm ci` + `npm run build` → **sukses** (2430 modul, 573 kB / gzip 172 kB; peringatan chunk >500 kB diketahui, code-splitting ditunda sengaja).
- `npx oxlint` → **0 error** (1 warning jangka lama: `usePoll` pakai `deps` — pola disengaja).

## Cara membuktikan hidup (di laptop)

1. Jalankan stack B6a persis seperti Dok 10 (Mosquitto + MySQL + `cargo run` + publisher kontinu).
2. `npm run dev` → buka `http://localhost:5173`.
3. **Header**: Backend hijau, DAQ03 hijau dengan hint fw & last_seen.
4. **Deteksi Terkini**: kelas + gauge + talija "w N lalu"; jika sesi degraded (setiap sesi ke-3), badge DEGRADED dengan penjelasan.
5. **Kartu sensor**: min–maks volt + sparkline dari rekaman terbaru; label di kanan bawah grid menyebut nama rekaman & rentang detiknya.
6. **Demo LWT**: matikan publisher tiba-tiba (`Ctrl+C`) → maksimal ±10 dtk indikator DAQ03 **merah** (broker menerbitkan will → subscriber set `is_online=0` → `/api/devices`). Nyalakan lagi → hijau.
7. **Riwayat**: 10 inferensi terbaru; kolom Kualitas menunjukkan DEGRADED pada sesi kelipatan 3; tombol CSV/JSON mengunduh log asli.

## Batas yang disengaja

- Dashboard menampilkan device literal `"DAQ03"` (simulator); belum ada pemilih multi-device.
- Sparkline kartu menampilkan 60 titik terakhir dari rekaman terbaru, bukan "detik ini" — tanpa WebSocket, ini kompromi wajar poll 30 dtk.
- Grafik utama memuat seluruh samples rekaman terbaru (60–100 titik, ringan).

## Ditunda ke B6c / B7

- Pemuatkan PDF langsung dari dashboard (B7, cloud Azure).
- Code-splitting (warning 573 kB → beberapa chunk).
- Pemilih device/rekaman manual di Dashboard.
