use std::sync::LazyLock;

use regex::Regex;

use crate::models::site_spec::{HourRow, SiteSpec};

pub fn province_timezone(province: &str) -> Option<&'static str> {
    match province.trim() {
        "Aceh"
        | "Sumatera Utara"
        | "Sumatera Barat"
        | "Riau"
        | "Kepulauan Riau"
        | "Jambi"
        | "Sumatera Selatan"
        | "Bengkulu"
        | "Kepulauan Bangka Belitung"
        | "Lampung"
        | "Banten"
        | "DKI Jakarta"
        | "Jawa Barat"
        | "Jawa Tengah"
        | "DI Yogyakarta"
        | "Jawa Timur"
        | "Kalimantan Barat"
        | "Kalimantan Tengah" => Some("WIB"),
        "Bali"
        | "Nusa Tenggara Barat"
        | "Nusa Tenggara Timur"
        | "Kalimantan Selatan"
        | "Kalimantan Timur"
        | "Kalimantan Utara"
        | "Sulawesi Utara"
        | "Gorontalo"
        | "Sulawesi Tengah"
        | "Sulawesi Barat"
        | "Sulawesi Selatan"
        | "Sulawesi Tenggara" => Some("WITA"),
        "Maluku"
        | "Maluku Utara"
        | "Papua"
        | "Papua Barat"
        | "Papua Barat Daya"
        | "Papua Tengah"
        | "Papua Pegunungan"
        | "Papua Selatan" => Some("WIT"),
        _ => None,
    }
}

const CITY_PROVINCES: &[(&str, &str)] = &[
    ("banda aceh", "Aceh"),
    ("takengon", "Aceh"),
    ("medan", "Sumatera Utara"),
    ("padang", "Sumatera Barat"),
    ("bukittinggi", "Sumatera Barat"),
    ("pekanbaru", "Riau"),
    ("batam", "Kepulauan Riau"),
    ("jambi", "Jambi"),
    ("palembang", "Sumatera Selatan"),
    ("bengkulu", "Bengkulu"),
    ("pangkalpinang", "Kepulauan Bangka Belitung"),
    ("bandar lampung", "Lampung"),
    ("lampung", "Lampung"),
    ("serang", "Banten"),
    ("tangerang", "Banten"),
    ("jakarta", "DKI Jakarta"),
    ("bandung", "Jawa Barat"),
    ("bogor", "Jawa Barat"),
    ("depok", "Jawa Barat"),
    ("bekasi", "Jawa Barat"),
    ("cirebon", "Jawa Barat"),
    ("garut", "Jawa Barat"),
    ("semarang", "Jawa Tengah"),
    ("solo", "Jawa Tengah"),
    ("surakarta", "Jawa Tengah"),
    ("jepara", "Jawa Tengah"),
    ("pekalongan", "Jawa Tengah"),
    ("magelang", "Jawa Tengah"),
    ("yogyakarta", "DI Yogyakarta"),
    ("jogja", "DI Yogyakarta"),
    ("surabaya", "Jawa Timur"),
    ("malang", "Jawa Timur"),
    ("sidoarjo", "Jawa Timur"),
    ("banyuwangi", "Jawa Timur"),
    ("pontianak", "Kalimantan Barat"),
    ("palangkaraya", "Kalimantan Tengah"),
    ("palangka raya", "Kalimantan Tengah"),
    ("banjarmasin", "Kalimantan Selatan"),
    ("balikpapan", "Kalimantan Timur"),
    ("samarinda", "Kalimantan Timur"),
    ("tarakan", "Kalimantan Utara"),
    ("denpasar", "Bali"),
    ("ubud", "Bali"),
    ("bali", "Bali"),
    ("mataram", "Nusa Tenggara Barat"),
    ("lombok", "Nusa Tenggara Barat"),
    ("kupang", "Nusa Tenggara Timur"),
    ("labuan bajo", "Nusa Tenggara Timur"),
    ("manado", "Sulawesi Utara"),
    ("gorontalo", "Gorontalo"),
    ("palu", "Sulawesi Tengah"),
    ("mamuju", "Sulawesi Barat"),
    ("makassar", "Sulawesi Selatan"),
    ("kendari", "Sulawesi Tenggara"),
    ("ambon", "Maluku"),
    ("ternate", "Maluku Utara"),
    ("sorong", "Papua Barat Daya"),
    ("manokwari", "Papua Barat"),
    ("jayapura", "Papua"),
    ("merauke", "Papua Selatan"),
];

