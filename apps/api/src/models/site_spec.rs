use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::services::nlp::{normalize_whatsapp, province_timezone};

pub const CATEGORIES: &[&str] = &[
    "kuliner",
    "kue",
    "kopi",
    "ekspor",
    "fashion",
    "kerajinan",
    "jasa",
    "lainnya",
];

pub const MODES: &[&str] = &["umkm_catalog", "export_b2b", "service_local"];
pub const TIMEZONES: &[&str] = &["WIB", "WITA", "WIT"];
pub const PAYMENTS: &[&str] = &["tunai", "transfer", "qris"];
pub const FULFILLMENTS: &[&str] = &["ambil", "antar", "cod", "kirim", "ekspor"];
pub const BADGE_TYPES: &[&str] = &["halal", "pirt", "bpom", "nib", "iso"];
pub const LAYOUT_IDS: &[&str] = &[
    "editorial",
    "export",
    "culinary",
    "artisan",
    "service",
    "boutique",
    "gallery",
    "pantry",
    "minimal",
];
pub const PALETTE_IDS: &[&str] = &[
    "cobalt-clean",
    "warm-terracotta",
    "forest-craft",
    "navy-export",
    "espresso-gold",
    "slate-modern",
    "noir-gallery",
    "olive-pantry",
    "kyoto-sand",
];
pub const FONT_PAIRINGS: &[&str] = &["editorial", "modern", "warm"];
pub const CATALOG_STYLES: &[&str] = &[
    "auto",
    "grid",
    "lookbook",
    "spotlight",
    "carousel",
    "menu",
    "list",
    "atelier",
    "hud",
];
pub const SECTION_TYPES: &[&str] = &[
    "hero",
    "highlights",
    "catalog",
    "about",
    "trust",
    "testimonials",
    "faq",
    "rfq",
    "contact",
];
pub const SOURCES: &[&str] = &["cerita", "ai", "pemilik", "desain"];
pub const PRODUCT_BADGES: &[&str] = &[
    "",
    "diskon",
    "terlaris",
    "baru",
    "terbatas",
    "rekomendasi",
];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SiteSpec {
    pub version: u32,
    pub business: BusinessInfo,
    pub hero: HeroInfo,
    pub highlights: Vec<HighlightItem>,
    pub products: Vec<ProductItem>,
    pub testimonials: Vec<TestimonialItem>,
    pub faqs: Vec<FaqItem>,
    pub design: DesignInfo,
    pub sections: Vec<SectionConfig>,
    pub meta: MetaInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BusinessInfo {
    pub name: String,
    pub tagline: String,
    pub tagline_en: String,
    pub story: String,
    pub story_en: String,
    pub category: String,
    pub mode: String,
    pub bilingual: bool,
    pub location: LocationInfo,
    pub timezone: String,
    pub hours: Vec<HourRow>,
    pub whatsapp: String,
    pub email: String,
    pub instagram: String,
    pub badges: Vec<BadgeItem>,
    pub payment: Vec<String>,
    pub fulfillment: Vec<String>,
    pub delivery_note: String,
    pub export_meta: ExportMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct LocationInfo {
    pub city: String,
    pub province: String,
    pub address: String,
    pub maps_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct HourRow {
    pub days: String,
    pub open: String,
    pub close: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BadgeItem {
    #[serde(rename = "type")]
    pub badge_type: String,
    pub number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ExportMeta {
    pub moq_default: String,
    pub production_capacity: String,
    pub shipping_ports: String,
    pub lead_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct HeroInfo {
    pub headline: String,
    pub headline_en: String,
    pub subheadline: String,
    pub subheadline_en: String,
    pub cta_label: String,
    pub cta_label_en: String,
    pub image_url: String,
    pub badge_text: String,
    pub badge_text_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct HighlightItem {
    pub id: String,
    pub title: String,
    pub title_en: String,
    pub description: String,
    pub description_en: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ProductItem {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub price: i64,
    pub original_price: i64,
    pub price_note: String,
    pub badge: String,
    pub unit: String,
    pub moq: String,
    pub hs_code: String,
    pub category: String,
    pub description: String,
    pub description_en: String,
    pub image_url: String,
    pub available: bool,
    pub featured: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct TestimonialItem {
    pub id: String,
    pub author: String,
    pub role: String,
    pub quote: String,
    pub quote_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FaqItem {
    pub id: String,
    pub question: String,
    pub question_en: String,
    pub answer: String,
    pub answer_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DesignInfo {
    pub layout_id: String,
    pub palette_id: String,
    pub font_pairing: String,
    pub catalog_style: String,
}

pub fn default_catalog_style_for_layout(layout_id: &str) -> &'static str {
    match layout_id {
        "boutique" => "lookbook",
        "export" => "spotlight",
        "artisan" => "carousel",
        "culinary" => "menu",
        "service" => "list",
        "gallery" => "atelier",
        "pantry" => "hud",
        "minimal" => "atelier",
        _ => "grid",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SectionConfig {
    pub id: String,
    #[serde(rename = "type")]
    pub section_type: String,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MetaInfo {
    pub sources: HashMap<String, String>,
    pub missing: Vec<String>,
    pub flags: Vec<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteRecord {
    pub id: String,
    pub owner_id: Option<String>,
    pub guest_id: Option<String>,
    pub slug: Option<String>,
    pub status: String,
    pub template_id: Option<String>,
    pub is_demo: bool,
    pub spec: SiteSpec,
    pub views_count: i64,
    pub wa_clicks_count: i64,
    pub checked_at: Option<String>,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteVersionRecord {
    pub id: String,
    pub site_id: String,
    pub spec: SiteSpec,
    pub label: String,
    pub created_at: String,
}

fn clip(s: &str, max: usize) -> String {
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(max).collect()
}

pub fn sanitize_url(url: &str) -> String {
    let t = url.trim();
    if t.is_empty() {
        return String::new();
    }
    if t.starts_with("/images/") || t.starts_with("/uploads/") {
        return t.to_string();
    }
    if t.starts_with("data:image/webp;base64,")
        || t.starts_with("data:image/jpeg;base64,")
        || t.starts_with("data:image/png;base64,")
    {
        return t.chars().take(400_000).collect();
    }
    if t.starts_with("https://") || t.starts_with("http://") {
        return t.chars().take(300).collect();
    }
    String::new()
}

pub fn default_sections_for_mode(mode: &str) -> Vec<SectionConfig> {
    let sec = |t: &str, visible: bool| SectionConfig {
        id: format!("sec-{t}"),
        section_type: t.to_string(),
        visible,
    };

    match mode {
        "export_b2b" => vec![
            sec("hero", true),
            sec("highlights", true),
            sec("catalog", true),
            sec("about", true),
            sec("trust", true),
            sec("testimonials", true),
            sec("rfq", true),
            sec("faq", true),
            sec("contact", true),
        ],
        "service_local" => vec![
            sec("hero", true),
            sec("highlights", true),
            sec("catalog", true),
            sec("testimonials", true),
            sec("about", true),
            sec("faq", true),
            sec("contact", true),
            sec("trust", false),
            sec("rfq", false),
        ],
        _ => vec![
            sec("hero", true),
            sec("catalog", true),
            sec("highlights", true),
            sec("about", true),
            sec("trust", true),
            sec("testimonials", true),
            sec("faq", true),
            sec("contact", true),
            sec("rfq", false),
        ],
    }
}

pub fn normalize_site_spec(mut spec: SiteSpec) -> SiteSpec {
    spec.version = 2;

    if !CATEGORIES.contains(&spec.business.category.as_str()) {
        spec.business.category = "lainnya".to_string();
    }
    if !MODES.contains(&spec.business.mode.as_str()) {
        spec.business.mode = match spec.business.category.as_str() {
            "ekspor" => "export_b2b",
            "jasa" => "service_local",
            _ => "umkm_catalog",
        }
        .to_string();
    }

    spec.business.name = {
        let n = clip(&spec.business.name, 80);
        if n.is_empty() {
            "Usaha Baru".to_string()
        } else {
            n
        }
    };
    spec.business.tagline = clip(&spec.business.tagline, 140);
    spec.business.tagline_en = clip(&spec.business.tagline_en, 140);
    spec.business.story = clip(&spec.business.story, 800);
    spec.business.story_en = clip(&spec.business.story_en, 800);
    spec.business.location.city = clip(&spec.business.location.city, 60);
    spec.business.location.province = clip(&spec.business.location.province, 60);
    spec.business.location.address = clip(&spec.business.location.address, 180);
    spec.business.location.maps_url = sanitize_url(&spec.business.location.maps_url);

    if let Some(tz) = province_timezone(&spec.business.location.province) {
        spec.business.timezone = tz.to_string();
    } else if !TIMEZONES.contains(&spec.business.timezone.as_str()) {
        spec.business.timezone = "WIB".to_string();
    }

    spec.business.hours.truncate(7);
    for row in &mut spec.business.hours {
        row.days = {
            let d = clip(&row.days, 40);
            if d.is_empty() {
                "Setiap hari".to_string()
            } else {
                d
            }
        };
        row.open = {
            let o = clip(&row.open, 10);
            if o.is_empty() { "08.00".to_string() } else { o }
        };
        row.close = {
            let c = clip(&row.close, 10);
            if c.is_empty() { "17.00".to_string() } else { c }
        };
    }
    if spec.business.hours.is_empty() {
        spec.business.hours.push(HourRow {
            days: "Setiap hari".to_string(),
            open: "08.00".to_string(),
            close: "17.00".to_string(),
        });
    }

    spec.business.whatsapp = normalize_whatsapp(&spec.business.whatsapp);
    spec.business.email = clip(&spec.business.email, 120);
    spec.business.instagram = clip(&spec.business.instagram, 80);

    // Strict trust rule: strip any legal badge without a certificate number
    spec.business.badges = spec
        .business
        .badges
        .into_iter()
        .filter_map(|b| {
            let num = clip(&b.number, 60);
            if BADGE_TYPES.contains(&b.badge_type.as_str()) && !num.is_empty() {
                Some(BadgeItem {
                    badge_type: b.badge_type,
                    number: num,
                })
            } else {
                None
            }
        })
        .take(6)
        .collect();

    spec.business.payment = spec
        .business
        .payment
        .into_iter()
        .filter(|p| PAYMENTS.contains(&p.as_str()))
        .take(3)
        .collect();
    if spec.business.payment.is_empty() {
        spec.business.payment = vec!["tunai".to_string(), "transfer".to_string()];
    }

    spec.business.fulfillment = spec
        .business
        .fulfillment
        .into_iter()
        .filter(|f| FULFILLMENTS.contains(&f.as_str()))
        .take(5)
        .collect();
    if spec.business.fulfillment.is_empty() {
        spec.business.fulfillment = if spec.business.mode == "export_b2b" {
            vec!["kirim".to_string(), "ekspor".to_string()]
        } else {
            vec!["ambil".to_string(), "antar".to_string()]
        };
    }

    spec.business.delivery_note = clip(&spec.business.delivery_note, 160);
    spec.business.export_meta.moq_default = clip(&spec.business.export_meta.moq_default, 60);
    spec.business.export_meta.production_capacity =
        clip(&spec.business.export_meta.production_capacity, 80);
    spec.business.export_meta.shipping_ports =
        clip(&spec.business.export_meta.shipping_ports, 120);
    spec.business.export_meta.lead_time = clip(&spec.business.export_meta.lead_time, 60);

    spec.hero.headline = {
        let h = clip(&spec.hero.headline, 140);
        if h.is_empty() {
            spec.business.name.clone()
        } else {
            h
        }
    };
    spec.hero.headline_en = {
        let h = clip(&spec.hero.headline_en, 140);
        if h.is_empty() {
            spec.hero.headline.clone()
        } else {
            h
        }
    };
    spec.hero.subheadline = {
        let s = clip(&spec.hero.subheadline, 280);
        if s.is_empty() {
            spec.business.tagline.clone()
        } else {
            s
        }
    };
    spec.hero.subheadline_en = {
        let s = clip(&spec.hero.subheadline_en, 280);
        if s.is_empty() {
            spec.hero.subheadline.clone()
        } else {
            s
        }
    };
    spec.hero.cta_label = {
        let c = clip(&spec.hero.cta_label, 50);
        if c.is_empty() {
            if spec.business.mode == "export_b2b" {
                "Minta Penawaran Harga".to_string()
            } else {
                "Lihat Katalog".to_string()
            }
        } else {
            c
        }
    };
    spec.hero.cta_label_en = {
        let c = clip(&spec.hero.cta_label_en, 50);
        if c.is_empty() {
            if spec.business.mode == "export_b2b" {
                "Request a Quotation".to_string()
            } else {
                "Browse Catalog".to_string()
            }
        } else {
            c
        }
    };
    spec.hero.image_url = sanitize_url(&spec.hero.image_url);
    spec.hero.badge_text = clip(&spec.hero.badge_text, 60);
    spec.hero.badge_text_en = {
        let b = clip(&spec.hero.badge_text_en, 60);
        if b.is_empty() {
            spec.hero.badge_text.clone()
        } else {
            b
        }
    };

    spec.highlights.truncate(6);
    for (idx, item) in spec.highlights.iter_mut().enumerate() {
        item.id = {
            let id = clip(&item.id, 32);
            if id.is_empty() {
                format!("hl-{}", idx + 1)
            } else {
                id
            }
        };
        item.title = clip(&item.title, 80);
        item.title_en = if item.title_en.trim().is_empty() {
            item.title.clone()
        } else {
            clip(&item.title_en, 80)
        };
        item.description = clip(&item.description, 200);
        item.description_en = if item.description_en.trim().is_empty() {
            item.description.clone()
        } else {
            clip(&item.description_en, 200)
        };
        item.icon = clip(&item.icon, 32);
    }

    spec.products.truncate(30);
    for (idx, prod) in spec.products.iter_mut().enumerate() {
        prod.id = {
            let id = clip(&prod.id, 32);
            if id.is_empty() {
                format!("p-{}", idx + 1)
            } else {
                id
            }
        };
        prod.name = {
            let n = clip(&prod.name, 80);
            if n.is_empty() {
                format!("Produk {}", idx + 1)
            } else {
                n
            }
        };
        prod.name_en = if prod.name_en.trim().is_empty() {
            prod.name.clone()
        } else {
            clip(&prod.name_en, 80)
        };
        prod.price = prod.price.clamp(0, 10_000_000_000);
        prod.original_price = prod.original_price.clamp(0, 10_000_000_000);
        if prod.price <= 0 || prod.original_price <= prod.price {
            prod.original_price = 0;
        }
        prod.badge = prod.badge.trim().to_lowercase();
        if !PRODUCT_BADGES.contains(&prod.badge.as_str()) {
            prod.badge.clear();
        }
        prod.price_note = clip(&prod.price_note, 60);
        prod.unit = {
            let u = clip(&prod.unit, 40);
            if u.is_empty() {
                "per pcs".to_string()
            } else {
                u
            }
        };
        prod.moq = clip(&prod.moq, 40);
        prod.hs_code = clip(&prod.hs_code, 30);
        prod.category = {
            let c = clip(&prod.category, 40);
            if c.is_empty() {
                "Produk Utama".to_string()
            } else {
                c
            }
        };
        prod.description = clip(&prod.description, 260);
        prod.description_en = if prod.description_en.trim().is_empty() {
            prod.description.clone()
        } else {
            clip(&prod.description_en, 260)
        };
        prod.image_url = sanitize_url(&prod.image_url);
    }

    spec.testimonials.truncate(8);
    spec.faqs.truncate(10);

    if !LAYOUT_IDS.contains(&spec.design.layout_id.as_str()) {
        spec.design.layout_id = match spec.business.mode.as_str() {
            "export_b2b" => "export",
            "service_local" => "service",
            _ => "editorial",
        }
        .to_string();
    }
    if !PALETTE_IDS.contains(&spec.design.palette_id.as_str()) {
        spec.design.palette_id = "cobalt-clean".to_string();
    }
    if !FONT_PAIRINGS.contains(&spec.design.font_pairing.as_str()) {
        spec.design.font_pairing = "editorial".to_string();
    }
    if !CATALOG_STYLES.contains(&spec.design.catalog_style.as_str()) {
        spec.design.catalog_style = "auto".to_string();
    }

    let mut seen = std::collections::HashSet::new();
    let mut sections: Vec<SectionConfig> = spec
        .sections
        .into_iter()
        .filter(|s| {
            SECTION_TYPES.contains(&s.section_type.as_str()) && seen.insert(s.section_type.clone())
        })
        .collect();
    for def in default_sections_for_mode(&spec.business.mode) {
        if seen.insert(def.section_type.clone()) {
            sections.push(def);
        }
    }
    spec.sections = sections;

    spec.meta
        .sources
        .retain(|_, v| SOURCES.contains(&v.as_str()));
    spec.meta.missing.truncate(20);
    spec.meta.flags.truncate(10);
    if spec.meta.updated_at.trim().is_empty() {
        spec.meta.updated_at = chrono::Utc::now().format("%Y-%m-%d").to_string();
    }

    spec
}
