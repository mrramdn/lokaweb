# LokaWeb REST API Contract (`apps/api`)

All responses use JSON (`camelCase` fields). Errors return `{ "error": "<pesan ramah>" }` with appropriate HTTP status codes. Cookies `lokaweb_session` and `lokaweb_guest` are `HttpOnly; SameSite=Lax`.

## Health & Public Data
- `GET /api/health` -> `{ status: "ok", db: "postgresql-connected", engine: "rust-axum-sqlx-postgres", timestamp }`
- `GET /api/templates` -> `{ templates: StarterTemplate[] }`
- `GET /api/public/showcase` -> `{ sites: PublicSiteSummary[] }`
- `GET /api/public/sites/:slug` -> `{ site: PublicSiteDetail }`
- `POST /api/public/:slug/inquiries` -> `{ inquiry }` (`type: "order" | "rfq"`)
- `POST /api/public/:slug/track` -> `{ ok: true }` (`metric: "view" | "wa_click"`)
- `POST /api/public/:slug/report` -> `{ ok: true }`

## Authentication
- `GET /api/auth/me` -> `{ user: User | null, hasGuestSession: boolean }`
- `POST /api/auth/register` -> `{ user }` (claims guest sites automatically)
- `POST /api/auth/login` -> `{ user }` (claims guest sites automatically)
- `POST /api/auth/demo` -> `{ user }` (`demo@lokaweb.id` / `demo1234`)
- `POST /api/auth/logout` -> `{ ok: true }`

## Sites & Studio Operations
- `GET /api/sites` -> `{ sites: SiteRecord[] }`
- `POST /api/sites/generate` -> `{ site, engine, summary }` (works with or without login)
- `GET /api/sites/check-slug?slug=&excludeId=` -> `{ slug, available, reason }`
- `GET /api/sites/:id` -> `{ site }`
- `PATCH /api/sites/:id` -> `{ site }` (auto-normalizes & moderates `SiteSpec` v2)
- `DELETE /api/sites/:id` -> `{ ok: true }`
- `POST /api/sites/:id/duplicate` -> `{ site }`
- `POST /api/sites/:id/ai-assist` -> `{ site, reply }`
- `POST /api/sites/:id/generate-image` -> `{ imageUrl, provider: "meta-ai" }` (saves to `data/uploads/` -> served at `/uploads/:file`)
- `POST /api/sites/:id/publish` -> `{ site, publicPath }`
- `GET /api/sites/:id/versions` -> `{ versions: VersionSummary[] }`
- `POST /api/sites/:id/restore` -> `{ site }`
- `GET /api/sites/:id/export-html` -> downloadable XSS-escaped standalone `.html`

## Owner Inbox
- `GET /api/inquiries` -> `{ inquiries: InquiryRecord[] }`
- `PATCH /api/inquiries/:id` -> `{ ok: true, status }`
- `GET /api/inquiries/export` -> formula-injection-safe `.csv` attachment

## Static Uploads
- `GET /uploads/:filename` -> serves Meta AI generated WebP/PNG files stored in `data/uploads/`
