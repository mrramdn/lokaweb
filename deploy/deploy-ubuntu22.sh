#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# LokaWeb Deployment Script - Ubuntu 22.04 LTS (4 GB RAM, 20 GB Storage)
# Domain : lokaweb.rivaldigunawanyusuf.com
# Ports  : API=47311, Web=47312 (override via env API_PORT=... WEB_PORT=...)
# Path   : /var/www/lokaweb
# Note   : Tanpa Docker agar hemat RAM dan disk pada VPS bersama.
# ==============================================================================

DOMAIN="${DOMAIN:-lokaweb.rivaldigunawanyusuf.com}"
API_PORT="${API_PORT:-47311}"
WEB_PORT="${WEB_PORT:-47312}"
APP_DIR="${APP_DIR:-/var/www/lokaweb}"
REPO_URL="${REPO_URL:-https://github.com/rivaldigunawanyusuf/lokaweb.git}"
DB_NAME="${DB_NAME:-lokaweb}"
DB_USER="${DB_USER:-lokaweb}"
CERTBOT_EMAIL="${CERTBOT_EMAIL:-rivaldigunawanyusuf@gmail.com}"
RUN_USER="$(id -un)"

SUDO=""
if [ "$(id -u)" -ne 0 ]; then
  SUDO="sudo"
fi

echo "==> [1/10] Memeriksa resource server dan ketersediaan port..."
free -h
df -h /

check_port() {
  local port="$1"
  local label="$2"
  local svc="$3"
  if ss -tuln | awk '{print $5}' | grep -qE "(:|\\])${port}$"; then
    if systemctl is-active --quiet "$svc" 2>/dev/null; then
      echo "[INFO] Port ${port} (${label}) sudah dipakai oleh ${svc} (mode re-deploy)."
    else
      echo "[ERROR] Port ${port} (${label}) sudah dipakai proses lain!"
      $SUDO ss -tulnp | grep -E "(:|\\])${port}([[:space:]]|$)" || true
      echo "Jalankan ulang dengan port berbeda, contoh:"
      echo "  API_PORT=48311 WEB_PORT=48312 bash $0"
      exit 1
    fi
  else
    echo "[OK] Port ${port} (${label}) tersedia."
  fi
}

check_port "$API_PORT" "Rust API" "lokaweb-api.service"
check_port "$WEB_PORT" "SvelteKit Web" "lokaweb-web.service"

echo "==> [2/10] Menyiapkan swap 2 GB (mencegah OOM saat build Rust di RAM 4 GB)..."
if [ -z "$(swapon --show --noheadings)" ]; then
  $SUDO fallocate -l 2G /swapfile
  $SUDO chmod 600 /swapfile
  $SUDO mkswap /swapfile
  $SUDO swapon /swapfile
  if ! grep -q "^/swapfile " /etc/fstab; then
    echo '/swapfile none swap sw 0 0' | $SUDO tee -a /etc/fstab >/dev/null
  fi
  $SUDO sysctl -w vm.swappiness=20 >/dev/null
  echo 'vm.swappiness=20' | $SUDO tee /etc/sysctl.d/99-lokaweb-swap.conf >/dev/null
  echo "[OK] Swap 2 GB aktif."
else
  echo "[OK] Swap sudah aktif."
fi

echo "==> [3/10] Menginstal dependensi sistem (PostgreSQL, Nginx, Certbot, Node 22, Rust)..."
$SUDO apt-get update -y
$SUDO apt-get install -y --no-install-recommends \
  git curl ca-certificates gnupg build-essential pkg-config libssl-dev \
  postgresql postgresql-contrib nginx certbot python3-certbot-nginx openssl

if ! command -v node >/dev/null 2>&1 || [ "$(node -v | sed 's/^v//' | cut -d. -f1)" -lt 20 ]; then
  curl -fsSL https://deb.nodesource.com/setup_22.x | ${SUDO:+$SUDO -E} bash -
  $SUDO apt-get install -y nodejs
fi