pub fn detect_timezone(city: &str, province: &str) -> (String, String) {
    if let Some(tz) = province_timezone(province) {
        return (tz.to_string(), province.to_string());
    }
    let key = city.trim().to_lowercase();
    for (c, prov) in CITY_PROVINCES {
        if key.contains(c) {
            let tz = province_timezone(prov).unwrap_or("WIB");
            return (tz.to_string(), (*prov).to_string());
        }
    }
    ("WIB".to_string(), province.to_string())
}

pub fn normalize_whatsapp(raw: &str) -> String {
    let mut digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return String::new();
    }
    if let Some(rest) = digits.strip_prefix('0') {
        digits = format!("62{rest}");
    } else if digits.starts_with('8') {
        digits = format!("62{digits}");
    }
    digits.chars().take(15).collect()
}

pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for c in input.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_matches('-').chars().take(48).collect()
}

pub fn is_reserved_slug(slug: &str) -> bool {
    matches!(
        slug,
        "api"
            | "admin"
            | "studio"
            | "editor"
            | "dashboard"
            | "desain"
            | "mulai"
            | "masuk"
            | "daftar"
            | "keluar"
            | "tentang"
            | "harga"
            | "bantuan"
            | "faq"
            | "s"
            | "situs"
            | "situs-saya"
            | "privacy"
            | "privasi"
            | "terms"
            | "syarat"
            | "health"
            | "robots"
            | "sitemap"
            | "favicon"
            | "uploads"
            | "static"
            | "images"
            | "demo"
            | "test"
            | "lokaweb"
    )
}

pub fn parse_indonesian_price(text: &str) -> i64 {
    static WEIGHT_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\d+(?:[.,]\d+)?\s*(?:gr|g|gram|kg|ml|l|liter|cm|mm|m|pcs|buah|biji|porsi|lembar|meter)\b").unwrap()
    });
    static JUTA_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(\d+(?:[.,]\d+)?)\s*(?:juta|jt)\b").unwrap());
    static RIBU_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(\d+(?:[.,]\d+)?)\s*(?:ribu|rb|k)\b").unwrap());
    static RP_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:rp\.?\s*)?(\d{1,3}(?:\.\d{3})+|\d{4,9})\b").unwrap()
    });

    let cleaned = text.trim().to_lowercase();
    if cleaned.is_empty() || WEIGHT_RE.is_match(&cleaned) {
        return 0;
    }

    if let Some(cap) = JUTA_RE.captures(&cleaned)
        && let Ok(v) = cap[1].replace(',', ".").parse::<f64>()
    {
        return (v * 1_000_000.0).round() as i64;
    }
    if let Some(cap) = RIBU_RE.captures(&cleaned)
        && let Ok(v) = cap[1].replace(',', ".").parse::<f64>()
    {
        return (v * 1_000.0).round() as i64;
    }
    if let Some(cap) = RP_RE.captures(&cleaned) {
        let digits = cap[1].replace('.', "");
        if let Ok(v) = digits.parse::<i64>()
            && v >= 500
        {
            return v;
        }
    }
    0
}

pub fn redact_pii_for_ai(text: &str) -> (String, Vec<String>) {
    static PHONE_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:\+62|62|0)[\s-]?8\d{1,3}[\s-]?\d{3,4}[\s-]?\d{3,5}").unwrap());

    let mut phones = Vec::new();
    let sanitized = PHONE_RE
        .replace_all(text, |caps: &regex::Captures| {
            phones.push(normalize_whatsapp(&caps[0]));
            "[NOMOR_WA_DILINDUNGI]"
        })
        .to_string();
    (sanitized, phones)
}

fn normalize_leetspeak(input: &str) -> String {
    input
        .to_lowercase()
        .replace('0', "o")
        .replace('1', "i")
        .replace('3', "e")
        .replace('4', "a")
        .replace('5', "s")
        .replace('@', "a")
}

