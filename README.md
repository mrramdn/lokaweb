# LokaWeb

Builder website otomatis yang sederhana, bersih, dan ramah pengguna awam untuk UMKM, penyedia jasa lokal, dan eksportir Indonesia. Dibangun sebagai arsitektur produksi untuk **Web Application Competition Techcomfest 2027** (Sub-Tema 2: *Economy & Digital Empowerment* / SDG 8) dengan kesiapan pengembangan jangka panjang menjadi produk SaaS nyata.

Berbeda dari builder bergaya IDE seperti Lovable atau v0 yang terlalu teknis bagi pemilik usaha kecil, LokaWeb dirancang agar siapa pun cukup menceritakan usahanya dalam beberapa kalimat (atau memilih desain siap pakai), lalu langsung mendapatkan website katalog WhatsApp, profil jasa, atau halaman ekspor dwibahasa ID/EN lengkap dengan formulir penawaran (RFQ).

## Dampak untuk UMKM (Sub-Tema 2 / SDG 8)

Setiap fitur utama dipetakan langsung ke tiga fokus Sub-Tema 2:

1. **Memperluas akses pasar:** Etalase publik ringan yang dapat ditempel di Instagram, Google Maps, kartu QR meja ukuran A6, maupun dibagikan ke pembeli luar negeri dalam bahasa Inggris.
2. **Meningkatkan efisiensi operasional:** Keranjang belanja otomatis menyusun rincian pesanan ke WhatsApp (`wa.me/62...`) dan menampung permintaan penawaran B2B (RFQ) di satu kotak masuk `/dashboard` dengan ekspor CSV aman dari formula injection.
3. **Mendorong pertumbuhan ekonomi lokal yang inklusif:** Tanpa coding, ringan di jaringan seluler luar Jawa, memahami penulisan harga Rupiah lokal (`15rb`, `15k`, `1,5 juta`), serta menghitung status buka otomatis sesuai zona waktu `WIB`, `WITA`, dan `WIT`.

## Arsitektur Monorepo

Seluruh kode disusun dalam satu monorepo yang memisahkan backend **Rust** dan frontend **SvelteKit**:

- **Backend (`apps/api`)**: Rust (edition 2024), Axum 0.8, **SQLx 0.8 + PostgreSQL 16** (native `JSONB`, indeks **GIN** pada `spec_json`, `TIMESTAMPTZ`, foreign key `ON DELETE CASCADE`, `PgPoolOptions` dengan pool koneksi yang dapat diatur), Tokio, Argon2id (autentikasi sesi cookie `HttpOnly`), `tower-http`, dan `reqwest` pure-Rust (`rustls-tls`).
- **Frontend (`apps/web`)**: SvelteKit 2, Svelte 5 runes, Tailwind CSS v4, `lucide-svelte`, `qrcode`, dan `@sveltejs/adapter-node`.
- **Reverse Proxy Same-Origin**: `apps/web/src/hooks.server.ts` meneruskan permintaan `/api/*` dan `/uploads/*` ke server Rust (`API_INTERNAL_URL`), sehingga cookie sesi tetap same-origin dan aman.
- **Database Produksi**: PostgreSQL 16 siap dipakai secara lokal (`docker-compose.yml` atau Homebrew `postgresql@16`) maupun layanan cloud managed PostgreSQL (Supabase, Neon, Google Cloud SQL, Railway, AWS RDS) cukup dengan mengganti `DATABASE_URL`. Skema dan data contoh dibuat secara idempoten saat server Rust pertama kali berjalan.
- **Penyimpanan Media**: Gambar hasil generator AI dikompresi ke WebP dan disimpan di `data/uploads/`.

