# LokaWeb

Builder website otomatis yang sederhana, bersih, dan ramah pengguna awam untuk UMKM, penyedia jasa lokal, dan eksportir Indonesia. Dibangun sebagai arsitektur produksi untuk **Web Application Competition Techcomfest 2027** (Sub-Tema 2: *Economy & Digital Empowerment* / SDG 8) dengan kesiapan pengembangan jangka panjang menjadi produk SaaS nyata.

Berbeda dari builder bergaya IDE seperti Lovable atau v0 yang terlalu teknis bagi pemilik usaha kecil, LokaWeb dirancang agar siapa pun cukup menceritakan usahanya dalam beberapa kalimat (atau memilih desain siap pakai), mengedit langsung di kanvas pratinjau tanpa istilah teknis, lalu langsung mendapatkan website katalog WhatsApp, profil jasa, atau halaman ekspor dwibahasa ID/EN lengkap dengan formulir penawaran (RFQ).

**Tautan Produksi Aktif:**
- **Aplikasi Utama:** `https://lokaweb.rivaldigunawanyusuf.com`
- **Contoh Halaman Publik Pelanggan (`/s/<slug>`):**
  - `https://lokaweb.rivaldigunawanyusuf.com/s/senja-atelier` (Lookbook 2 Kolom Fashion)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/aroma-nusantara` (Galeri Gelap Atelier & Parfum)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/karya-rasa-pantry` (Pantry Kemasan HUD & Bumbu)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/karsa-ceramics` (Minimalis Shoji 1px & Keramik)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/kopi-gayo-nusantara` (Editorial Bento Kopi)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/dapur-kue-sari` (Katalog & Menu Kuliner UMKM)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/rempah-maluku-jaya` (Etalase Ekspor B2B + Tab Spek 3D)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/tenun-timor-karya` (Galeri Kriya & Geser Samping)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/kilau-shoe-care` (Studio Jasa & Tabel Tarif)
- **Akun Demo UMKM (1-klik di `/masuk`):** `demo@lokaweb.id` / `demo1234`

## Dampak untuk UMKM (Sub-Tema 2 / SDG 8)

Setiap fitur utama dipetakan langsung ke tiga fokus Sub-Tema 2:

1. **Memperluas akses pasar:** Etalase publik ringan (`/s/<slug>`) yang dapat ditempel di Instagram, Google Maps, kartu QR meja ukuran A6, maupun dibagikan ke pembeli luar negeri dalam bahasa Inggris.
2. **Meningkatkan efisiensi operasional:** Keranjang belanja otomatis menyusun rincian pesanan ke WhatsApp (`wa.me/62...`) dan menampung permintaan penawaran B2B (RFQ) di satu kotak masuk `/dashboard` dengan ekspor CSV aman dari formula injection.
3. **Mendorong pertumbuhan ekonomi lokal yang inklusif:** Tanpa coding, ringan di jaringan seluler luar Jawa, memahami penulisan harga Rupiah lokal (`15rb`, `15k`, `1,5 juta`), serta menghitung status buka otomatis sesuai zona waktu `WIB`, `WITA`, dan `WIT`.

## Arsitektur Monorepo

Seluruh kode disusun dalam satu monorepo yang memisahkan backend **Rust** dan frontend **SvelteKit**:

