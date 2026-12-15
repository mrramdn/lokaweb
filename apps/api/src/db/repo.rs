use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::inquiry::InquiryRecord;
use crate::models::site_spec::{normalize_site_spec, SiteRecord, SiteSpec, SiteVersionRecord};
use crate::models::user::RequestActor;

fn map_site(r: &PgRow) -> SiteRecord {
    let spec_val: Value = r.get("spec_json");
    let parsed: SiteSpec = serde_json::from_value(spec_val).unwrap_or_default();
    let is_demo: bool = r.get("is_demo");
    let checked_at: Option<DateTime<Utc>> = r.get("checked_at");
    let published_at: Option<DateTime<Utc>> = r.get("published_at");
    let created_at: DateTime<Utc> = r.get("created_at");
    let updated_at: DateTime<Utc> = r.get("updated_at");

    SiteRecord {
        id: r.get("id"),
        owner_id: r.get("owner_id"),
        guest_id: r.get("guest_id"),
        slug: r.get("slug"),
        status: r.get("status"),
        template_id: r.get("template_id"),
        is_demo,
        spec: normalize_site_spec(parsed),
        views_count: r.get("views_count"),
        wa_clicks_count: r.get("wa_clicks_count"),
        checked_at: checked_at.map(|d| d.to_rfc3339()),
        published_at: published_at.map(|d| d.to_rfc3339()),
        created_at: created_at.to_rfc3339(),
        updated_at: updated_at.to_rfc3339(),
    }
}

pub async fn create_site(
    pool: &PgPool,
    owner_id: Option<&str>,
    guest_id: Option<&str>,
    template_id: Option<&str>,
    spec: &SiteSpec,
    label: &str,
) -> AppResult<SiteRecord> {
    let id = format!("site-{}", &Uuid::new_v4().to_string()[..12]);
    let now = Utc::now();
    let spec_val = serde_json::to_value(spec).unwrap_or_else(|_| json!({}));

    sqlx::query(
        "INSERT INTO sites
         (id, owner_id, guest_id, slug, status, template_id, is_demo, spec_json, views_count, wa_clicks_count, checked_at, published_at, created_at, updated_at)
         VALUES ($1, $2, $3, NULL, 'draft', $4, FALSE, $5, 0, 0, NULL, NULL, $6, $7)",
    )
    .bind(&id)
    .bind(owner_id)
    .bind(guest_id)
    .bind(template_id)
    .bind(&spec_val)
    .bind(now)
    .bind(now)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO site_versions (id, site_id, spec_json, label, created_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(format!("ver-{}", &Uuid::new_v4().to_string()[..10]))
    .bind(&id)
    .bind(&spec_val)
    .bind(label)
    .bind(now)
    .execute(pool)
    .await?;

    get_site_by_id(pool, &id)
        .await?
        .ok_or_else(|| crate::error::AppError::Internal("created site missing".into()))
}

pub async fn get_site_by_id(pool: &PgPool, id: &str) -> AppResult<Option<SiteRecord>> {
    let row = sqlx::query("SELECT * FROM sites WHERE id = $1 LIMIT 1")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.as_ref().map(map_site))
}

pub async fn get_published_site_by_slug(pool: &PgPool, slug: &str) -> AppResult<Option<SiteRecord>> {
    let row = sqlx::query("SELECT * FROM sites WHERE slug = $1 AND status = 'published' LIMIT 1")
        .bind(slug.to_lowercase())
        .fetch_optional(pool)
        .await?;
    Ok(row.as_ref().map(map_site))
}

