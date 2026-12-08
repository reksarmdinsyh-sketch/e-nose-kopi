"""Fungsi bersama alat uji platform 5C.

Semua alat uji membaca koneksi dari argumen atau variabel lingkungan
(MQTT_HOST, MQTT_PORT, MQTT_USER, MQTT_PASS, MQTT_CA_FILE). Kata sandi tidak
pernah ditulis di berkas ini.
"""
import argparse
import itertools
import json
import os
import ssl
import time
from datetime import datetime, timezone

import paho.mqtt.client as mqtt

VERSI = "1.0"


def argumen_mqtt(p: argparse.ArgumentParser) -> argparse.ArgumentParser:
    p.add_argument("--host", default=os.environ.get("MQTT_HOST", "127.0.0.1"))
    p.add_argument("--port", type=int, default=int(os.environ.get("MQTT_PORT", "1883")))
    p.add_argument("--user", default=os.environ.get("MQTT_USER"))
    p.add_argument("--password", default=os.environ.get("MQTT_PASS"))
    p.add_argument("--ca", default=os.environ.get("MQTT_CA_FILE"))
    p.add_argument("--tenant", default=os.environ.get("TENANT", "kel-01"))
    return p


def klien(a, client_id: str, clean: bool = True) -> mqtt.Client:
    c = mqtt.Client(mqtt.CallbackAPIVersion.VERSION2, client_id=client_id, clean_session=clean)
    if a.user:
        c.username_pw_set(a.user, a.password)
    if a.ca:
        c.tls_set(ca_certs=a.ca, tls_version=ssl.PROTOCOL_TLS_CLIENT)
    return c


def ts(t: float | None = None) -> str:
    d = datetime.fromtimestamp(t if t is not None else time.time(), tz=timezone.utc)
    return d.strftime("%Y-%m-%dT%H:%M:%S.") + f"{d.microsecond // 1000:03d}Z"


def topik(tenant: str, dev: str, kategori: str, sub: str) -> str:
    return f"iot5/{tenant}/{dev}/{kategori}/{sub}"


class Pengenal:
    """msg_id unik per perangkat: {device}-{boot}-{penghitung} (kontrak §3)."""

    def __init__(self, dev: str, boot: int | None = None):
        self.dev = dev
        self.boot = boot if boot is not None else int(time.time()) % 100000
        self._n = itertools.count(1)

    def baru(self, awalan: str = "") -> str:
        return f"{self.dev}-{awalan}{self.boot}-{next(self._n):07d}"


def inti(dev: str, msg_id: str, fw: str, mode: str, t0: float, synthetic: bool = True, ts_sync: bool = True) -> dict:
    return {
        "schema_version": VERSI,
        "device_id": dev,
        "msg_id": msg_id,
        "ts": ts(),
        "ts_sync": ts_sync,
        "uptime_ms": int((time.time() - t0) * 1000),
        "fw_version": fw,
        "mode": mode,
        "synthetic": synthetic,
    }


def kirim(c: mqtt.Client, t: str, muatan: dict | bytes | str, qos: int = 1, retain: bool = False):
    data = muatan if isinstance(muatan, (bytes, str)) else json.dumps(muatan, separators=(",", ":"))
    return c.publish(t, data, qos=qos, retain=retain)