```text
Techcomfest/
├── apps/
│   ├── api/                 # Backend Rust (Axum 0.8 + SQLx 0.8 PostgreSQL)
│   │   ├── Cargo.toml
│   │   ├── migrations/
│   │   │   └── 0001_initial.sql   # Skema PostgreSQL (JSONB, GIN, TIMESTAMPTZ, CASCADE)
│   │   └── src/
│   │       ├── config.rs
│   │       ├── error.rs
│   │       ├── lib.rs       # Router REST API & unit tests
│   │       ├── main.rs
│   │       ├── state.rs
│   │       ├── db/          # PgPool, migrasi, seed idempoten, repository
│   │       ├── models/      # User, Inquiry, SiteSpec v2 & normalisasi
│   │       ├── routes/      # health, auth, public, sites, inquiries
│   │       └── services/    # nlp, presets, generator, meta_ai, html_export, auth, rate_limit
│   └── web/                 # Frontend SvelteKit 2 (Svelte 5 + Tailwind v4)
│       ├── package.json
│       ├── svelte.config.js
│       ├── vite.config.ts
│       ├── static/
│       │   ├── favicon.svg
│       │   └── images/showcase/
│       └── src/
│           ├── app.html     # Skrip awal anti-FOUC tema terang/gelap
│           ├── app.css      # Design token Light Mode & Dark Mode + @container + print A6
│           ├── hooks.server.ts
│           ├── lib/
│           │   ├── components/
│           │   │   ├── renderer/  # SiteRenderer, Hero, Catalog, ContentSections, Cart & Report
│           │   │   ├── studio/    # MediaPicker, SectionEditor, ProductManager, DesignPanel, AiAssist, PublishModals
│           │   │   └── ui/        # Navbar, Footer, ModalDialog, ConfirmDialog, QrStandeeCard, ToastHost
│           │   ├── stores/        # theme.svelte.ts, toast.svelte.ts
│           │   ├── types/         # site.ts
│           │   └── utils/         # format.ts (Rupiah, slug, WA URL, WIB/WITA/WIT)
│           └── routes/
│               ├── +page.svelte         # Landing page (Light & Dark, SDG 8 Impact)
│               ├── desain/+page.svelte  # Galeri 6 desain siap pakai & pratinjau
│               ├── mulai/+page.svelte   # Wizard 3 langkah (Cerita Usaha / Pilih Desain)
│               ├── studio/[id]/         # Split editor live dengan Undo/Redo & versi
│               ├── s/[slug]/            # Halaman publik SSR + SEO + JSON-LD
│               ├── dashboard/           # Situs Saya, Pesanan & RFQ, Pengaturan tema
│               ├── masuk/               # Login email + tombol 1-klik Akun Demo UMKM
│               └── daftar/              # Registrasi & klaim otomatis draf tamu
├── data/
│   └── uploads/             # Gambar WebP/PNG hasil Meta AI
├── docs/
│   └── api-contract.md      # Kontrak REST API lengkap
├── docker-compose.yml       # PostgreSQL 16 Alpine lokal/portabel
├── Cargo.toml
├── package.json
├── pnpm-workspace.yaml
└── .env.example
```

## Referensi Produk Nyata & Keputusan UX

Alur dan tampilan LokaWeb dirumuskan dari inspeksi langsung beberapa layanan nyata dalam dan luar negeri:

- **Durable (`durable.co`)**: Standar keterbacaan tenang, kanvas hangat, kartu rounded tonal, dan *progressive disclosure* melalui pil kategori.
- **Hostinger Website Builder ID (`hostinger.co.id/website-builder`)**: Hero dua kolom tanpa formulir teknis, tiga poin manfaat langsung, mockup hasil akhir disertai notifikasi pesanan masuk, serta penjelasan nilai yang transparan.
- **Berdu (`berdu.id`)**: Kedekatan konteks penjual lokal Indonesia (COD, kurir toko, QR), disederhanakan agar tidak penuh warna kontras berlebih.
- **Web Ekspor (`webekspor.com`)**: Sinyal kredibilitas B2B/ekspor (dwibahasa ID/EN, MOQ, HS Code, lencana legalitas NIB/Halal/ISO, formulir RFQ), tanpa paywall sebelum pratinjau dan tanpa FOMO ticker.

## Sistem Desain: Light Mode & Dark Mode

LokaWeb mendukung **Mode Terang** dan **Mode Gelap** penuh di seluruh antarmuka platform (dengan sakelar cepat di Navbar, Studio, serta pemilih 3 status `Terang / Gelap / Ikuti Sistem` di `/dashboard`):

- **Light Mode**: Kanvas hangat (`#faf9f6`), permukaan kartu (`#ffffff`), aksen tonal (`#f3f2ee`), teks arang lembut (`#1f2328`), aksen biru tepercaya (`#2563eb`).
- **Dark Mode**: Slate gelap lembut (`#0e1117` / `#161b26` / `#1c2331`), teks putih lembut (`#f1f4f8`), tanpa `#000000` pekat ataupun warna neon yang menyilaukan.
- **Kanvas Situs Pelanggan**: Pratinjau website di dalam `SiteRenderer` menggunakan palet warna usaha masing-masing (`Biru Bersih`, `Terakota Hangat`, `Hijau Alami`, `Navy Ekspor`, `Espresso & Emas`, `Abu Minimalis`) agar tampilan yang dilihat pemilik selalu sama dengan halaman tayang.

## Fitur Utama

