#!/usr/bin/env python3
"""Penerbit tiruan — perangkat palsu yang menerbitkan muatan sesuai kontrak v1.0.

SELURUH muatan bertanda "synthetic": true (Bagian 1.5 panduan) dan berasal
dari pembangkit acak berbenih. Data ini dipakai untuk menguji platform
sebelum papan 5A siap dan untuk uji beban; platform mengecualikannya dari
statistik laporan akhir.

Perangkat yang dipakai harus terdaftar di tabel `perangkat` dengan jenis
'tiruan' (lihat basisdata/contoh_perangkat.sql).

Contoh:
  python3 alat_uji/penerbit_tiruan.py --perangkat t01-b01 t01-b02 --durasi 120
  python3 alat_uji/penerbit_tiruan.py --tugas regresi --durasi 60
  python3 alat_uji/penerbit_tiruan.py --putus-di 30   # hilang kontak (pesan wasiat)
"""
import argparse
import json
import random
import threading
import time

from _bersama import Pengenal, argumen_mqtt, inti, kirim, klien, topik

LABEL = ["etanol", "etilena", "amonia", "asetaldehida", "aseton", "toluena"]
GAS = ["etilena", "co"]


class Perangkat:
    def __init__(self, a, dev: str, benih: int):
        self.a, self.dev = a, dev
        self.rng = random.Random(benih)
        self.t0 = time.time()
        self.id = Pengenal(dev)
        self.fw = a.fw
        self.c = klien(a, f"tiruan-{dev}")
        # Pesan wasiat: msg_id baru tiap sambungan (kontrak §4.5).
        wasiat = self._online("offline", "will", self.id.baru("will-"))
        self.c.will_set(topik(a.tenant, dev, "state", "online"), json.dumps(wasiat), qos=1, retain=True)
        self.c.on_connect = lambda c, *_: kirim(c, topik(a.tenant, dev, "state", "online"),
                                                self._online("online", "boot", self.id.baru("st-")), retain=True)

    def _online(self, status, alasan, msg_id):
        m = inti(self.dev, msg_id, self.fw, self.a.mode, self.t0)
        m.update({"status": status, "alasan": alasan, "slot_aktif": "A"})
        return m

    def inferensi(self):
        m = inti(self.dev, self.id.baru(), self.fw, self.a.mode, self.t0)
        m.update({"model_id": "TIRUAN-v1", "model_sha256": "0" * 64, "tugas": self.a.tugas,
                  "latensi_inferensi_us": int(self.rng.gauss(1800, 250)),
                  "sumber_cuplikan": "TIRUAN:acak" if self.a.mode == "replay" else None})
        if self.a.tugas == "klasifikasi":
            skor = [self.rng.random() ** 3 for _ in LABEL]
            s = sum(skor)
            skor = [round(x / s, 4) for x in skor]
            i = max(range(len(skor)), key=skor.__getitem__)
            m.update({"label": LABEL[i], "label_idx": i, "skor": skor, "nilai": None, "nilai_satuan": None})
        else:
            m.update({"label": None, "label_idx": None, "skor": None,
                      "nilai": {g: round(abs(self.rng.gauss(50, 20)), 2) for g in GAS}, "nilai_satuan": "ppm"})
        return m

    def raw(self):
        m = inti(self.dev, self.id.baru(), self.fw, self.a.mode, self.t0)
        adc = [int(self.rng.gauss(12000, 400)) for _ in range(4)]
        m.update({"kanal": ["s00", "s01", "s02", "s03"], "nilai_adc": adc, "nilai_satuan": "LSB",
                  "resistansi_kohm": [round(40000 / max(x, 1), 3) for x in adc],
                  "suhu_c": round(self.rng.gauss(27, 0.5), 2), "kelembapan_rh": round(self.rng.gauss(65, 2), 1)})
        return m

    def health(self):
        m = inti(self.dev, self.id.baru(), self.fw, self.a.mode, self.t0)
        m.update({"heap_bebas_byte": self.rng.randint(150_000, 200_000), "rssi_dbm": self.rng.randint(-75, -45),
                  "reconnect_count": 0, "publish_gagal_count": 0, "reset_reason": "POWERON", "slot_aktif": "A"})
        return m

    def alarm(self):
        m = inti(self.dev, self.id.baru(), self.fw, self.a.mode, self.t0)
        m.update({"jenis": "ambang_gas", "tingkat": "peringatan", "nilai_pemicu": 512.0, "ambang": 500.0,
                  "pesan": "Ambang gas terlampaui (tiruan)"})
        return m

    def jalan(self, berhenti: threading.Event):
        a, T = self.a, lambda k, s: topik(self.a.tenant, self.dev, k, s)
        self.c.connect(a.host, a.port, 15)
        self.c.loop_start()
        n = 0
        mulai = time.time()
        while not berhenti.is_set():
            dt = time.time() - mulai
            if a.putus_di and dt >= a.putus_di:
                # Simulasi hilang daya: tutup soket tanpa DISCONNECT → broker menerbitkan wasiat.
                self.c.loop_stop()
                self.c.socket().close()
                print(f"{self.dev}: sambungan diputus paksa pada t={dt:.0f}s (wasiat diharapkan)")
                return
            kirim(self.c, T("telemetry", "inference"), self.inferensi(), qos=1)
            kirim(self.c, T("telemetry", "raw"), self.raw(), qos=0)
            if n % 30 == 0:
                kirim(self.c, T("telemetry", "health"), self.health(), qos=1)
            if a.alarm_tiap and n and n % a.alarm_tiap == 0:
                kirim(self.c, T("event", "alarm"), self.alarm(), qos=1)
            n += 1
            berhenti.wait(1.0 / a.laju)
        # Berhenti terkendali: umumkan luring sebelum memutus (keadaan "luring terberitahu").
        kirim(self.c, T("state", "online"), self._online("offline", "shutdown", self.id.baru("st-")), retain=True).wait_for_publish(5)
        self.c.disconnect()
        self.c.loop_stop()
        print(f"{self.dev}: {n} inferensi terbit, berhenti terkendali")


def main():
    p = argumen_mqtt(argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter))
    p.add_argument("--perangkat", nargs="+", default=["t01-b01"])
    p.add_argument("--fw", default="1.0.0")
    p.add_argument("--mode", choices=["replay", "live"], default="replay")
    p.add_argument("--tugas", choices=["klasifikasi", "regresi"], default="klasifikasi")
    p.add_argument("--laju", type=float, default=1.0, help="inferensi per detik (kontrak: maks 1)")
    p.add_argument("--durasi", type=float, default=60)
    p.add_argument("--alarm-tiap", type=int, default=45, help="satu alarm tiap N inferensi; 0 = tanpa alarm")
    p.add_argument("--putus-di", type=float, default=0, help="putus paksa setelah N detik")
    p.add_argument("--benih", type=int, default=20262027)
    a = p.parse_args()

    berhenti = threading.Event()
    th = [threading.Thread(target=Perangkat(a, d, a.benih + i).jalan, args=(berhenti,)) for i, d in enumerate(a.perangkat)]
    for t in th:
        t.start()
    try:
        berhenti.wait(a.durasi)
    except KeyboardInterrupt:
        pass
    berhenti.set()
    for t in th:
        t.join()


if __name__ == "__main__":
    main()