- **Backend (`apps/api`)**: Rust (edition 2024), Axum 0.8, **SQLx 0.8 + PostgreSQL 16** (native `JSONB`, indeks **GIN** pada `spec_json`, `TIMESTAMPTZ`, foreign key `ON DELETE CASCADE`, `PgPoolOptions` dengan pool koneksi yang dapat diatur), Tokio, Argon2id (autentikasi sesi cookie `HttpOnly`), `tower-http`, dan `reqwest` pure-Rust (`rustls-tls`).
- **Frontend (`apps/web`)**: SvelteKit 2, Svelte 5 runes, Tailwind CSS v4, **GSAP 3 + ScrollTrigger** (`gsap`), `lucide-svelte`, `qrcode`, dan `@sveltejs/adapter-node`.
- **Reverse Proxy Same-Origin**: Di lingkungan lokal, `apps/web/src/hooks.server.ts` meneruskan permintaan `/api/*` dan `/uploads/*` ke server Rust (`API_INTERNAL_URL`); pada produksi VPS, Nginx mengarahkan `/api/*` dan `/uploads/*` langsung ke port API Rust sedangkan SvelteKit SSR (`127.0.0.1:47312`) menangani rute halaman sehingga sesi cookie tetap same-origin dan aman.
- **Database Produksi**: PostgreSQL 16 siap dipakai secara lokal (`docker-compose.yml` atau Homebrew `postgresql@16`), di VPS Ubuntu (`postgresql` + `lokaweb` role), maupun layanan cloud managed PostgreSQL (Supabase, Neon, Google Cloud SQL, Railway, AWS RDS) cukup dengan mengganti `DATABASE_URL`. Skema dan data contoh dibuat secara idempoten saat server Rust pertama kali berjalan.
- **Penyimpanan Media**: Gambar hasil generator AI (Meta AI `muse-image-1.0`) dikompresi ke WebP via `cwebp` dan disimpan di `data/uploads/`.

```text
Techcomfest/
├── apps/
│   ├── api/                        # Backend Rust (Axum 0.8 + SQLx 0.8 PostgreSQL)
│   │   ├── Cargo.toml
│   │   ├── migrations/
│   │   │   └── 0001_initial.sql    # Skema PostgreSQL (JSONB, GIN, TIMESTAMPTZ, CASCADE)
│   │   └── src/
│   │       ├── config.rs
│   │       ├── error.rs
│   │       ├── lib.rs              # Router REST API & unit tests
│   │       ├── main.rs
│   │       ├── state.rs
│   │       ├── db/                 # PgPool, migrasi, seed idempoten, repository
│   │       ├── models/             # User, Inquiry, SiteSpec v2 & normalisasi
│   │       ├── routes/             # health, auth, public, sites, inquiries
│   │       └── services/           # nlp, presets, generator, meta_ai, html_export, auth, rate_limit
│   └── web/                        # Frontend SvelteKit 2 (Svelte 5 + Tailwind v4 + GSAP 3)
│       ├── package.json
│       ├── svelte.config.js
│       ├── tsconfig.json
│       ├── vite.config.ts
│       ├── static/
│       │   ├── favicon.svg
│       │   └── images/
│       │       ├── landing/        # 4 ilustrasi editorial Meta AI (WebP terkompresi)
│       │       └── showcase/       # Foto showcase contoh usaha Nusantara (WebP)
│       └── src/
│           ├── app.html            # Skrip awal anti-FOUC tema terang/gelap
│           ├── app.css             # Design token Light/Dark + dialog center/Safari + landing backdrops + print A6
│           ├── hooks.server.ts
│           ├── lib/
│           │   ├── components/
│           │   │   ├── renderer/   # SiteRenderer, HeroSection, CatalogSection, ContentSections, CartAndReportModals
│           │   │   ├── studio/     # SectionEditModal, SectionManagerModal, ProductListContent, ProductManager,
│           │   │   │               # MediaPicker, SectionEditor, DesignPanel, AiAssistPanel, PublishModals
│           │   │   └── ui/         # Navbar, Footer, LokaLogo, LokaIcon, ModalDialog, ConfirmDialog, QrStandeeCard, ToastHost
│           │   ├── stores/         # theme.svelte.ts, toast.svelte.ts
│           │   ├── types/          # site.ts (9 tata letak, 9 palet warna, 8 gaya katalog)
│           │   └── utils/          # format.ts (Rupiah, slug, WA URL, WIB/WITA/WIT), landingMotion.ts (GSAP)
│           └── routes/
│               ├── +layout.svelte
│               ├── +page.server.ts
│               ├── +page.svelte         # Landing page + GSAP ScrollTrigger + showcase 9 tata letak
│               ├── desain/+page.svelte  # Galeri 10 desain siap pakai & pratinjau interaktif
│               ├── mulai/+page.svelte   # Wizard 3 langkah (Cerita Usaha / 10 Desain / 9 Preset Gaya)
│               ├── studio/[id]/         # Studio visual mode ganda (Kanvas klik-langsung | Sidebar opsional)
│               ├── s/[slug]/            # Halaman publik SSR pelanggan + SEO + JSON-LD + keranjang WA/RFQ
│               ├── dashboard/           # Situs Saya (kartu sejajar), Pesanan & RFQ, Pengaturan tema
│               ├── masuk/               # Login email + tombol 1-klik Akun Demo UMKM
│               └── daftar/              # Registrasi & klaim otomatis draf tamu
├── data/
│   └── uploads/                    # Gambar WebP/PNG unggahan atau hasil Meta AI (runtime)
├── deploy/
│   └── deploy-ubuntu22.sh          # Skrip deploy otomatis Ubuntu 22.04/24.04 (PostgreSQL + Nginx + Certbot)
├── docs/
│   └── api-contract.md             # Kontrak REST API lengkap
├── docker-compose.yml              # PostgreSQL 16 Alpine lokal/portabel
├── Cargo.toml
├── Cargo.lock
├── package.json
├── pnpm-lock.yaml
├── pnpm-workspace.yaml
└── .env.example
```