1. **Wizard 3 Langkah (`/mulai`)**: Pilih cerita singkat (dilengkapi 6 contoh usaha Indonesia) atau pilih desain siap pakai. Kategori, kota, provinsi, dan zona waktu (`WIB` / `WITA` / `WIT`) terdeteksi otomatis.
2. **Studio Split Interaktif (`/studio/[id]`)**: Edit bagian, kartu cepat **Lengkapi Info Penting** (kota & nomor WhatsApp langsung diterapkan tanpa memanggil AI), kelola produk, ganti tata letak dan palet warna, ubah ukuran layar (Desktop / Tablet / Ponsel), *Undo/Redo*, riwayat versi, dan pratinjau dwibahasa ID/EN.
3. **Pembuat Foto Ilustrasi Awal (Meta AI `muse-image-1.0`)**: Melalui `POST /api/sites/:id/generate-image`, pemilik dapat menekan tombol **Buat Foto dengan AI** di `MediaPicker` (dengan catatan transparan bahwa foto asli usaha tetap disarankan). Backend mengompresi gambar ke WebP melalui `cwebp` dan menyimpannya di `data/uploads/`.
4. **Katalog WhatsApp & Ekspor B2B (RFQ)**: Pembeli lokal dapat menyusun keranjang belanja dan mengirim ringkasan harga otomatis ke WhatsApp. Pembeli ekspor dapat beralih ke bahasa Inggris (EN) dan mengirim formulir RFQ langsung ke dasbor pemilik.
5. **Publikasi Aman, Gerbang Harga `0`, Kartu QR A6 & Ekspor HTML Mandiri**: Untuk mode katalog lokal/jasa, produk tampil berharga `0` memblokir publikasi di UI maupun endpoint `POST /api/sites/:id/publish` sampai harga diisi atau produk disembunyikan (mode `export_b2b` tetap mengizinkan penawaran RFQ tanpa harga tetap). Termasuk pemeriksaan slug, kartu QR meja siap cetak A6, dan unduhan file HTML mandiri aman dari XSS.
6. **Dasbor Pemilik (`/dashboard`)**: Ringkasan KPI (total situs, kunjungan, klik WA, pesanan baru), kotak masuk pesanan & RFQ dengan filter status, balasan WhatsApp satu klik, ekspor CSV aman dari formula injection, serta pengaturan tema.
7. **Model Keberlanjutan Bisnis SaaS**: Seluruh fitur aktif penuh tanpa biaya selama masa uji coba dan penjurian, dengan rancangan paket berlangganan jangka panjang transparan (`Mulai Gratis`, `UMKM Tumbuh`, `Siap Ekspor`).

## Kepatuhan Aturan Lomba (Techcomfest 2027)

### Dibangun dari Kode Sendiri (Aturan G.3)
Meskipun produk yang dihasilkan LokaWeb membantu UMKM menyusun situs web, **aplikasi LokaWeb itu sendiri ditulis sepenuhnya dari kode sumber** menggunakan Rust (Axum + SQLx PostgreSQL) dan SvelteKit 2 (Svelte 5 + Tailwind CSS v4), bukan dibuat menggunakan website builder seperti Wix atau WordPress. Prinsip arsitektur yang digunakan adalah *AI mengisi data JSON terstruktur (`SiteSpec`), kode buatan tim yang merender halaman*.

### Penggunaan AI & Kepatuhan Privasi (Aturan G.6 & UU PDP)
- **Konten & Struktur:** LokaWeb memiliki generator deterministik bawaan tanpa AI eksternal agar selalu andal dan cepat. Bila kunci LLM opsional diaktifkan, nomor telepon, email, dan data pribadi disamarkan otomatis (`redact_pii_for_ai`) sebelum teks dikirim ke penyedia eksternal.
- **Gambar Ilustrasi:** Opsi **Buat Foto dengan AI** (Meta AI `muse-image-1.0`) hanya memanggil API dari sisi server dengan kunci di `.env.local`, dan menampilkan pemberitahuan agar pemilik mengganti ilustrasi awal dengan foto produk asli.
- **Verifikasi Pemilik:** Lencana legalitas (Halal, P-IRT, BPOM, NIB, ISO) hanya ditampilkan bila pemilik mengisi nomor izinnya. Footer situs publik mencantumkan informasi penyusunan dan tanggal pembaruan, serta menyediakan tombol **Laporkan situs**.
- **Pengembangan:** Bantuan asisten kode digunakan pada proses pengembangan; seluruh logika, skema database, keamanan, dan pengujian diperiksa langsung pada kode sumber monorepo.

