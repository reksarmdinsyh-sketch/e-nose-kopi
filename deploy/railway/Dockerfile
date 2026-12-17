# Platform IoT5 5C untuk Railway: satu kontainer berisi Mosquitto (akun + ACL) dan
# platform Rust (ingestion, server OTA, REST, dasbor), ditambah alat uji dan rantai
# laporan (Python, gnuplot, LaTeX) agar semua uji dapat dijalankan dari tab Console.
# MySQL = layanan Railway terpisah.
FROM rust:1-bookworm AS bangun
WORKDIR /src/platform
COPY platform/Cargo.toml platform/Cargo.lock ./
COPY platform/src ./src
COPY platform/ingestion ./ingestion
COPY platform/ota_server ./ota_server
COPY platform/skema ./skema
RUN cargo build --release --locked

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
      mosquitto mosquitto-clients python3 python3-pip \
      ca-certificates curl procps gnuplot-nox poppler-utils \
      texlive-latex-base texlive-latex-recommended texlive-latex-extra texlive-fonts-recommended texlive-pictures \
    && rm -rf /var/lib/apt/lists/*
COPY laporan_otomatis/requirements.txt /tmp/req.txt
# Semua pustaka Python lewat pip (bukan apt): pip tidak dapat mengganti paket milik Debian.
# cryptography dibutuhkan PyMySQL untuk autentikasi caching_sha2_password MySQL 8+.
RUN pip3 install --no-cache-dir --break-system-packages -r /tmp/req.txt cryptography
# Tata letak sama dengan repo (REPO = /app), sehingga skrip alat_uji/laporan berjalan apa adanya.
WORKDIR /app/platform
COPY --from=bangun /src/platform/target/release/iot5-platform ./target/release/iot5-platform
COPY platform/skema ./skema
COPY platform/dasbor/dist ./dasbor/dist
COPY platform/basisdata ./basisdata
COPY platform/alat_uji ./alat_uji
COPY laporan_otomatis /app/laporan_otomatis
COPY dok /app/dok
COPY kontrak /app/kontrak
COPY deploy /app/deploy
COPY deploy/mosquitto/iot5_acl /app/iot5_acl
COPY deploy/railway/mulai.sh deploy/railway/terapkan_skema.py /app/
EXPOSE 8080 1883
CMD ["bash", "/app/mulai.sh"]