## Referensi Produk Nyata & Keputusan UX

Alur dan tampilan LokaWeb dirumuskan dari inspeksi langsung beberapa layanan nyata dalam dan luar negeri:

- **Durable (`durable.co`)**: Standar keterbacaan tenang, kanvas hangat, kartu rounded tonal, dan *progressive disclosure* melalui pil kategori.
- **Hostinger Website Builder ID (`hostinger.co.id/website-builder`)**: Hero dua kolom tanpa formulir teknis, tiga poin manfaat langsung, mockup hasil akhir disertai notifikasi pesanan masuk, serta penjelasan nilai yang transparan.
- **Berdu (`berdu.id`)**: Kedekatan konteks penjual lokal Indonesia (COD, kurir toko, QR), disederhanakan agar tidak penuh warna kontras berlebih.
- **Web Ekspor (`webekspor.com`)**: Sinyal kredibilitas B2B/ekspor (dwibahasa ID/EN, MOQ, HS Code, lencana legalitas NIB/Halal/ISO, formulir RFQ), tanpa paywall sebelum pratinjau dan tanpa FOMO ticker.
- **Squarespace, Wix, Canva & Shopify Online Store**: Menjadi acuan pola *Click-to-Edit Modal Overlay* dan dock bawah mengambang di halaman `/studio/[id]`, menggantikan panel sidebar teknis yang selalu terbuka agar pengguna awam cukup mengetuk bagian yang ingin diubah langsung di atas pratinjau website mereka.
- **Referensi Ragam Tata Letak & Katalog Nyata**: `SaintP` (*lookbook* 2 kolom responsif di ponsel), `Vanilla Vieny-Su` & `Indcocopro` (*stage* produk 3D ringan, tab foto/spesifikasi, sinyal MOQ & ekspor), `Telepati.che` (*editorial* berpusat), `Oaken Lab` (*galeri gelap Atelier* dengan bingkai studio netral), `Graza` (*pantry cerah* dengan label kategori dan harga langsung di atas foto kemasan), serta `Kurasu Kyoto` & `SukkhaCitta` (*minimalis shoji* transparan dan garis batas arsitektural `1px`).

## Sistem Desain: Identitas Brand, Light/Dark Mode & Gerak Antarmuka

LokaWeb memiliki sistem identitas visual mandiri yang tidak lagi memakai ikon bola dunia generik, sekaligus mendukung **Mode Terang** dan **Mode Gelap** penuh di seluruh antarmuka platform (dengan sakelar cepat di Navbar, Studio, serta pemilih 3 status `Terang / Gelap / Ikuti Sistem` di `/dashboard`, diatur eksplisit melalui `@custom-variant dark (&:where([data-theme="dark"], [data-theme="dark"] *));`):

