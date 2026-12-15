use crate::models::site_spec::{default_catalog_style_for_layout, SiteSpec};
use crate::services::presets::palette_colors;

pub fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn safe_href(url: &str) -> String {
    let t = url.trim();
    if t.starts_with("https://") || t.starts_with("http://") || t.starts_with('/') {
        escape_html(t)
    } else {
        "#".to_string()
    }
}

fn format_rp(amount: i64) -> String {
    if amount <= 0 {
        return "Hubungi kami".to_string();
    }
    let s = amount.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    format!("Rp{formatted}")
}

pub fn generate_static_html(spec: &SiteSpec, origin: &str) -> String {
    let (bg, surface, surface_alt, ink, muted, primary, border) =
        palette_colors(&spec.design.palette_id);
    let resolve_img = |src: &str| {
        if (src.starts_with("/images/") || src.starts_with("/uploads/")) && !origin.is_empty() {
            format!("{}{src}", origin.trim_end_matches('/'))
        } else {
            src.to_string()
        }
    };

    let mut cards = String::new();
    for p in spec.products.iter().filter(|p| !p.hidden) {
        let img = resolve_img(&p.image_url);
        let img_html = if img.is_empty() {
            String::new()
        } else {
            format!(
                r#"<img src="{}" alt="{}" class="card-img" loading="lazy" />"#,
                safe_href(&img),
                escape_html(&p.name)
            )
        };
        let discount_pct = if p.price > 0 && p.original_price > p.price {
            (((p.original_price - p.price) * 100) / p.original_price).max(1)
        } else {
            0
        };
        let badge_label = if discount_pct > 0 {
            format!("Diskon {discount_pct}%")
        } else {
            match p.badge.as_str() {
                "diskon" => "Diskon".to_string(),
                "terlaris" => "Paling Laris".to_string(),
                "baru" => "Baru".to_string(),
                "terbatas" => "Stok Terbatas".to_string(),
                "rekomendasi" => "Rekomendasi".to_string(),
                _ => String::new(),
            }
        };
        let badge_html = if badge_label.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div style="font-size:11px;font-weight:700;color:var(--primary);margin-bottom:4px;">{}</div>"#,
                escape_html(&badge_label)
            )
        };
        let strike_html = if p.price > 0 && p.original_price > p.price {
            format!(
                r#"<s class="muted" style="font-size:12px;margin-right:6px;">{}</s>"#,
                escape_html(&format_rp(p.original_price))
            )
        } else {
            String::new()
        };
        cards.push_str(&format!(
            r#"<article class="card">{img_html}<div class="card-body">{badge_html}<div class="eyebrow">{}</div><h3>{}</h3><p class="muted">{}</p><div class="foot">{strike_html}<strong>{} {}</strong></div></div></article>"#,
            escape_html(&p.category),
            escape_html(&p.name),
            escape_html(&p.description),
            escape_html(&format_rp(p.price)),
            escape_html(&p.unit),
        ));
    }

    let hero_img = resolve_img(&spec.hero.image_url);
    let hero_img_html = if hero_img.is_empty() {
        String::new()
    } else {
        format!(
            r#"<img src="{}" alt="{}" class="hero-img" />"#,
            safe_href(&hero_img),
            escape_html(&spec.business.name)
        )
    };

    let mut badges_html = String::new();
    if !spec.business.badges.is_empty() {
        badges_html.push_str(r#"<section class="section"><h2>Legalitas Usaha</h2><div class="grid">"#);
        for b in &spec.business.badges {
            badges_html.push_str(&format!(
                r#"<div class="badge"><strong>{}</strong><span>{}</span></div>"#,
                escape_html(&b.badge_type.to_uppercase()),
                escape_html(&b.number)
            ));
        }
        badges_html.push_str("</div></section>");
    }

    let hours_html: String = spec
        .business
        .hours
        .iter()
        .map(|h| {
            format!(
                "<li>{}: {} - {} {}</li>",
                escape_html(&h.days),
                escape_html(&h.open),
                escape_html(&h.close),
                escape_html(&spec.business.timezone)
            )
        })
        .collect();

    let effective_style = if spec.design.catalog_style == "auto" || spec.design.catalog_style.is_empty() {
        default_catalog_style_for_layout(&spec.design.layout_id)
    } else {
        spec.design.catalog_style.as_str()
    };
    let grid_class = match effective_style {
        "lookbook" => "grid grid-lookbook",
        "menu" => "grid grid-menu",
        "list" => "grid grid-list",
        "hud" => "grid grid-hud",
        "atelier" => "grid grid-atelier",
        _ => "grid",
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{title}</title>
<meta name="description" content="{desc}" />
<style>
  :root {{ --bg:{bg}; --surface:{surface}; --alt:{surface_alt}; --ink:{ink}; --muted:{muted}; --primary:{primary}; --border:{border}; }}
  * {{ box-sizing: border-box; }}
  body {{ margin:0; font-family: system-ui, -apple-system, sans-serif; background:var(--bg); color:var(--ink); line-height:1.6; }}
  .wrap {{ max-width:1100px; margin:0 auto; padding:0 20px; }}
  header {{ border-bottom:1px solid var(--border); padding:16px 0; }}
  .hero {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(300px,1fr)); gap:32px; align-items:center; padding:52px 0; }}
  .hero h1 {{ font-size:clamp(2rem,4vw,2.8rem); line-height:1.15; margin:8px 0; }}
  .hero-img {{ width:100%; aspect-ratio:3/2; object-fit:cover; border-radius:16px; border:1px solid var(--border); }}
  .section {{ padding:40px 0; border-top:1px solid var(--border); }}
  .grid {{ display:grid; grid-template-columns:repeat(auto-fill,minmax(260px,1fr)); gap:20px; }}
  .grid-lookbook {{ grid-template-columns:repeat(2,minmax(0,1fr)); gap:14px; }}
  @media (min-width: 720px) {{ .grid-lookbook {{ grid-template-columns:repeat(4,minmax(0,1fr)); gap:20px; }} }}
  .grid-lookbook .card-img {{ aspect-ratio:4/5; }}
  .grid-menu {{ grid-template-columns:1fr; gap:14px; }}
  @media (min-width: 720px) {{ .grid-menu {{ grid-template-columns:repeat(2,minmax(0,1fr)); }} }}
  .grid-menu .card {{ flex-direction:row; align-items:stretch; }}
  .grid-menu .card-img {{ width:112px; height:112px; aspect-ratio:1/1; flex-shrink:0; }}
  .grid-list {{ grid-template-columns:1fr; gap:10px; }}
  .grid-list .card {{ flex-direction:row; align-items:center; }}
  .grid-list .card-img {{ width:76px; height:76px; aspect-ratio:1/1; margin-left:14px; border-radius:10px; flex-shrink:0; }}
  .grid-hud {{ grid-template-columns:repeat(auto-fill,minmax(270px,1fr)); gap:22px; }}
  .grid-hud .card {{ border-radius:22px; }}
  .grid-hud .card-img {{ aspect-ratio:1/1; }}
  .grid-atelier {{ grid-template-columns:repeat(auto-fill,minmax(270px,1fr)); gap:24px; }}
  .grid-atelier .card {{ border-radius:6px; }}
  .grid-atelier .card-img {{ aspect-ratio:4/5; background:#f3f4f6; }}
  .card {{ border:1px solid var(--border); border-radius:14px; overflow:hidden; background:var(--surface); display:flex; flex-direction:column; }}
  .card-img {{ width:100%; aspect-ratio:3/2; object-fit:cover; }}
  .card-body {{ padding:16px; flex:1; display:flex; flex-direction:column; }}
  .foot {{ margin-top:auto; padding-top:12px; }}
  .badge {{ border:1px solid var(--border); background:var(--alt); padding:14px; border-radius:12px; display:flex; flex-direction:column; }}
  .eyebrow {{ font-size:12px; font-weight:600; color:var(--primary); text-transform:uppercase; }}
  .muted {{ color:var(--muted); }}
  footer {{ border-top:1px solid var(--border); padding:24px 0; color:var(--muted); font-size:13px; }}
</style>
</head>
<body>
<header><div class="wrap"><strong>{title}</strong></div></header>
<main class="wrap">
  <section class="hero">
    <div><span class="eyebrow">{badge}</span><h1>{headline}</h1><p class="muted">{subheadline}</p></div>
    {hero_img_html}
  </section>
  <section class="section"><h2>Katalog</h2><div class="{grid_class}">{cards}</div></section>
  <section class="section"><h2>Tentang Kami</h2><p>{story}</p></section>
  {badges_html}
  <section class="section"><h2>Lokasi &amp; Jam Buka</h2><p>{address}</p><ul>{hours_html}</ul></section>
</main>
<footer><div class="wrap">&copy; 2026 {title}. Diekspor dari LokaWeb.</div></footer>
</body>
</html>"#,
        title = escape_html(&spec.business.name),
        desc = escape_html(&spec.business.tagline),
        badge = escape_html(&spec.hero.badge_text),
        headline = escape_html(&spec.hero.headline),
        subheadline = escape_html(&spec.hero.subheadline),
        story = escape_html(&spec.business.story),
        address = escape_html(&spec.business.location.address),
    )
}