### Sumber & Lisensi Aset (Aturan G.4)
- **Logo & Identitas Visual:** Dibuat langsung oleh tim (SVG geometris sederhana).
- **Tipografi:** Plus Jakarta Sans, Newsreader, Fraunces, dan DM Sans (lisensi SIL Open Font License / OFL).
- **Ikon:** `lucide-svelte` (lisensi ISC).
- **Foto Showcase Demo:** Aset lokal di `apps/web/static/images/showcase/` khusus untuk contoh usaha fiktif yang ditandai ilustratif.

## Kontrak REST API

Rincian lengkap setiap endpoint tersedia di [docs/api-contract.md](docs/api-contract.md). Endpoint utama:

- `GET /api/health` (`{"db":"postgresql-connected","engine":"rust-axum-sqlx-postgres","status":"ok"}`)
- `GET /api/templates`, `GET /api/public/showcase`, `GET /api/public/sites/:slug`
- `POST /api/public/:slug/inquiries`, `POST /api/public/:slug/track`, `POST /api/public/:slug/report`
- `GET /api/auth/me`, `POST /api/auth/register`, `POST /api/auth/login`, `POST /api/auth/demo`, `POST /api/auth/logout`
- `GET /api/sites`, `POST /api/sites/generate`, `GET/PATCH/DELETE /api/sites/:id`, `POST /api/sites/:id/duplicate`
- `POST /api/sites/:id/ai-assist`, `POST /api/sites/:id/generate-image`, `POST /api/sites/:id/publish`, `GET /api/sites/:id/versions`, `POST /api/sites/:id/restore`, `GET /api/sites/:id/export-html`
- `GET /api/inquiries`, `PATCH /api/inquiries/:id`, `GET /api/inquiries/export`

## Konfigurasi & Menjalankan Lokal

### Prasyarat
- Rust (`cargo` + `rustc`, edition 2024)
- Node.js 20+ dan `pnpm`
- **PostgreSQL 16** (lokal via Homebrew `postgresql@16`, Docker via `docker-compose.yml`, atau cloud managed PostgreSQL)
- Opsional: `cwebp` untuk kompresi otomatis gambar hasil Meta AI ke WebP

### 1. Siapkan PostgreSQL

Menggunakan Docker Compose:

```bash
docker compose up -d postgres
```

Atau menggunakan PostgreSQL lokal:

```bash
createdb lokaweb
```

### 2. Salin Environment

```bash
cp .env.example .env.local
```

Sesuaikan `DATABASE_URL` (contoh lokal: `postgres://postgres:postgres@127.0.0.1:5432/lokaweb` atau `postgres://<user>@127.0.0.1:5432/lokaweb`), `DB_MAX_CONNECTIONS`, serta `META_AI_API_KEY` (opsional, untuk fitur **Buat Foto dengan AI**). File `.env.local` diabaikan oleh `.gitignore`; jangan pernah menuliskan API key ke dalam kode sumber, `.env.example`, maupun bundel klien.

### 3. Instal Dependensi Frontend

```bash
pnpm install
```

### 4. Jalankan Backend Rust dan Frontend SvelteKit

Terminal 1 (Backend Rust pada port `8080`, migrasi & seed otomatis ke PostgreSQL):

```bash
set -a && source .env.local && set +a
pnpm dev:api
```

Terminal 2 (Frontend SvelteKit dev server pada port `5173`):

```bash
pnpm dev:web
```

Untuk build produksi:

```bash
pnpm build
API_INTERNAL_URL=http://127.0.0.1:8080 PORT=3005 ORIGIN=http://localhost:3005 node apps/web/build
```

### Akun Demo Siap Pakai
Pada halaman `/masuk`, tersedia tombol satu klik **Masuk dengan Akun Demo UMKM** (`demo@lokaweb.id` / `demo1234`).

## Pengujian & Verifikasi

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm --filter @lokaweb/web check
pnpm --filter @lokaweb/web build
```

Hasil verifikasi terakhir (diperbarui setelah migrasi PostgreSQL 16):
- `cargo test --workspace`: **7 lulus, 0 gagal**
- `cargo clippy --workspace --all-targets -- -D warnings`: **lulus, 0 warning**
- `pnpm --filter @lokaweb/web check`: **0 error, 0 warning**
- `pnpm --filter @lokaweb/web build`: **lulus** (`@sveltejs/adapter-node`)
- Verifikasi skema PostgreSQL 16 (`users`, `sessions`, `sites`, `site_versions`, `inquiries`, `reports`), indeks GIN `spec_json`, seed idempoten, gerbang publikasi harga `0`, `ON DELETE CASCADE`, dan pemindaian kebocoran rahasia (`0` temuan) terkonfirmasi bersih.