- **Identitas "Gerbang Loka" (`LokaLogo.svelte`, `favicon.svg`, `LokaIcon.svelte`)**: Logo kustom berbentuk gerbang huruf L yang membingkai bintang empat penjuru kawung berwarna keemasan di dalam bingkai kobalt, disertai 16 ikon duotone terpadu (`LokaIcon`) untuk seluruh tombol aksi utama di Navbar, Footer, Studio, Wizard, Masuk/Daftar, dan Dasbor.
- **Light Mode**: Kanvas hangat (`#faf9f6`), permukaan kartu (`#ffffff`), aksen tonal (`#f3f2ee`), teks arang lembut (`#1f2328`), aksen biru tepercaya (`#2563eb`).
- **Dark Mode**: Slate gelap lembut (`#0e1117` / `#161b26` / `#1c2331`), teks putih lembut (`#f1f4f8`), tanpa `#000000` pekat ataupun warna neon yang menyilaukan.
- **9 Tata Letak, 9 Palet Warna & 8 Gaya Katalog (`SiteRenderer`)**: Pratinjau dan situs publik pelanggan merender tata letak berbeda sesuai karakter usaha (`Lookbook Butik`, `Galeri Gelap Atelier`, `Pantry Cerah HUD`, `Minimalis Shoji 1px`, `Etalase Ekspor B2B`, `Galeri Kriya`, `Kuliner Hangat`, `Studio Jasa`, dan `Editorial Bento`) serta 9 pilihan warna (`Biru Bersih`, `Terakota Hangat`, `Hijau Alami`, `Navy Ekspor`, `Espresso & Emas`, `Abu Minimalis`, `Galeri Gelap (Noir)`, `Pantry Zaitun & Krem`, dan `Kertas Pasir Kyoto`) agar setiap situs tampil berkarakter dan tidak seragam.
- **Koreografi Gerak GSAP (`landingMotion.ts`)**: Menggunakan `gsap` dan `gsap/ScrollTrigger` dengan *dynamic import* khusus browser untuk animasi pembuka hero, kartu mengambang GPU-composited (`transform` & `opacity`), *scroll reveal* teratur, dan transisi tab *showcase*, serta membungkus seluruh animasi dalam `gsap.matchMedia('(prefers-reduced-motion: no-preference)')` agar ramah bagi pengguna dengan pengaturan *reduced motion*.

## Fitur Utama

1. **Landing Page Visual & Showcase Interaktif (`/`)**: Dilengkapi 4 ilustrasi editorial buatan Meta AI (`apps/web/static/images/landing/`), pratinjau live `SiteRenderer` (mode Desktop / Ponsel & pil fitur), perbandingan sebelum vs sesudah WhatsApp, contoh situs Nusantara, dampak SDG 8, dan rincian biaya transparan.
2. **Wizard 3 Langkah (`/mulai`)**: Pilih cerita singkat (dilengkapi contoh usaha Indonesia) atau pilih desain siap pakai. Kategori, kota, provinsi, dan zona waktu (`WIB` / `WITA` / `WIT`) terdeteksi otomatis.
3. **Studio Visual Mode Ganda: Kanvas Klik-Langsung & Sidebar Opsional (`/studio/[id]`)**:
   - **Mode Kanvas (Default)**: Menampilkan website penuh di tengah layar; pemilik cukup mengetuk teks pembuka, kartu produk, atau bagian mana pun untuk membukanya pada modal editor bahasa manusia (`SectionEditModal`, `ProductManager`, `SectionManagerModal`) yang selalu berada tepat di tengah layar.
   - **Dock Bawah Mengambang**: Akses cepat 1-klik untuk **Produk**, **Tampilan** (tema, warna, layout, info bisnis), **Bagian Halaman**, dan **Asisten AI**, dengan popover non-blocking di desktop.
   - **Mode Sidebar Opsional**: Tersedia tombol sakelar dua mode **Kanvas | Sidebar** pada top bar desktop (serta *drawer* geser di ponsel/tablet) bagi pengguna yang tetap nyaman memakai sidebar klasik.
   - **Kompatibilitas Penuh Desktop, Tablet & HP (iOS Safari Safe)**: Komponen `ModalDialog` menggunakan layout *block-scroll* dengan header dan footer *sticky* serta `max-height: calc(100dvh - 28px)` agar isi modal tidak pernah terpotong atau tenggelam di Safari mobile dan layar pendek.
   - **Riwayat & Bahasa**: Dilengkapi *Undo/Redo*, penyimpanan otomatis, riwayat versi (`POST /api/sites/:id/restore`), mode pratinjau Desktop / Tablet / Ponsel, dan pratinjau dwibahasa ID/EN.
