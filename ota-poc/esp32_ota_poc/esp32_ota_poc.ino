// ============================================================
// esp32_ota_poc.ino — Bukti konsep OTA via ThingsBoard
// Board: ESP32 klasik (PoC meja) / ESP32-S3 N8R2 (board proyek)
//   → ESP32-S3 N8R2: Arduino IDE pilih "ESP32S3 Dev Module",
//     Flash Size 8MB, USB CDC On Boot = Enabled (kalau Serial kosong).
// Library: "ThingsBoard" by thingsboard (SDK TERBARU)
//
// Sketch ini disusun mengikuti contoh resmi bawaan library:
//   File → Examples → ThingsBoard → 0011-esp8266_esp32_subscribe_OTA_MQTT
// (Jika nanti ada perbedaan, contoh bawaan adalah sumber kebenaran —
//  dia selalu cocok dengan versi library yang terpasang.)
// ============================================================

#include <WiFi.h>
#include <Arduino_MQTT_Client.h>
#include <OTA_Firmware_Update.h>
#include <ThingsBoard.h>
#include <Espressif_Updater.h>

// ================== KONFIGURASI (WAJIB DIISI) ==================
constexpr char WIFI_SSID[]     = "Mpruy";           // WiFi 2,4 GHz!
constexpr char WIFI_PASSWORD[] = "PASSWORD_WIFI";   // isi password WiFi-mu
constexpr char THINGSBOARD_SERVER[] = "thingsboard.cloud";
constexpr char TOKEN[] = "sYu23mlZKLmzNRKLQ3vP";  // device esp32-ota-poc

// ==== IDENTITAS FIRMWARE — yang diubah tiap versi ====
constexpr char CURRENT_FIRMWARE_TITLE[]   = "enose-ota-poc";
constexpr char CURRENT_FIRMWARE_VERSION[] = "1.0.0";   // nanti: "1.0.1"

constexpr uint16_t THINGSBOARD_PORT       = 1883U;
constexpr uint8_t  FIRMWARE_FAILURE_RETRIES = 12U;
constexpr uint16_t FIRMWARE_PACKET_SIZE     = 4096U; // ukuran potongan unduhan (chunk)
// Buffer terima HARUS lebih besar dari chunk + overhead pesan
constexpr uint16_t MAX_MESSAGE_RECEIVE_SIZE = 8U * 1024U;
constexpr uint16_t MAX_MESSAGE_SEND_SIZE    = 512U;
constexpr uint32_t SERIAL_DEBUG_BAUD        = 115200U;

// ---------- Susunan klien (pola baru library: disusun berlapis) ----------
WiFiClient espClient;                    // lapis 1: transport TCP/WiFi
Arduino_MQTT_Client mqttClient(espClient); // lapis 2: protokol MQTT
OTA_Firmware_Update<> ota;               // API OTA ThingsBoard
const std::array<IAPI_Implementation*, 1U> apis = { &ota };
ThingsBoard tb(mqttClient, MAX_MESSAGE_RECEIVE_SIZE, MAX_MESSAGE_SEND_SIZE,
               Default_Max_Stack_Size, apis); // lapis 3: API ThingsBoard
Espressif_Updater<> updater;             // penulis firmware ke flash (ESP32)

bool currentFWSent = false;
bool updateRequestSent = false;

// ------------------------------ WiFi ------------------------------
void InitWiFi() {
  Serial.printf("Menyambung WiFi %s", WIFI_SSID);
  WiFi.begin(WIFI_SSID, WIFI_PASSWORD);
  while (WiFi.status() != WL_CONNECTED) {
    delay(500);
    Serial.print(".");
  }
  Serial.printf(" OK — IP %s\n", WiFi.localIP().toString().c_str());
}

bool reconnect() {
  if (WiFi.status() == WL_CONNECTED) return true;
  InitWiFi();
  return true;
}

// -------------------------- Callback OTA --------------------------
void update_starting_callback() {
  Serial.println("[OTA] Ada firmware baru — mulai mengunduh…");
}

void finished_callback(const bool & success) {
  if (success) {
    Serial.println("[OTA] Selesai ✔ — reboot ke firmware baru");
    esp_restart(); // ESP32: restart resmi ala ESP-IDF
    return;
  }
  Serial.println("[OTA] GAGAL ✖ — tetap di firmware lama (rollback)");
}

void progress_callback(const size_t & current, const size_t & total) {
  Serial.printf("[OTA] Progres: %.1f%%\n",
                static_cast<float>(current * 100U) / total);
}

// ------------------------------ Setup ------------------------------
void setup() {
  Serial.begin(SERIAL_DEBUG_BAUD);
  delay(1000);
  // PENANDA KASAT MATA: kalau tulisan ini berubah pasca-OTA → update BERHASIL
  Serial.printf("\n===== E-NOSE OTA PoC — FIRMWARE VERSI %s =====\n",
                CURRENT_FIRMWARE_VERSION);
  InitWiFi();
}

// ------------------------------ Loop -------------------------------
void loop() {
  delay(1000);

  if (!reconnect()) return;

  if (!tb.connected()) {
    Serial.printf("Menyambung ke ThingsBoard %s…\n", THINGSBOARD_SERVER);
    if (!tb.connect(THINGSBOARD_SERVER, TOKEN, THINGSBOARD_PORT)) {
      Serial.println("  gagal, coba lagi…");
      return;
    }
    Serial.println("  ThingsBoard terhubung ✔");
    // Sesi MQTT baru = kiriman & langganan lama sudah tidak berlaku,
    // jadi kedua flag WAJIB di-reset agar dikirim/dipasang ulang.
    // Tanpa ini, pasca reconnect (WiFi putus-nyambung) tab Attributes
    // di ThingsBoard tidak pernah terisi (bug yang kita temui 09-09).
    currentFWSent = false;
    updateRequestSent = false;
  }

  // Kirim identitas firmware sekali → mengisi tab Attributes di ThingsBoard
  if (!currentFWSent) {
    currentFWSent = ota.Firmware_Send_Info(CURRENT_FIRMWARE_TITLE,
                                           CURRENT_FIRMWARE_VERSION);
  }

  // Berlangganan penugasan OTA sekali. Saat kamu nanti menekan
  // "Assign to device" di ThingsBoard, ESP32 otomatis mulai mengunduh.
  if (!updateRequestSent) {
    Serial.println("[OTA] Menunggu penugasan firmware…");
    const OTA_Update_Callback callback(
      CURRENT_FIRMWARE_TITLE, CURRENT_FIRMWARE_VERSION, &updater,
      &finished_callback, &progress_callback, &update_starting_callback,
      FIRMWARE_FAILURE_RETRIES, FIRMWARE_PACKET_SIZE);
    updateRequestSent = ota.Subscribe_Firmware_Update(callback);
  }

  tb.loop(); // wajib: menjaga MQTT & memproses chunk OTA
}