if ! command -v pnpm >/dev/null 2>&1; then
  $SUDO npm install -g pnpm@10
fi

if [ ! -f "$HOME/.cargo/env" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
fi
# shellcheck source=/dev/null
source "$HOME/.cargo/env"
rustc --version
node -v
pnpm -v

echo "==> [4/10] Mengambil source code ke ${APP_DIR}..."
if [ ! -d "$APP_DIR" ]; then
  $SUDO mkdir -p "$APP_DIR"
  $SUDO chown "$RUN_USER:$RUN_USER" "$APP_DIR"
fi

if [ -d "$APP_DIR/.git" ]; then
  git -C "$APP_DIR" pull --ff-only origin main
else
  git clone "$REPO_URL" "$APP_DIR"
fi

mkdir -p "$APP_DIR/bin" "$APP_DIR/data/uploads"
chmod 755 "$APP_DIR/data/uploads"

echo "==> [5/10] Menyiapkan database PostgreSQL (${DB_NAME})..."
$SUDO systemctl enable --now postgresql

if [ -f "$APP_DIR/.env" ]; then
  DB_PASS="$(grep -E '^DATABASE_URL=' "$APP_DIR/.env" | sed -E 's|^postgres://[^:]+:([^@]+)@.*|\1|' || true)"
fi
if [ -z "${DB_PASS:-}" ]; then
  DB_PASS="$(openssl rand -hex 20)"
fi

sudo -u postgres psql -v ON_ERROR_STOP=1 <<SQL
DO \$\$
BEGIN
  IF NOT EXISTS (SELECT FROM pg_catalog.pg_roles WHERE rolname = '${DB_USER}') THEN
    CREATE ROLE ${DB_USER} WITH LOGIN PASSWORD '${DB_PASS}';
  END IF;
END
\$\$;
SQL

if ! sudo -u postgres psql -tAc "SELECT 1 FROM pg_database WHERE datname='${DB_NAME}'" | grep -q 1; then
  sudo -u postgres createdb -O "${DB_USER}" "${DB_NAME}"
fi
sudo -u postgres psql -v ON_ERROR_STOP=1 -c "GRANT ALL PRIVILEGES ON DATABASE ${DB_NAME} TO ${DB_USER};"
sudo -u postgres psql -v ON_ERROR_STOP=1 -d "${DB_NAME}" -c "GRANT ALL ON SCHEMA public TO ${DB_USER};"

echo "==> [6/10] Membuat file konfigurasi produksi ${APP_DIR}/.env..."
if [ ! -f "$APP_DIR/.env" ]; then
  cat > "$APP_DIR/.env" <<EOF
# Rust Axum API
PORT=${API_PORT}
DATABASE_URL=postgres://${DB_USER}:${DB_PASS}@127.0.0.1:5432/${DB_NAME}
DB_MAX_CONNECTIONS=10
RUST_LOG=lokaweb_api=info,tower_http=warn
COOKIE_SECURE=true
UPLOADS_DIR=${APP_DIR}/data/uploads

# SvelteKit Node adapter
HOST=127.0.0.1
API_INTERNAL_URL=http://127.0.0.1:${API_PORT}
PUBLIC_APP_URL=https://${DOMAIN}

# Optional external AI keys (isi jika diperlukan)
GEMINI_API_KEY=
OPENAI_API_KEY=
OPENROUTER_API_KEY=
META_AI_API_KEY=
EOF
  chmod 600 "$APP_DIR/.env"
  echo "[OK] File .env dibuat."
else
  echo "[INFO] File .env sudah ada, dipertahankan."
fi

echo "==> [7/10] Build Rust API (hemat RAM + bersih cache disk) & SvelteKit..."
cd "$APP_DIR"
CARGO_BUILD_JOBS=2 CARGO_PROFILE_RELEASE_STRIP=symbols \
  cargo build --release --manifest-path apps/api/Cargo.toml
cp target/release/lokaweb-api bin/lokaweb-api
chmod +x bin/lokaweb-api
cargo clean
rm -rf "$HOME/.cargo/registry/cache" "$HOME/.cargo/git/checkouts"

pnpm install --frozen-lockfile || pnpm install
NODE_OPTIONS="--max-old-space-size=1536" pnpm --filter @lokaweb/web build
pnpm store prune

echo "==> [8/10] Membuat & menjalankan service systemd..."
NODE_BIN="$(command -v node)"

$SUDO tee /etc/systemd/system/lokaweb-api.service >/dev/null <<EOF
[Unit]
Description=LokaWeb Rust API (Axum + PostgreSQL)
After=network.target postgresql.service
Requires=postgresql.service

[Service]
Type=simple
User=${RUN_USER}
WorkingDirectory=${APP_DIR}
EnvironmentFile=${APP_DIR}/.env
ExecStart=${APP_DIR}/bin/lokaweb-api
Restart=always
RestartSec=5
MemoryMax=512M
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
EOF

$SUDO tee /etc/systemd/system/lokaweb-web.service >/dev/null <<EOF
[Unit]
Description=LokaWeb SvelteKit Frontend (adapter-node)
After=network.target lokaweb-api.service

[Service]
Type=simple
User=${RUN_USER}
WorkingDirectory=${APP_DIR}/apps/web
Environment=NODE_ENV=production
Environment=HOST=127.0.0.1
Environment=PORT=${WEB_PORT}
Environment=ORIGIN=https://${DOMAIN}
Environment=API_INTERNAL_URL=http://127.0.0.1:${API_PORT}
Environment=BODY_SIZE_LIMIT=10M
ExecStart=${NODE_BIN} ${APP_DIR}/apps/web/build/index.js
Restart=always
RestartSec=5
MemoryMax=512M
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
EOF

$SUDO systemctl daemon-reload
$SUDO systemctl enable --now lokaweb-api.service lokaweb-web.service
$SUDO systemctl restart lokaweb-api.service lokaweb-web.service

sleep 3
curl -sf "http://127.0.0.1:${API_PORT}/api/health" && echo ""
curl -sfI "http://127.0.0.1:${WEB_PORT}/" | head -n 5

echo "==> [9/10] Konfigurasi Nginx reverse proxy untuk ${DOMAIN}..."
$SUDO tee "/etc/nginx/sites-available/${DOMAIN}" >/dev/null <<EOF
server {
    listen 80;
    listen [::]:80;
    server_name ${DOMAIN};

    client_max_body_size 10m;

    location /api/ {
        proxy_pass http://127.0.0.1:${API_PORT};
        proxy_http_version 1.1;
        proxy_set_header Host \$host;
        proxy_set_header X-Real-IP \$remote_addr;
        proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto \$scheme;
        proxy_read_timeout 60s;
    }

    location /uploads/ {
        proxy_pass http://127.0.0.1:${API_PORT};
        proxy_http_version 1.1;
        proxy_set_header Host \$host;
        proxy_set_header X-Real-IP \$remote_addr;
        proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto \$scheme;
    }

    location / {
        proxy_pass http://127.0.0.1:${WEB_PORT};
        proxy_http_version 1.1;
        proxy_set_header Upgrade \$http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host \$host;
        proxy_set_header X-Real-IP \$remote_addr;
        proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto \$scheme;
        proxy_read_timeout 60s;
    }
}
EOF

$SUDO ln -sf "/etc/nginx/sites-available/${DOMAIN}" "/etc/nginx/sites-enabled/${DOMAIN}"
$SUDO nginx -t
$SUDO systemctl reload nginx

echo "==> [10/10] Memasang SSL Let's Encrypt via Certbot..."
$SUDO certbot --nginx -d "${DOMAIN}" --redirect --agree-tos -m "${CERTBOT_EMAIL}" --non-interactive

echo "==> Verifikasi akhir HTTPS & sisa storage..."
curl -sf "https://${DOMAIN}/api/health" && echo ""
df -h /
echo "SELESAI: https://${DOMAIN} aktif pada port internal API=${API_PORT}, Web=${WEB_PORT}."