4. **Pembuat Foto Ilustrasi Awal (Meta AI `muse-image-1.0`)**: Melalui `POST /api/sites/:id/generate-image`, pemilik dapat menekan tombol **Buat Foto dengan AI** di `MediaPicker` (dengan catatan transparan bahwa foto asli usaha tetap disarankan). Backend mengompresi gambar ke WebP melalui `cwebp` dan menyimpannya di `data/uploads/`.
5. **Katalog WhatsApp & Ekspor B2B (RFQ)**: Pembeli lokal dapat menyusun keranjang belanja dan mengirim ringkasan harga otomatis ke WhatsApp. Pembeli ekspor dapat beralih ke bahasa Inggris (EN) dan mengirim formulir RFQ langsung ke dasbor pemilik.
6. **Publikasi Aman, Gerbang Harga `0`, Kartu QR A6 & Ekspor HTML Mandiri**: Untuk mode katalog lokal/jasa, produk tampil berharga `0` memblokir publikasi di UI maupun endpoint `POST /api/sites/:id/publish` sampai harga diisi atau produk disembunyikan (mode `export_b2b` tetap mengizinkan penawaran RFQ tanpa harga tetap). Termasuk pemeriksaan slug, kartu QR meja siap cetak A6, dan unduhan file HTML mandiri aman dari XSS.
7. **Dasbor Pemilik (`/dashboard`)**: Ringkasan KPI (total situs, kunjungan, klik WA, pesanan baru), daftar situs dengan tinggi kartu dan tombol aksi yang konsisten sejajar, kotak masuk pesanan & RFQ dengan filter status, balasan WhatsApp satu klik, ekspor CSV aman dari formula injection, serta pengaturan tema.

## Cara Akses Pelanggan (`/s/<slug>`) & Keamanan Sesi Saat Update Server

### Akses Website oleh Pelanggan
Setiap website usaha di LokaWeb memiliki tautan publik di rute `/s/<slug>`:
1. **Selama berstatus `Draf`**: Website hanya bisa dilihat dan diedit pemilik di `/studio/[id]`; pengunjung publik yang membuka `/s/<slug>` akan menerima halaman tidak ditemukan (`404`) hingga pemilik menekan **Tayangkan** (atau melalui `POST /api/sites/:id/publish`).
2. **Setelah berstatus `Tayang`**: Pelanggan dapat mengakses langsung dari browser ponsel atau laptop pada URL `https://lokaweb.rivaldigunawanyusuf.com/s/<slug>` (atau `http://localhost:3005/s/<slug>` di lokal), memindai **Kartu QR Meja A6**, atau memesan melalui keranjang WhatsApp serta formulir RFQ tanpa perlu akun/login.

### Dampak Pembaruan Sistem Terhadap Pengguna yang Sedang Mengedit
- **Tidak terjadi auto-refresh paksa**: Pembaruan build frontend (`systemctl restart lokaweb-web.service`) tidak menyuntikkan skrip *auto-reload* pada browser pengguna yang sudah terbuka. Pengguna yang sedang membuka Studio (`/studio/[id]`) tetap aman mengetik tanpa kehilangan progres di tengah jalan.
- **Data tersimpan di PostgreSQL & Undo tetap utuh**: Setiap penyimpanan di Studio langsung menulis ke PostgreSQL (`PATCH /api/sites/:id`), sementara sesi login disimpan aman lewat cookie `HttpOnly` di tabel `sessions` sehingga tidak terputus meski layanan web di-restart.
- **Kapan pembaruan terlihat**: Pengunjung baru atau pengguna yang melakukan refresh manual (F5/Cmd+R) akan langsung menerima antarmuka terbaru dari server.

## Kepatuhan Aturan Lomba (Techcomfest 2027)

