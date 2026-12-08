#!/usr/bin/env python3
"""Simulator klien OTA (perangkat tiruan) untuk menguji SERVER OTA 5C.

Mengimplementasikan mesin keadaan sepuluh keadaan (Gambar 10.1 panduan)
sesuai kontrak OTA v1.0, sehingga server OTA, dasbor D4, registri, dan
diagram waktu kampanye dapat diuji sebelum firmware Rust 5A siap.

Ini BUKAN pengganti klien OTA 5A: skenario T-OTA-01..07 yang dinilai tetap
harus dijalankan pada papan ESP32-S3 sungguhan. Semua muatan bertanda
"synthetic": true.

Skenario:
  normal          IDLE → … → CONFIRMED
  gagal_selftest  … → SELF_TEST → ROLLED_BACK(self_test_gagal) → CONFIRMED(rollback_selesai)
  gagal_boot      … → REBOOTING → ROLLED_BACK(boot_gagal_watchdog) → CONFIRMED(rollback_selesai)
  putus_unduh     berhenti menerima potongan di 30 % → FAILED(unduh_tidak_lengkap)
  (hash salah dan turun versi ditolak otomatis bila server mengirim manifes demikian)

Contoh:
  python3 alat_uji/perangkat_ota_tiruan.py --device t01-ota --fw 1.0.0 --skenario normal --sekali
"""
import argparse
import base64
import hashlib
import json
import queue
import threading
import time

from _bersama import Pengenal, argumen_mqtt, kirim, klien, topik, ts

UKURAN_SLOT = 3 * 1024 * 1024


def kode(v: str) -> int:
    a, b, c = (int(x) for x in v.split("-")[0].split("."))
    return a * 10000 + b * 100 + c