pub fn moderate_text(text: &str) -> Vec<String> {
    static RULES: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
        vec![
            (
                "judi",
                Regex::new(r"\b(slot|gacor|maxwin|judol|togel|sbobet|poker|casino|taruhan)\b")
                    .unwrap(),
            ),
            (
                "pinjol_ilegal",
                Regex::new(r"\b(pinjol\s*ilegal|tanpa\s*verifikasi\s*ojk|bunga\s*harian\s*cair)\b")
                    .unwrap(),
            ),
            (
                "pornografi",
                Regex::new(r"\b(pornografi|bokep|dewasa\s*18\+|vcs|open\s*bo)\b").unwrap(),
            ),
            (
                "obat_terlarang",
                Regex::new(r"\b(narkoba|sabu|ganja|pil\s*koplo|obat\s*aborsi)\b").unwrap(),
            ),
            (
                "penipuan",
                Regex::new(r"\b(penggandaan\s*uang|investasi\s*pasti\s*untung|skema\s*ponzi)\b")
                    .unwrap(),
            ),
            (
                "sara",
                Regex::new(r"\b(ujaran\s*kebencian|anti\s*sara\s*ekstrem)\b").unwrap(),
            ),
        ]
    });

    let norm = normalize_leetspeak(text);
    RULES
        .iter()
        .filter(|(_, re)| re.is_match(&norm))
        .map(|(flag, _)| (*flag).to_string())
        .collect()
}

pub fn moderate_site_spec(spec: &SiteSpec) -> Vec<String> {
    let mut parts = vec![
        spec.business.name.as_str(),
        spec.business.tagline.as_str(),
        spec.business.story.as_str(),
        spec.hero.headline.as_str(),
        spec.hero.subheadline.as_str(),
    ];
    for p in &spec.products {
        parts.push(p.name.as_str());
        parts.push(p.description.as_str());
    }
    moderate_text(&parts.join(" "))
}

pub fn detect_category_and_mode(story: &str) -> (&'static str, &'static str) {
    let s = story.to_lowercase();
    let has = |pat: &str| Regex::new(pat).map(|r| r.is_match(&s)).unwrap_or(false);

    if has(r"\b(ekspor|export|buyer|fob|cif|moq|hs code|kontainer|container|rfq|grosir global)\b") {
        ("ekspor", "export_b2b")
    } else if has(r"\b(kopi|coffee|roastery|arabika|robusta|matcha|teh|minuman|boba|jus)\b") {
        ("kopi", "umkm_catalog")
    } else if has(r"\b(kue|bakery|roti|bolu|brownies|barongko|jajanan|snack|pastry|cake|donat)\b") {
        ("kue", "umkm_catalog")
    } else if has(r"\b(warung|rumah makan|rendang|nasi|bakso|soto|sate|ayam|katering|catering|kuliner|restoran|cafe)\b") {
        ("kuliner", "umkm_catalog")
    } else if has(r"\b(tenun|batik|kerajinan|rotan|anyaman|gerabah|kriya|furnitur|furniture|mebel|souvenir)\b") {
        ("kerajinan", if has(r"\b(buyer|ekspor|export)\b") { "export_b2b" } else { "umkm_catalog" })
    } else if has(r"\b(fashion|baju|hijab|gamis|kemeja|distro|tas|sepatu lokal|butik|apparel)\b") {
        ("fashion", "umkm_catalog")
    } else if has(r"\b(jasa|laundry|cuci sepatu|bengkel|servis|salon|barber|studio foto|konsultan|klinik|kursus|les)\b") {
        ("jasa", "service_local")
    } else {
        ("lainnya", "umkm_catalog")
    }
}

