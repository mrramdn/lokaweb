use std::time::Duration;

use chrono::Utc;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};

use crate::models::site_spec::SiteSpec;
use crate::services::auth::hash_password;
use crate::services::presets::demo_site_seeds;

pub mod repo;

pub async fn init_db(database_url: &str, max_connections: u32) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    seed_database(&pool).await?;

    Ok(pool)
}

async fn seed_database(pool: &PgPool) -> Result<(), sqlx::Error> {
    let now = Utc::now();
    let demo_user_id = "usr-demo-lokaweb";

    let exists_user = sqlx::query("SELECT id FROM users WHERE email = $1 LIMIT 1")
        .bind("demo@lokaweb.id")
        .fetch_optional(pool)
        .await?;

    if exists_user.is_none() {
        let hash = hash_password("demo1234").expect("argon2 hash demo password");
        sqlx::query(
            "INSERT INTO users (id, email, name, password_hash, created_at)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT DO NOTHING",
        )
        .bind(demo_user_id)
        .bind("demo@lokaweb.id")
        .bind("Sari Rahmadani (Demo)")
        .bind(hash)
        .bind(now)
        .execute(pool)
        .await?;
    }

    for demo in demo_site_seeds() {
        let existing = sqlx::query(
            "SELECT id, is_demo, (created_at = updated_at) AS untouched, spec_json FROM sites WHERE slug = $1 LIMIT 1",
        )
        .bind(demo.slug)
        .fetch_optional(pool)
        .await?;

        match existing {
            None => {
                let site_id = format!("demo-{}", demo.slug);
                let owner_id = if demo.owner_email == Some("demo@lokaweb.id") {
                    Some(demo_user_id)
                } else {
                    None
                };
                let spec_val = serde_json::to_value(&demo.spec).unwrap_or_else(|_| json!({}));

                sqlx::query(
                    "INSERT INTO sites
                     (id, owner_id, guest_id, slug, status, template_id, is_demo, spec_json, views_count, wa_clicks_count, checked_at, published_at, created_at, updated_at)
                     VALUES ($1, $2, NULL, $3, 'published', $4, TRUE, $5, $6, $7, $8, $9, $10, $11)
                     ON CONFLICT DO NOTHING",
                )
                .bind(&site_id)
                .bind(owner_id)
                .bind(demo.slug)
                .bind(demo.template_id)
                .bind(&spec_val)
                .bind(demo.views)
                .bind(demo.wa_clicks)
                .bind(now)
                .bind(now)
                .bind(now)
                .bind(now)
                .execute(pool)
                .await?;

                sqlx::query(
                    "INSERT INTO site_versions (id, site_id, spec_json, label, created_at)
                     VALUES ($1, $2, $3, $4, $5)
                     ON CONFLICT DO NOTHING",
                )
                .bind(format!("ver-{site_id}-1"))
                .bind(&site_id)
                .bind(&spec_val)
                .bind("Versi awal publikasi")
                .bind(now)
                .execute(pool)
                .await?;
            }
            Some(row) => {
                let is_demo: bool = row.get("is_demo");
                if is_demo {
                    let row_id: String = row.get("id");
                    let untouched: bool = row.get("untouched");
                    if untouched {
                        let spec_val = serde_json::to_value(&demo.spec).unwrap_or_else(|_| json!({}));
                        sqlx::query("UPDATE sites SET spec_json = $1 WHERE id = $2")
                            .bind(&spec_val)
                            .bind(&row_id)
                            .execute(pool)
                            .await?;
                    } else {
                        let raw_spec: serde_json::Value = row.get("spec_json");
                        if let Ok(mut current) = serde_json::from_value::<SiteSpec>(raw_spec) {
                            let has_any_promo = current
                                .products
                                .iter()
                                .any(|p| !p.badge.is_empty() || (p.price > 0 && p.original_price > p.price));
                            if !has_any_promo {
                                let mut changed = false;
                                for prod in &mut current.products {
                                    if let Some(demo_p) = demo.spec.products.iter().find(|dp| dp.id == prod.id) {
                                        if !demo_p.badge.is_empty() && prod.badge.is_empty() {
                                            prod.badge = demo_p.badge.clone();
                                            changed = true;
                                        }
                                        if prod.price > 0 && demo_p.original_price > prod.price && prod.original_price == 0 {
                                            prod.original_price = demo_p.original_price;
                                            changed = true;
                                        }
                                    }
                                }
                                if changed {
                                    let updated_val = serde_json::to_value(&current).unwrap_or_else(|_| json!({}));
                                    sqlx::query("UPDATE sites SET spec_json = $1 WHERE id = $2")
                                        .bind(&updated_val)
                                        .bind(&row_id)
                                        .execute(pool)
                                        .await?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let inq_count: i64 = sqlx::query("SELECT COUNT(*) AS total FROM inquiries")
        .fetch_one(pool)
        .await?
        .get("total");

    if inq_count == 0 {
        let seeds = vec![
            (
                "inq-demo-1",
                "demo-kopi-gayo-nusantara",
                "order",
                "Raka Mahendra",
                "0812-3456-7890",
                "Kedai Kopi Pagi, Bandung",
                "Indonesia",
                "2x House Blend Espresso 1kg, 3x Gayo Natural 200g",
                664_000_i64,
                json!({
                    "items": [
                        { "name": "House Blend Espresso 1kg", "qty": 2, "price": 215000 },
                        { "name": "Gayo Natural 200g", "qty": 3, "price": 78000 }
                    ],
                    "fulfillment": "Kirim ekspedisi",
                    "payment": "Transfer Bank",
                    "notes": "Giling halus untuk espresso 1kg, sisanya biji utuh."
                }),
                "baru",
            ),
            (
                "inq-demo-2",
                "demo-rempah-maluku-jaya",
                "rfq",
                "Elena Novak",
                "elena@nordicfoods.example",
                "Nordic Foods GmbH",
                "Jerman",
                "RFQ: Whole Nutmeg ABCD Grade (2.000 kg, CIF Hamburg)",
                0_i64,
                json!({
                    "product": "Pala Utuh ABCD (Nutmeg)",
                    "quantity": "2.000 kg (Trial LCL)",
                    "notes": "Please share latest moisture COA and sample DHL fee."
                }),
                "baru",
            ),
            (
                "inq-demo-3",
                "demo-kopi-gayo-nusantara",
                "order",
                "Dewi Sartika",
                "0813-9876-5432",
                "",
                "Indonesia",
                "1x Gayo Wine Process 200g, 1x Gayo Honey 250g",
                177_000_i64,
                json!({
                    "items": [
                        { "name": "Gayo Wine Process 200g", "qty": 1, "price": 95000 },
                        { "name": "Gayo Honey 250g", "qty": 1, "price": 82000 }
                    ],
                    "fulfillment": "Kirim ekspedisi",
                    "payment": "QRIS",
                    "notes": "Giling sedang untuk V60."
                }),
                "diproses",
            ),
            (
                "inq-demo-4",
                "demo-rempah-maluku-jaya",
                "rfq",
                "Kenji Takahashi",
                "k.takahashi@osakaspice.example",
                "Osaka Spice Trading Co.",
                "Jepang",
                "RFQ: Dried Lalpari Cloves (1.000 kg, FOB Surabaya)",
                0_i64,
                json!({
                    "product": "Cengkeh Lalpari Kering",
                    "quantity": "1.000 kg",
                    "notes": "Quotation confirmed and evaluation sample dispatched."
                }),
                "selesai",
            ),
        ];

        for (id, site_id, typ, name, contact, company, country, summary, total, details, status) in seeds {
            sqlx::query(
                "INSERT INTO inquiries
                 (id, site_id, type, buyer_name, buyer_contact, company_name, country, summary, total_amount, details_json, status, created_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                 ON CONFLICT DO NOTHING",
            )
            .bind(id)
            .bind(site_id)
            .bind(typ)
            .bind(name)
            .bind(contact)
            .bind(company)
            .bind(country)
            .bind(summary)
            .bind(total)
            .bind(&details)
            .bind(status)
            .bind(now)
            .execute(pool)
            .await?;
        }
    }

    Ok(())
}