class Simulator:
    def __init__(self, a):
        self.a = a
        self.fw = a.fw
        self.slot = "A"
        self.state = "IDLE"
        self.boot = 1
        self.t0 = time.time()
        self.id = Pengenal(a.device, boot=int(time.time()) % 100000)
        self.q: "queue.Queue[tuple[str, dict]]" = queue.Queue()
        self.c = None
        self.selesai = threading.Event()

    # ---------------------------------------------------------------- MQTT
    def T(self, k, s):
        return topik(self.a.tenant, self.a.device, k, s)

    def _inti(self, awalan):
        return {"schema_version": "1.0", "device_id": self.a.device, "msg_id": self.id.baru(awalan),
                "ts": ts(), "ts_sync": True, "uptime_ms": int((time.time() - self.t0) * 1000), "synthetic": True}

    def _online(self, status, alasan):
        m = self._inti("st-")
        m.update({"fw_version": self.fw, "mode": "replay", "status": status, "alasan": alasan, "slot_aktif": self.slot})
        return m

    def sambung(self, alasan="boot"):
        self.t0 = time.time()
        self.c = klien(self.a, f"ota-tiruan-{self.a.device}-{self.boot}")
        self.c.will_set(self.T("state", "online"), json.dumps(self._online("offline", "will")), qos=1, retain=True)
        self.c.on_message = lambda _c, _u, m: self.q.put((m.topic, json.loads(m.payload)))
        siap = threading.Event()

        def on_connect(c, *_):
            c.subscribe(self.T("ota", "offer"), qos=1)
            c.subscribe(self.T("ota", "chunk"), qos=1)
            kirim(c, self.T("state", "online"), self._online("online", alasan), retain=True)
            siap.set()

        self.c.on_connect = on_connect
        self.c.connect(self.a.host, self.a.port, 15)
        self.c.loop_start()
        siap.wait(10)

    def putus(self, terkendali=True):
        if terkendali:
            kirim(self.c, self.T("state", "online"), self._online("offline", "shutdown"), retain=True).wait_for_publish(5)
            self.c.disconnect()
        self.c.loop_stop()
        if not terkendali:
            self.c.socket().close()

    def status(self, state, alasan=None, cid=None, diterima=0, total=0, sasaran=None, slot_sasaran=None):
        m = self._inti("ota-")
        m.update({"campaign_id": cid, "state": state, "state_sebelumnya": self.state if self.state != state else None,
                  "alasan": alasan, "chunk_diterima": diterima, "chunk_total": total,
                  "fw_version_berjalan": self.fw, "fw_version_sasaran": sasaran,
                  "slot_aktif": self.slot, "slot_sasaran": slot_sasaran})
        print(f"[{ts()}] {self.state:>13} → {state:<13} {alasan or ''} {f'{diterima}/{total}' if total else ''}")
        self.state = state
        kirim(self.c, self.T("ota", "status"), m).wait_for_publish(5)

    def ack(self, cid, seq, cocok):
        m = self._inti("ack-")
        m.update({"campaign_id": cid, "seq": seq, "diterima": True, "chunk_hash_cocok": cocok})
        kirim(self.c, self.T("ota", "ack"), m)

    # ---------------------------------------------------------------- alur
    def gagal(self, cid, alasan, mf):
        self.status("FAILED", alasan, cid, sasaran=mf["fw_version"], slot_sasaran=self.lain())
        time.sleep(0.5)
        self.status("IDLE", "kampanye_selesai", cid)

    def lain(self):
        return "B" if self.slot == "A" else "A"

    def kampanye(self, mf):
        cid, n, uk = mf["campaign_id"], mf["chunk_count"], mf["chunk_size_byte"]
        sasaran, slot_s = mf["fw_version"], self.lain()
        self.status("OFFERED", None, cid, total=n, sasaran=sasaran, slot_sasaran=slot_s)
        time.sleep(0.3)
        if mf.get("schema_version") != "1.0" or mf.get("chunk_encoding") != "base64":
            return self.gagal(cid, "manifes_tidak_sah", mf)
        if mf["fw_version_code"] <= kode(self.fw) and not mf["allow_downgrade"]:
            return self.gagal(cid, "versi_turun", mf)
        if kode(self.fw) < mf["min_fw_version_code"]:
            return self.gagal(cid, "manifes_tidak_sah", mf)
        if mf["fw_size_byte"] > UKURAN_SLOT:
            return self.gagal(cid, "ukuran_melebihi_slot", mf)

        buf = bytearray(mf["fw_size_byte"])
        dapat: set[int] = set()
        self.status("DOWNLOADING", None, cid, 0, n, sasaran, slot_s)
        batas = time.time() + mf["timeout_unduh_s"]
        lapor = 0
        berhenti_di = int(n * 0.3) if self.a.skenario == "putus_unduh" else None
        while len(dapat) < n:
            if time.time() > batas:
                return self.gagal(cid, "unduh_tidak_lengkap", mf)
            try:
                t, m = self.q.get(timeout=0.5)
            except queue.Empty:
                continue
            if not t.endswith("/ota/chunk") or m.get("campaign_id") != cid:
                continue
            if berhenti_di is not None and len(dapat) >= berhenti_di:
                continue  # simulasi sambungan unduh macet
            seq = m["seq"]
            data = base64.b64decode(m["data"])
            cocok = hashlib.sha256(data).hexdigest() == m["chunk_sha256"]
            if cocok and 0 <= seq < n:
                off = seq * uk  # tulis ke offset, bukan posisi berjalan → idempoten
                buf[off:off + len(data)] = data
                dapat.add(seq)
            self.ack(cid, seq, cocok)
            if len(dapat) - lapor >= max(1, n // 10):
                lapor = len(dapat)
                self.status("DOWNLOADING", None, cid, lapor, n, sasaran, slot_s)

        self.status("VERIFYING", None, cid, n, n, sasaran, slot_s)
        time.sleep(0.3)
        if hashlib.sha256(buf).hexdigest() != mf["fw_sha256"]:
            return self.gagal(cid, "hash_tidak_cocok", mf)
        self.status("READY_TO_BOOT", None, cid, n, n, sasaran, slot_s)
        self.status("REBOOTING", None, cid, n, n, sasaran, slot_s)
        lama, slot_lama = self.fw, self.slot
        self.putus(terkendali=True)
        time.sleep(2)
        self.boot += 1
        self.id = Pengenal(self.a.device, boot=self.id.boot + 1)

        if self.a.skenario == "gagal_boot":
            # Firmware baru tidak pernah hidup; pengawas waktu memulihkan slot lama.
            time.sleep(min(5, mf["timeout_self_test_s"]))
            self.sambung("boot")
            self.status("ROLLED_BACK", "boot_gagal_watchdog", cid, n, n, sasaran, slot_s)
            self.status("CONFIRMED", "rollback_selesai", cid, sasaran=sasaran)
            self.status("IDLE", "kampanye_selesai", cid)
            return

        self.fw, self.slot = sasaran, slot_s
        self.sambung("boot")
        self.status("SELF_TEST", None, cid, n, n, sasaran, slot_s)
        time.sleep(1)
        if self.a.skenario == "gagal_selftest":
            self.status("ROLLED_BACK", "self_test_gagal", cid, n, n, sasaran, slot_s)
            self.putus(terkendali=True)
            time.sleep(1)
            self.fw, self.slot = lama, slot_lama
            self.id = Pengenal(self.a.device, boot=self.id.boot + 1)
            self.sambung("boot")
            self.status("CONFIRMED", "rollback_selesai", cid, sasaran=sasaran)
        else:
            self.status("CONFIRMED", None, cid, n, n, sasaran)
        self.status("IDLE", "kampanye_selesai", cid)

    def jalan(self):
        self.sambung("boot")
        self.status("IDLE")
        print(f"menunggu manifes di {self.T('ota', 'offer')} (fw {self.fw}, skenario {self.a.skenario})")
        while True:
            t, m = self.q.get()
            if t.endswith("/ota/offer"):
                self.kampanye(m)
                if self.a.sekali:
                    break
        self.putus(terkendali=True)


def main():
    p = argumen_mqtt(argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter))
    p.add_argument("--device", default="t01-ota")
    p.add_argument("--fw", default="1.0.0")
    p.add_argument("--skenario", choices=["normal", "gagal_selftest", "gagal_boot", "putus_unduh"], default="normal")
    p.add_argument("--sekali", action="store_true", help="keluar setelah satu kampanye")
    Simulator(p.parse_args()).jalan()


if __name__ == "__main__":
    main()