pub fn extract_city_from_story(story: &str) -> (String, String, String) {
    let lower = story.to_lowercase();
    let mut sorted: Vec<(&str, &str)> = CITY_PROVINCES.to_vec();
    sorted.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    for (city_key, prov) in sorted {
        let pat = format!(r"\b{}\b", regex::escape(city_key));
        if Regex::new(&pat).map(|r| r.is_match(&lower)).unwrap_or(false) {
            let titled = city_key
                .split(' ')
                .map(|w| {
                    let mut chars = w.chars();
                    match chars.next() {
                        Some(f) => format!("{}{}", f.to_uppercase(), chars.as_str()),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            let tz = province_timezone(prov).unwrap_or("WIB");
            return (titled, prov.to_string(), tz.to_string());
        }
    }
    (String::new(), String::new(), "WIB".to_string())
}

pub fn extract_business_name(story: &str) -> String {
    static PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        vec![
            Regex::new(r#"(?i)(?:nama(?:nya)?|usaha kami|toko kami|brand kami|bisnis kami)\s+(?:adalah\s+|yaitu\s+)?["']?([A-Za-z0-9][A-Za-z0-9\s&'.-]{2,42}?)(?:[.,;\n]|\s+(?:di|yang|menjual|jual|buka|menyediakan|bergerak)\b)"#).unwrap(),
            Regex::new(r#"(?i)^(?:saya|aku|kami)\s+(?:dari|punya)\s+([A-Za-z][A-Za-z0-9\s&'.-]{2,38}?)(?:[.,;\n]|\s+(?:di|menjual|jual|buka)\b)"#).unwrap(),
            Regex::new(r#"^(?:Kami|Saya|Aku)\s+(?:pemasok|eksportir|usaha|toko|kelompok|jasa)?[^.,;\n]{0,20}?\b([A-Z][A-Za-z0-9&'.-]+(?:\s+[A-Z][A-Za-z0-9&'.-]+){1,4})\s+di\s+"#).unwrap(),
        ]
    });

    for re in PATTERNS.iter() {
        if let Some(cap) = re.captures(story)
            && let Some(m) = cap.get(1)
        {
            let candidate = m.as_str().trim();
            if !candidate.is_empty() {
                return candidate.to_string();
            }
        }
    }
    String::new()
}

pub fn extract_hours(story: &str) -> Vec<HourRow> {
    static HOURS_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)jam\s+(\d{1,2})(?:[.:](\d{2}))?\s*(pagi|siang|sore|malam)?\s*(?:sampai|s/d|-|hingga)\s*(?:jam\s*)?(\d{1,2})(?:[.:](\d{2}))?\s*(pagi|siang|sore|malam)?").unwrap()
    });
    static DAYS_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)senin\s*(?:-|sampai)\s*(?:jumat|sabtu|minggu)").unwrap());

    let Some(cap) = HOURS_RE.captures(story) else {
        return Vec::new();
    };

    let to_24 = |h_str: &str, m_str: Option<&str>, period: Option<&str>| -> String {
        let mut h = h_str.parse::<i32>().unwrap_or(8);
        let m = m_str.and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        match period.map(|p| p.to_lowercase()).as_deref() {
            Some("sore") | Some("malam") if h < 12 => h += 12,
            Some("siang") if h < 11 => h += 12,
            _ => {}
        }
        format!("{:02}.{:02}", h.clamp(0, 23), m.clamp(0, 59))
    };

    let open = to_24(&cap[1], cap.get(2).map(|m| m.as_str()), cap.get(3).map(|m| m.as_str()));
    let close_h: i32 = cap[4].parse().unwrap_or(17);
    let fallback_period = if close_h <= 10 { Some("malam") } else { None };
    let close = to_24(
        &cap[4],
        cap.get(5).map(|m| m.as_str()),
        cap.get(6).map(|m| m.as_str()).or(fallback_period),
    );

    let days = DAYS_RE
        .find(story)
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "Setiap hari".to_string());

    vec![HourRow { days, open, close }]
}

#[derive(Debug, Clone)]
pub struct ExtractedProduct {
    pub name: String,
    pub price: i64,
    pub unit: String,
}