pub async fn list_demo_sites(pool: &PgPool) -> AppResult<Vec<SiteRecord>> {
    let rows = sqlx::query(
        "SELECT * FROM sites WHERE is_demo = TRUE AND status = 'published' ORDER BY views_count DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(map_site).collect())
}

pub async fn list_sites_for_actor(pool: &PgPool, actor: &RequestActor) -> AppResult<Vec<SiteRecord>> {
    let rows = match (actor.user_id(), actor.guest_id.as_deref()) {
        (Some(uid), Some(gid)) => {
            sqlx::query("SELECT * FROM sites WHERE owner_id = $1 OR guest_id = $2 ORDER BY updated_at DESC")
                .bind(uid)
                .bind(gid)
                .fetch_all(pool)
                .await?
        }
        (Some(uid), None) => {
            sqlx::query("SELECT * FROM sites WHERE owner_id = $1 ORDER BY updated_at DESC")
                .bind(uid)
                .fetch_all(pool)
                .await?
        }
        (None, Some(gid)) => {
            sqlx::query("SELECT * FROM sites WHERE guest_id = $1 ORDER BY updated_at DESC")
                .bind(gid)
                .fetch_all(pool)
                .await?
        }
        (None, None) => return Ok(Vec::new()),
    };
    Ok(rows.iter().map(map_site).collect())
}

pub async fn update_site_spec(
    pool: &PgPool,
    id: &str,
    spec: &SiteSpec,
    save_version: bool,
    label: &str,
) -> AppResult<Option<SiteRecord>> {
    let now = Utc::now();
    let spec_val = serde_json::to_value(spec).unwrap_or_else(|_| json!({}));

    sqlx::query("UPDATE sites SET spec_json = $1, updated_at = $2 WHERE id = $3")
        .bind(&spec_val)
        .bind(now)
        .bind(id)
        .execute(pool)
        .await?;

    if save_version {
        sqlx::query(
            "INSERT INTO site_versions (id, site_id, spec_json, label, created_at)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(format!("ver-{}", &Uuid::new_v4().to_string()[..10]))
        .bind(id)
        .bind(&spec_val)
        .bind(label)
        .bind(now)
        .execute(pool)
        .await?;

        sqlx::query(
            "DELETE FROM site_versions WHERE site_id = $1 AND id NOT IN (
               SELECT id FROM site_versions WHERE site_id = $2 ORDER BY created_at DESC LIMIT 25
             )",
        )
        .bind(id)
        .bind(id)
        .execute(pool)
        .await?;
    }

    get_site_by_id(pool, id).await
}

pub async fn is_slug_available(pool: &PgPool, slug: &str, exclude_id: Option<&str>) -> AppResult<bool> {
    let row = match exclude_id {
        Some(eid) => {
            sqlx::query("SELECT id FROM sites WHERE slug = $1 AND id != $2 LIMIT 1")
                .bind(slug.to_lowercase())
                .bind(eid)
                .fetch_optional(pool)
                .await?
        }
        None => {
            sqlx::query("SELECT id FROM sites WHERE slug = $1 LIMIT 1")
                .bind(slug.to_lowercase())
                .fetch_optional(pool)
                .await?
        }
    };
    Ok(row.is_none())
}

pub async fn publish_site(
    pool: &PgPool,
    id: &str,
    slug: &str,
    spec: &SiteSpec,
) -> AppResult<Option<SiteRecord>> {
    let now = Utc::now();
    let spec_val = serde_json::to_value(spec).unwrap_or_else(|_| json!({}));

    sqlx::query(
        "UPDATE sites
         SET slug = $1, status = 'published', spec_json = $2, checked_at = $3,
             published_at = COALESCE(published_at, $4), updated_at = $5
         WHERE id = $6",
    )
    .bind(slug.to_lowercase())
    .bind(&spec_val)
    .bind(now)
    .bind(now)
    .bind(now)
    .bind(id)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO site_versions (id, site_id, spec_json, label, created_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(format!("ver-{}", &Uuid::new_v4().to_string()[..10]))
    .bind(id)
    .bind(&spec_val)
    .bind("Diterbitkan ke publik")
    .bind(now)
    .execute(pool)
    .await?;

    get_site_by_id(pool, id).await
}

pub async fn delete_site(pool: &PgPool, id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM sites WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_versions(pool: &PgPool, site_id: &str) -> AppResult<Vec<SiteVersionRecord>> {
    let rows = sqlx::query(
        "SELECT id, site_id, spec_json, label, created_at
         FROM site_versions
         WHERE site_id = $1
         ORDER BY created_at DESC
         LIMIT 25",
    )
    .bind(site_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .iter()
        .map(|r| {
            let spec_val: Value = r.get("spec_json");
            let parsed: SiteSpec = serde_json::from_value(spec_val).unwrap_or_default();
            let created_at: DateTime<Utc> = r.get("created_at");
            SiteVersionRecord {
                id: r.get("id"),
                site_id: r.get("site_id"),
                spec: normalize_site_spec(parsed),
                label: r.get("label"),
                created_at: created_at.to_rfc3339(),
            }
        })
        .collect())
}

pub async fn claim_guest_sites(pool: &PgPool, guest_id: &str, user_id: &str) -> AppResult<()> {
    sqlx::query("UPDATE sites SET owner_id = $1, guest_id = NULL WHERE guest_id = $2 AND owner_id IS NULL")
        .bind(user_id)
        .bind(guest_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn increment_metric(pool: &PgPool, slug: &str, metric: &str) -> AppResult<()> {
    let sql = if metric == "wa_click" {
        "UPDATE sites SET wa_clicks_count = wa_clicks_count + 1 WHERE slug = $1"
    } else {
        "UPDATE sites SET views_count = views_count + 1 WHERE slug = $1"
    };
    sqlx::query(sql).bind(slug.to_lowercase()).execute(pool).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn create_inquiry(
    pool: &PgPool,
    site_id: &str,
    inquiry_type: &str,
    buyer_name: &str,
    buyer_contact: &str,
    company_name: &str,
    country: &str,
    summary: &str,
    total_amount: i64,
    details: &Value,
) -> AppResult<InquiryRecord> {
    let id = format!("inq-{}", &Uuid::new_v4().to_string()[..12]);
    let now = Utc::now();
    let total = total_amount.max(0);

    sqlx::query(
        "INSERT INTO inquiries
         (id, site_id, type, buyer_name, buyer_contact, company_name, country, summary, total_amount, details_json, status, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'baru', $11)",
    )
    .bind(&id)
    .bind(site_id)
    .bind(inquiry_type)
    .bind(buyer_name)
    .bind(buyer_contact)
    .bind(company_name)
    .bind(country)
    .bind(summary)
    .bind(total)
    .bind(details)
    .bind(now)
    .execute(pool)
    .await?;

    Ok(InquiryRecord {
        id,
        site_id: site_id.into(),
        site_name: String::new(),
        site_slug: None,
        inquiry_type: inquiry_type.into(),
        buyer_name: buyer_name.into(),
        buyer_contact: buyer_contact.into(),
        company_name: company_name.into(),
        country: country.into(),
        summary: summary.into(),
        total_amount: total,
        details: details.clone(),
        status: "baru".into(),
        created_at: now.to_rfc3339(),
    })
}

pub async fn list_inquiries_for_actor(pool: &PgPool, actor: &RequestActor) -> AppResult<Vec<InquiryRecord>> {
    let sites = list_sites_for_actor(pool, actor).await?;
    if sites.is_empty() {
        return Ok(Vec::new());
    }
    let site_ids: Vec<String> = sites.into_iter().map(|s| s.id).collect();

    let rows = sqlx::query(
        "SELECT i.*, s.slug AS site_slug, COALESCE(s.spec_json->'business'->>'name', '') AS site_name
         FROM inquiries i
         JOIN sites s ON s.id = i.site_id
         WHERE i.site_id = ANY($1)
         ORDER BY i.created_at DESC
         LIMIT 200",
    )
    .bind(&site_ids)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .iter()
        .map(|r| {
            let details: Value = r.get("details_json");
            let created_at: DateTime<Utc> = r.get("created_at");
            InquiryRecord {
                id: r.get("id"),
                site_id: r.get("site_id"),
                site_name: r.get("site_name"),
                site_slug: r.get("site_slug"),
                inquiry_type: r.get("type"),
                buyer_name: r.get("buyer_name"),
                buyer_contact: r.get("buyer_contact"),
                company_name: r.get("company_name"),
                country: r.get("country"),
                summary: r.get("summary"),
                total_amount: r.get("total_amount"),
                details,
                status: r.get("status"),
                created_at: created_at.to_rfc3339(),
            }
        })
        .collect())
}

pub async fn update_inquiry_status(
    pool: &PgPool,
    inquiry_id: &str,
    status: &str,
    actor: &RequestActor,
) -> AppResult<bool> {
    let sites = list_sites_for_actor(pool, actor).await?;
    if sites.is_empty() {
        return Ok(false);
    }
    let site_ids: Vec<String> = sites.into_iter().map(|s| s.id).collect();

    let result = sqlx::query(
        "UPDATE inquiries SET status = $1 WHERE id = $2 AND site_id = ANY($3)",
    )
    .bind(status)
    .bind(inquiry_id)
    .bind(&site_ids)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn create_report(pool: &PgPool, site_id: &str, reason: &str, note: &str) -> AppResult<()> {
    sqlx::query("INSERT INTO reports (id, site_id, reason, note, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(format!("rpt-{}", &Uuid::new_v4().to_string()[..10]))
        .bind(site_id)
        .bind(reason.chars().take(80).collect::<String>())
        .bind(note.chars().take(400).collect::<String>())
        .bind(Utc::now())
        .execute(pool)
        .await?;
    Ok(())
}
