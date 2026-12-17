# Platform IoT5 5C untuk Railway: satu kontainer berisi Mosquitto (akun + ACL) dan
# platform Rust (ingestion, server OTA, REST, dasbor). MySQL = layanan Railway terpisah.
FROM rust:1-bookworm AS bangun
WORKDIR /src/platform
COPY platform/Cargo.toml platform/Cargo.lock ./
COPY platform/src ./src
COPY platform/ingestion ./ingestion
COPY platform/ota_server ./ota_server
COPY platform/skema ./skema
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
      mosquitto mosquitto-clients python3 python3-pymysql python3-cryptography ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app/platform
COPY --from=bangun /src/platform/target/release/iot5-platform ./target/release/iot5-platform
COPY platform/skema ./skema
COPY platform/dasbor/dist ./dasbor/dist
COPY platform/basisdata ./basisdata
COPY deploy/mosquitto/iot5_acl /app/iot5_acl
COPY deploy/railway/mulai.sh deploy/railway/terapkan_skema.py /app/
EXPOSE 8081 1883
CMD ["bash", "/app/mulai.sh"]