pub fn extract_products(story: &str) -> Vec<ExtractedProduct> {
    static SPLIT_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)[.!?;,\n]|\s+(?:dan|sama|serta)\s+").unwrap());
    static SKIP_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:buka|tutup|lokasi|alamat|whatsapp|wa|hubungi|terima|pembayaran|bisa)\b").unwrap()
    });
    static HAS_PRICE_TOKEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(rb|ribu|k|rp|juta|jt)\b").unwrap());
    static PRICE_MATCH_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)((?:rp\.?\s*)?\d+(?:[.,]\d+)?\s*(?:juta|jt|ribu|rb|k)\b|(?:rp\.?\s*)\d{1,3}(?:\.\d{3})+|\b\d{1,3}\.\d{3}\b)").unwrap()
    });
    static NOISE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(harganya|harga|mulai|dari|seharga|ada|tersedia|jual|menjual|kami|saya|aku|menu|produk|layanan|jasa|seporsi|segelas|sepasang|sebox)\b").unwrap()
    });
    static UNIT_STRIP_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:per|/)\s*(porsi|box|dus|pcs|buah|gelas|pack|bungkus|kg|gram|pasang|botol|toples|mangkok|lembar)\b").unwrap()
    });
    static UNIT_MATCH_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:per\s+|/)?(porsi|box|dus|pcs|buah|gelas|pack|bungkus|kg|pasang|botol|toples|mangkok|lembar|cup)\b").unwrap()
    });

    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for raw in SPLIT_RE.split(story) {
        let clause = raw.trim();
        if clause.len() < 4 {
            continue;
        }
        if SKIP_RE.is_match(clause) && !HAS_PRICE_TOKEN.is_match(clause) {
            continue;
        }
        let Some(pm) = PRICE_MATCH_RE.find(clause) else {
            continue;
        };
        let price = parse_indonesian_price(pm.as_str());
        if price <= 0 {
            continue;
        }

        let without_price = clause.replace(pm.as_str(), " ");
        let without_noise = NOISE_RE.replace_all(&without_price, " ");
        let without_unit = UNIT_STRIP_RE.replace_all(&without_noise, " ");
        let cleaned = without_unit
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .trim_matches(|c: char| c == '-' || c == ':' || c == '.' || c.is_whitespace())
            .to_string();

        if cleaned.len() < 2 || cleaned.len() > 60 {
            continue;
        }
        let mut chars = cleaned.chars();
        let name = match chars.next() {
            Some(f) => format!("{}{}", f.to_uppercase(), chars.as_str()),
            None => continue,
        };

        if !seen.insert(name.to_lowercase()) {
            continue;
        }

        let unit = UNIT_MATCH_RE
            .captures(clause)
            .map(|c| format!("per {}", c[1].to_lowercase()))
            .unwrap_or_else(|| {
                let lc = clause.to_lowercase();
                if lc.contains("seporsi") {
                    "per porsi".to_string()
                } else if lc.contains("segelas") {
                    "per gelas".to_string()
                } else if lc.contains("sepasang") {
                    "per pasang".to_string()
                } else {
                    "per pcs".to_string()
                }
            });

        out.push(ExtractedProduct { name, price, unit });
        if out.len() >= 12 {
            break;
        }
    }

    out
}

pub fn extract_payment_fulfillment(story: &str, mode: &str) -> (Vec<String>, Vec<String>) {
    let s = story.to_lowercase();
    let mut payment = Vec::new();
    if s.contains("tunai") || s.contains("cash") || s.contains("cod") {
        payment.push("tunai".to_string());
    }
    if s.contains("transfer") || s.contains("bank") || s.contains("bca") || s.contains("bri") || s.contains("mandiri") {
        payment.push("transfer".to_string());
    }
    if s.contains("qris") {
        payment.push("qris".to_string());
    }
    if payment.is_empty() {
        payment.push("tunai".to_string());
        payment.push("transfer".to_string());
    }

    let mut fulfillment = Vec::new();
    if s.contains("ambil") || s.contains("pick up") || s.contains("makan di tempat") {
        fulfillment.push("ambil".to_string());
    }
    if s.contains("antar") || s.contains("delivery") || s.contains("kurir") {
        fulfillment.push("antar".to_string());
    }
    if s.contains("cod") {
        fulfillment.push("cod".to_string());
    }
    if s.contains("kirim") || s.contains("ekspedisi") || s.contains("luar kota") {
        fulfillment.push("kirim".to_string());
    }
    if s.contains("ekspor") || s.contains("export") || s.contains("fob") || s.contains("cif") {
        fulfillment.push("ekspor".to_string());
    }
    if fulfillment.is_empty() {
        if mode == "export_b2b" {
            fulfillment.push("kirim".to_string());
            fulfillment.push("ekspor".to_string());
        } else {
            fulfillment.push("ambil".to_string());
            fulfillment.push("antar".to_string());
        }
    }

    (payment, fulfillment)
}