### Dibangun dari Kode Sendiri (Aturan G.3)
Meskipun produk yang dihasilkan LokaWeb membantu UMKM menyusun situs web, **aplikasi LokaWeb itu sendiri ditulis sepenuhnya dari kode sumber** menggunakan Rust (Axum + SQLx PostgreSQL) dan SvelteKit 2 (Svelte 5 + Tailwind CSS v4 + GSAP 3), bukan dibuat menggunakan website builder seperti Wix atau WordPress. Prinsip arsitektur yang digunakan adalah *AI mengisi data JSON terstruktur (`SiteSpec`), kode buatan tim yang merender halaman*.

### Penggunaan AI & Kepatuhan Privasi (Aturan G.6 & UU PDP)
- **Konten & Struktur:** LokaWeb memiliki generator deterministik bawaan tanpa AI eksternal agar selalu andal dan cepat. Bila kunci LLM opsional diaktifkan, nomor telepon, email, dan data pribadi disamarkan otomatis (`redact_pii_for_ai`) sebelum teks dikirim ke penyedia eksternal.
- **Gambar Ilustrasi Studio:** Opsi **Buat Foto dengan AI** (Meta AI `muse-image-1.0`) hanya memanggil API dari sisi server dengan kunci di `.env.local` / `.env` produksi, dan menampilkan pemberitahuan agar pemilik mengganti ilustrasi awal dengan foto produk asli.
- **Verifikasi Pemilik:** Lencana legalitas (Halal, P-IRT, BPOM, NIB, ISO) hanya ditampilkan bila pemilik mengisi nomor izinnya. Footer situs publik mencantumkan informasi penyusunan dan tanggal pembaruan, serta menyediakan tombol **Laporkan situs**.
- **Pengembangan:** Bantuan asisten kode digunakan pada proses pengembangan; seluruh logika, skema database, keamanan, dan pengujian diperiksa langsung pada kode sumber monorepo.

### Sumber & Lisensi Aset (Aturan G.4)
- **Logo & Identitas Visual:** Dibuat langsung oleh tim dalam kode SVG (`LokaLogo.svelte`, `favicon.svg`, dan 16 ikon duotone `LokaIcon.svelte` tanpa gradient ID duplikat).
- **Tipografi:** Plus Jakarta Sans, Newsreader, Fraunces, dan DM Sans (lisensi SIL Open Font License / OFL).
- **Ikon Tambahan:** `lucide-svelte` (lisensi ISC) untuk kontrol antarmuka sekunder.
- **Ilustrasi Editorial Landing (`apps/web/static/images/landing/`):** 4 aset ilustrasi WebP (`step-1-cerita.webp`, `step-2-studio.webp`, `step-3-tayang.webp`, `sdg8-empowerment.webp`) dibuat khusus dengan Meta AI (`muse-image-1.0`), dikonversi ke WebP secara lokal, dan diperiksa visual bebas watermark maupun teks cacat.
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

Untuk build produksi lokal:

```bash
pnpm build
API_INTERNAL_URL=http://127.0.0.1:8080 PORT=3005 ORIGIN=http://localhost:3005 node apps/web/build
```

## Deploy & Update Produksi di VPS Ubuntu (22.04 / 24.04 LTS)

LokaWeb menyediakan skrip deploy otomatis di [`deploy/deploy-ubuntu22.sh`](deploy/deploy-ubuntu22.sh) yang dirancang hemat memori untuk VPS bersama (4 GB RAM, 20 GB storage, tanpa Docker):

- **Alokasi Port Default (non-bentrok):** Rust API `127.0.0.1:47311`, SvelteKit Node `127.0.0.1:47312` (dapat di-override lewat `API_PORT` dan `WEB_PORT`).
- **Direktori Aplikasi:** `/var/www/lokaweb`
- **Layanan `systemd`:** `lokaweb-api.service` & `lokaweb-web.service` (dengan batas `MemoryMax=512M` masing-masing).
- **Reverse Proxy & SSL:** Nginx `/etc/nginx/sites-available/lokaweb.rivaldigunawanyusuf.com` + Let's Encrypt Certbot.

### 1. Deploy Awal di VPS Baru

Pastikan DNS A record domain (`lokaweb.rivaldigunawanyusuf.com`) sudah mengarah ke IP VPS, lalu jalankan:

```bash
git clone https://github.com/rivaldigunawanyusuf/lokaweb.git /var/www/lokaweb
bash /var/www/lokaweb/deploy/deploy-ubuntu22.sh
```

Jika ingin mengganti port atau domain saat deploy awal:

```bash
DOMAIN="lokaweb.rivaldigunawanyusuf.com" API_PORT=47311 WEB_PORT=47312 \
  bash /var/www/lokaweb/deploy/deploy-ubuntu22.sh
```

*(Opsional: tambahkan kunci AI ke `/var/www/lokaweb/.env` lalu `systemctl restart lokaweb-api.service` bila ingin mengaktifkan generator AI eksternal di server produksi.)*

### 2. Update Rutin Frontend-Only (SvelteKit)

Gunakan perintah berikut saat pembaruan hanya menyentuh kode frontend (`apps/web/`). Selalu jalankan `pnpm install` terlebih dahulu bila ada penambahan paket baru di `package.json` / `pnpm-lock.yaml` (seperti `gsap`):

```bash
cd /var/www/lokaweb
git pull --ff-only origin main
pnpm install --frozen-lockfile || pnpm install
NODE_OPTIONS="--max-old-space-size=1536" pnpm --filter @lokaweb/web build
pnpm store prune
systemctl restart lokaweb-web.service
sleep 2
systemctl is-active lokaweb-web.service lokaweb-api.service
curl -sfI https://lokaweb.rivaldigunawanyusuf.com/ | head -n 5
curl -sf https://lokaweb.rivaldigunawanyusuf.com/api/health && echo ""
```

### 3. Update Full Stack (Backend Rust + Frontend SvelteKit)

Gunakan saat pembaruan menyentuh `apps/api/` (atau migrasi SQL) sekaligus `apps/web/`:

```bash
cd /var/www/lokaweb
git pull --ff-only origin main
source "$HOME/.cargo/env"
CARGO_BUILD_JOBS=2 CARGO_PROFILE_RELEASE_STRIP=symbols \
  cargo build --release --manifest-path apps/api/Cargo.toml
cp target/release/lokaweb-api bin/lokaweb-api
chmod +x bin/lokaweb-api
cargo clean
pnpm install --frozen-lockfile || pnpm install
NODE_OPTIONS="--max-old-space-size=1536" pnpm --filter @lokaweb/web build
pnpm store prune
systemctl restart lokaweb-api.service lokaweb-web.service
sleep 3
systemctl is-active lokaweb-api.service lokaweb-web.service
curl -sf https://lokaweb.rivaldigunawanyusuf.com/api/health && echo ""
curl -sfI https://lokaweb.rivaldigunawanyusuf.com/ | head -n 5
```

### 4. Pemeriksaan Log & Troubleshooting Singkat

```bash
systemctl status lokaweb-api.service lokaweb-web.service --no-pager -l
journalctl -u lokaweb-api.service -n 50 --no-pager
journalctl -u lokaweb-web.service -n 50 --no-pager
curl -sf http://127.0.0.1:47311/api/health && echo ""
```

## Pengujian & Verifikasi

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm --filter @lokaweb/web check
pnpm --filter @lokaweb/web build
```

Cakupan verifikasi sistem:
- **Backend Rust:** Unit tests (`cargo test --workspace`) dan linter (`cargo clippy --workspace --all-targets -- -D warnings`) mencakup skema PostgreSQL 16 (`users`, `sessions`, `sites`, `site_versions`, `inquiries`, `reports`), indeks GIN `spec_json`, seed idempoten, gerbang publikasi harga `0`, dan `ON DELETE CASCADE`.
- **Frontend SvelteKit:** Pemeriksaan tipe (`svelte-check`), kompilasi produksi `@sveltejs/adapter-node`, pemindaian kebocoran rahasia, serta audit browser lintas perangkat (Desktop Light/Dark Mode `1440x900`, Tablet `768x1024`, HP `390x844` termasuk kompatibilitas modal `<dialog>` iOS Safari dan verifikasi *ScrollTrigger* / aset `.webp` landing page).
