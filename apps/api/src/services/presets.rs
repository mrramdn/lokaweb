use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::site_spec::{normalize_site_spec, SiteSpec};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterTemplate {
    pub id: String,
    pub name: String,
    pub category: String,
    pub mode: String,
    pub layout_id: String,
    pub palette_id: String,
    pub subtitle: String,
    pub description: String,
    pub best_for: String,
    pub preview_image: String,
    pub features: Vec<String>,
    pub sample_slug: String,
    pub spec: SiteSpec,
}

#[derive(Debug, Clone)]
pub struct DemoSiteSeed {
    pub slug: &'static str,
    pub owner_email: Option<&'static str>,
    pub template_id: &'static str,
    pub views: i64,
    pub wa_clicks: i64,
    pub spec: SiteSpec,
}

fn spec_from_json(value: serde_json::Value) -> SiteSpec {
    let parsed: SiteSpec = serde_json::from_value(value).expect("valid preset spec json");
    normalize_site_spec(parsed)
}

pub fn default_image_for_category(category: &str) -> &'static str {
    match category {
        "kopi" => "/images/showcase/coffee-roastery.webp",
        "kue" => "/images/showcase/kue-basah.webp",
        "kuliner" => "/images/showcase/padang-culinary.webp",
        "ekspor" => "/images/showcase/spices-export.webp",
        "kerajinan" => "/images/showcase/tenun-craft.webp",
        "jasa" => "/images/showcase/shoe-care.webp",
        "fashion" => "/images/showcase/fashion-jacket-brown.webp",
        _ => "/images/showcase/bakery-product.webp",
    }
}

pub fn palette_colors(palette_id: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str) {
    // (bg, surface, surface_alt, ink, ink_muted, primary, border)
    match palette_id {
        "warm-terracotta" => ("#fffaf5", "#ffffff", "#f6ebe1", "#2c1a12", "#614538", "#9a3412", "#e8d5c4"),
        "forest-craft" => ("#fcfaf5", "#ffffff", "#eef3ec", "#1a281d", "#475c4b", "#215a36", "#d5dfd3"),
        "navy-export" => ("#ffffff", "#f4f6fa", "#eaf0f8", "#10213d", "#425470", "#1e3a8a", "#d7e0ed"),
        "espresso-gold" => ("#fcf9f4", "#ffffff", "#f2ece1", "#261c15", "#5c4a3c", "#4a3020", "#e3d8c6"),
        "slate-modern" => ("#fafafa", "#ffffff", "#f1f2f4", "#18181b", "#52525b", "#18181b", "#e4e4e7"),
        "noir-gallery" => ("#111315", "#191c20", "#22262c", "#f5f5f4", "#a1a1aa", "#d4a373", "#2b3038"),
        "olive-pantry" => ("#f7ece0", "#fff8f1", "#efe0cf", "#2b3622", "#59654e", "#466323", "#dfcbb4"),
        "kyoto-sand" => ("#ffffff", "#f5f5f4", "#eceeef", "#231f1d", "#64615d", "#45403c", "#e4e2df"),
        _ => ("#ffffff", "#f8fafc", "#eff6ff", "#0f172a", "#475569", "#0c66e4", "#e2e8f0"),
    }
}

fn kopi_gayo_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Kopi Gayo Nusantara",
            "tagline": "Biji arabika dataran tinggi Takengon untuk seduh rumahan dan kedai kopi.",
            "taglineEn": "Highland Aceh Gayo Arabica beans crafted for home brewers and specialty cafes.",
            "story": "Berawal dari kebun keluarga di ketinggian 1.500 mdpl Takengon, kami menyangrai biji arabika dalam batch kecil setiap pekan agar aroma buah dan cokelat alaminya tetap segar sampai ke cangkir pelanggan.",
            "storyEn": "Rooted in family farms at 1,500 MASL in Takengon, we roast Arabica beans weekly in small batches so natural fruit and cocoa notes arrive fresh.",
            "category": "kopi",
            "mode": "umkm_catalog",
            "bilingual": true,
            "location": { "city": "Takengon", "province": "Aceh", "address": "Jl. Sengeda No. 18, Bebesen, Takengon", "mapsUrl": "https://maps.google.com/?q=Takengon+Aceh+Tengah" },
            "timezone": "WIB",
            "hours": [{ "days": "Senin - Sabtu", "open": "08.00", "close": "20.00" }, { "days": "Minggu", "open": "09.00", "close": "17.00" }],
            "whatsapp": "6281200000201",
            "email": "halo@kopigayo.example",
            "instagram": "@kopigayonusantara.demo",
            "badges": [{ "type": "pirt", "number": "P-IRT 2101106010123-28" }, { "type": "nib", "number": "NIB 0220109988776" }],
            "payment": ["tunai", "transfer", "qris"],
            "fulfillment": ["ambil", "antar", "kirim"],
            "deliveryNote": "Pengiriman seluruh Indonesia setiap Senin - Sabtu. Ongkir dikonfirmasi via WhatsApp."
        },
        "hero": {
            "headline": "Arabika Gayo segar dari sangrai mingguan",
            "headlineEn": "Freshly roasted highland Gayo Arabica",
            "subheadline": "Tersedia biji utuh, giling sesuai alat seduh, dan pasokan rutin untuk kedai kopi di seluruh Indonesia.",
            "subheadlineEn": "Whole beans, custom grind sizes, and steady wholesale supply for cafes across Indonesia.",
            "ctaLabel": "Lihat Pilihan Kopi",
            "ctaLabelEn": "Explore Coffee",
            "imageUrl": "/images/showcase/coffee-roastery.webp",
            "badgeText": "Panen Musim 2026",
            "badgeTextEn": "2026 Harvest"
        },
        "highlights": [
            { "id": "hl-1", "title": "Sangrai Tiap Pekan", "titleEn": "Roasted Weekly", "description": "Dikirim maksimal 3 hari setelah tanggal sangrai agar aroma tetap optimal.", "descriptionEn": "Dispatched within 3 days of roasting.", "icon": "flame" },
            { "id": "hl-2", "title": "Asal Kebun Jelas", "titleEn": "Single Origin", "description": "Dipetik merah dari petani mitra Aceh Tengah ketinggian 1.500 mdpl.", "descriptionEn": "Hand-picked from partner farms in Aceh.", "icon": "map-pin" },
            { "id": "hl-3", "title": "Ecer & Grosir Kedai", "titleEn": "Retail & Wholesale", "description": "Tersedia kemasan 200g untuk rumah hingga 5 kg untuk kedai kopi.", "descriptionEn": "Available from 200g pouches to 5kg bags.", "icon": "package" }
        ],
        "products": [
            { "id": "kg-1", "name": "Gayo Natural 200g", "nameEn": "Gayo Natural 200g", "price": 78000, "badge": "terlaris", "unit": "per pouch", "category": "Single Origin", "description": "Profil sangrai light-medium dengan aroma nangka matang dan cokelat susu.", "descriptionEn": "Light-medium roast with ripe jackfruit and milk chocolate notes.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kg-2", "name": "Gayo Wine Process 200g", "nameEn": "Gayo Wine Process 200g", "price": 95000, "badge": "rekomendasi", "unit": "per pouch", "category": "Single Origin", "description": "Fermentasi terkontrol dengan aroma anggur merah dan karamel hangat.", "descriptionEn": "Controlled fermentation with red grape aroma and caramel finish.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kg-3", "name": "House Blend Espresso 1kg", "nameEn": "Espresso House Blend 1kg", "price": 215000, "priceNote": "Harga kedai", "badge": "baru", "unit": "per kg", "category": "Untuk Kedai", "description": "Perpaduan 70% arabika Gayo dan 30% robusta untuk espresso berbody tebal.", "descriptionEn": "70% Gayo Arabica and 30% Robusta for rich espresso crema.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": false, "hidden": false },
            { "id": "kg-4", "name": "Gayo Honey 250g", "nameEn": "Gayo Honey 250g", "price": 82000, "originalPrice": 98000, "badge": "diskon", "unit": "per pouch", "category": "Single Origin", "description": "Rasa seimbang madu hutan, jeruk keprok ringan, dan akhir rasa kacang.", "descriptionEn": "Balanced wild honey, citrus notes, and roasted almond finish.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-1", "author": "Bima Pratama", "role": "Kedai Ruang Seduh, Medan", "quote": "Konsistensi sangrai dan pengiriman tepat waktu membuat kami rutin memesan tiap dua minggu.", "quoteEn": "Consistent roasting and reliable dispatch keep us reordering biweekly." },
            { "id": "t-2", "author": "Nadia Kusuma", "role": "Pelanggan Rumahan, Jakarta", "quote": "Gayo Natural-nya wangi sekali untuk V60. Pesan lewat WhatsApp sangat praktis.", "quoteEn": "Amazing aroma on V60 pour-over and effortless WhatsApp ordering." }
        ],
        "faqs": [
            { "id": "f-1", "question": "Apakah biji kopi bisa digiling sesuai alat seduh?", "questionEn": "Can you grind beans for my brewing method?", "answer": "Bisa. Tulis pilihan gilingan kasar, sedang, atau halus di catatan pesanan WhatsApp.", "answerEn": "Yes. Note coarse, medium, or fine grind inside your WhatsApp order." },
            { "id": "f-2", "question": "Berapa minimal pemesanan harga grosir?", "questionEn": "What is the minimum wholesale order?", "answer": "Pembelian mulai 5 kg sudah mendapatkan potongan harga khusus mitra kedai.", "answerEn": "Orders from 5 kg qualify for partner wholesale pricing." }
        ],
        "design": { "layoutId": "editorial", "paletteId": "forest-craft", "fontPairing": "editorial", "catalogStyle": "grid" },
        "meta": { "sources": { "name": "desain", "location": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn rempah_ekspor_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Nusantara Spice Export",
            "tagline": "Pemasok rempah utuh grade ekspor asal Maluku untuk buyer global dan industri.",
            "taglineEn": "Export-grade whole Indonesian spices sourced directly from Maluku farmers.",
            "story": "Kami bermitra dengan lebih dari 140 petani pala, cengkeh, dan kayu manis di Maluku. Setiap lot melewati sortir kadar air, uji laboratorium, dan pengemasan standar kontainer.",
            "storyEn": "We partner with 140+ growers across Maluku. Every shipment passes moisture sorting, lab checks, and export-grade packaging.",
            "category": "ekspor",
            "mode": "export_b2b",
            "bilingual": true,
            "location": { "city": "Ambon", "province": "Maluku", "address": "Kawasan Pelabuhan Yos Sudarso Blok C-4, Ambon", "mapsUrl": "https://maps.google.com/?q=Pelabuhan+Yos+Sudarso+Ambon" },
            "timezone": "WIT",
            "hours": [{ "days": "Senin - Jumat", "open": "08.30", "close": "17.30" }, { "days": "Sabtu", "open": "09.00", "close": "13.00" }],
            "whatsapp": "6281200000202",
            "email": "export@nusantaraspice.example",
            "instagram": "@nusantaraspice.demo",
            "badges": [{ "type": "nib", "number": "NIB 0220408811223" }, { "type": "iso", "number": "ISO 22000:2018-ID-8841" }, { "type": "halal", "number": "ID8111000029384" }],
            "payment": ["transfer"],
            "fulfillment": ["kirim", "ekspor"],
            "deliveryNote": "Melayani FOB Ambon / Surabaya dan CIF pelabuhan tujuan dengan dokumen lengkap.",
            "exportMeta": { "moqDefault": "500 kg (LCL)", "productionCapacity": "25 ton / bulan", "shippingPorts": "Ambon, Tanjung Perak", "leadTime": "14 - 21 hari kerja" }
        },
        "hero": {
            "headline": "Rempah utuh Maluku siap memenuhi standar ekspor global",
            "headlineEn": "Maluku whole spices ready for global export standards",
            "subheadline": "Pengadaan langsung dari petani dengan kontrol kadar air ketat, sertifikasi phytosanitary, dan respon penawaran cepat.",
            "subheadlineEn": "Direct farm sourcing with strict moisture control, phytosanitary certificates, and prompt quotation turnaround.",
            "ctaLabel": "Minta Penawaran Harga",
            "ctaLabelEn": "Request a Quotation",
            "imageUrl": "/images/showcase/spices-export.webp",
            "badgeText": "Pemasok B2B Terverifikasi",
            "badgeTextEn": "Verified B2B Supplier"
        },
        "highlights": [
            { "id": "ex-1", "title": "Kapasitas 25 Ton/Bulan", "titleEn": "25 MT Monthly Capacity", "description": "Gudang pengeringan menjaga stabilitas pasokan sepanjang tahun.", "descriptionEn": "Modern drying warehouses ensure steady stock year-round.", "icon": "warehouse" },
            { "id": "ex-2", "title": "Dokumen Ekspor Lengkap", "titleEn": "Full Export Docs", "description": "Certificate of Origin, Phytosanitary, COA kadar air, dan invoice komersial.", "descriptionEn": "COO, Phytosanitary, moisture COA, and commercial invoices.", "icon": "file-check" },
            { "id": "ex-3", "title": "Sampel Sebelum Kontainer", "titleEn": "Pre-Shipment Samples", "description": "Paket sampel 500g dikirim lewat kurir udara untuk uji mutu buyer.", "descriptionEn": "500g courier samples available before bulk booking.", "icon": "globe" }
        ],
        "products": [
            { "id": "sp-1", "name": "Pala Utuh ABCD (Nutmeg)", "nameEn": "Whole Nutmeg ABCD Grade", "price": 165000, "priceNote": "FOB / kg", "badge": "terlaris", "unit": "per kg", "moq": "500 kg", "hsCode": "0908.11.00", "category": "Nutmeg & Mace", "description": "Kadar air maksimal 10% dengan aroma minyak atsiri kuat standar ekspor.", "descriptionEn": "Moisture under 10% with high essential oil content.", "imageUrl": "/images/showcase/spices-export.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sp-2", "name": "Cengkeh Lalpari Kering", "nameEn": "Dried Lalpari Cloves", "price": 148000, "priceNote": "FOB / kg", "badge": "rekomendasi", "unit": "per kg", "moq": "500 kg", "hsCode": "0907.10.00", "category": "Cloves", "description": "Cengkeh cokelat kemerahan, tangkai bersih maksimal 2%.", "descriptionEn": "Hand-sorted reddish cloves, stems below 2%.", "imageUrl": "/images/showcase/spices-export.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sp-3", "name": "Bunga Pala (Mace) Merah", "nameEn": "Red Whole Mace", "price": 390000, "priceNote": "FOB / kg", "badge": "terbatas", "unit": "per kg", "moq": "250 kg", "hsCode": "0908.21.00", "category": "Nutmeg & Mace", "description": "Fuli pala utuh kering matahari sortir standar Eropa.", "descriptionEn": "Sun-dried whole red mace sorted for European import.", "imageUrl": "/images/showcase/spices-export.webp", "available": true, "featured": false, "hidden": false },
            { "id": "sp-4", "name": "Kayu Manis Stick KA", "nameEn": "Cassia Cinnamon Sticks KA", "price": 92000, "priceNote": "FOB / kg", "unit": "per kg", "moq": "1.000 kg", "hsCode": "0906.11.00", "category": "Cinnamon", "description": "Gulungan panjang 8-10 cm rapi tanpa jamur.", "descriptionEn": "Clean 8-10cm rolled sticks, mold-free for bulk.", "imageUrl": "/images/showcase/spices-export.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-sp1", "author": "Henrik Lindholm", "role": "Nordic Spice Co., Sweden", "quote": "Laporan kadar air jelas dan pengiriman tiba tepat jadwal tanpa kendala dokumen.", "quoteEn": "Clear moisture lab reports and smooth customs clearance on schedule." },
            { "id": "t-sp2", "author": "Tariq Al-Mansoor", "role": "Spice Importer, Dubai", "quote": "Respon cepat dan kualitas cengkeh sangat konsisten antar pengiriman.", "quoteEn": "Prompt replies and remarkably consistent clove grading across containers." }
        ],
        "faqs": [
            { "id": "f-sp1", "question": "Apakah bisa memesan sampel sebelum kontrak?", "questionEn": "Can we order evaluation samples first?", "answer": "Ya, sampel 500g dikirim lewat DHL/FedEx dalam 2 hari kerja.", "answerEn": "Yes, 500g samples ship within 2 business days via DHL/FedEx." },
            { "id": "f-sp2", "question": "Incoterms apa yang didukung?", "questionEn": "Which Incoterms do you support?", "answer": "Mendukung FOB Ambon/Surabaya dan CIF dengan T/T atau L/C.", "answerEn": "We support FOB Ambon/Surabaya and CIF with T/T or L/C." }
        ],
        "design": { "layoutId": "export", "paletteId": "navy-export", "fontPairing": "modern", "catalogStyle": "spotlight" },
        "meta": { "sources": { "name": "desain", "products": "desain", "badges": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn kue_sari_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Dapur Kue Sari",
            "tagline": "Kue basah tradisional Makassar segar setiap pagi untuk acara dan hantaran.",
            "taglineEn": "Freshly steamed traditional Makassar pastries made daily.",
            "story": "Kami memproduksi kue basah resep keluarga sejak 2016 tanpa pengawet. Setiap loyang dikukus subuh agar lembut untuk arisan, rapat kantor, dan hantaran.",
            "storyEn": "Preservative-free family recipes steamed every morning since 2016.",
            "category": "kue",
            "mode": "umkm_catalog",
            "bilingual": false,
            "location": { "city": "Makassar", "province": "Sulawesi Selatan", "address": "Jl. Sungai Saddang Baru No. 42, Makassar", "mapsUrl": "https://maps.google.com/?q=Panakkukang+Makassar" },
            "timezone": "WITA",
            "hours": [{ "days": "Setiap hari", "open": "06.30", "close": "17.00" }],
            "whatsapp": "6281200000203",
            "instagram": "@dapurkuesari.demo",
            "badges": [{ "type": "halal", "number": "ID7311000051829" }],
            "payment": ["tunai", "transfer", "qris"],
            "fulfillment": ["ambil", "antar", "cod"],
            "deliveryNote": "Pesan H-1 untuk kotak acara di atas 30 pax."
        },
        "hero": {
            "headline": "Kue basah hangat untuk setiap momen kebersamaan",
            "headlineEn": "Warm traditional pastries for every gathering",
            "subheadline": "Barongko, putu cangkir, dan lapis pandan dibuat segar tiap subuh. Pesan rapi langsung lewat WhatsApp.",
            "subheadlineEn": "Traditional steamed pastries made fresh every morning.",
            "ctaLabel": "Pesan Kue Hari Ini",
            "ctaLabelEn": "Order Today",
            "imageUrl": "/images/showcase/kue-basah.webp",
            "badgeText": "Buka Sejak 06.30 WITA",
            "badgeTextEn": "Open From 06:30 WITA"
        },
        "highlights": [
            { "id": "ks-1", "title": "Kukus Segar Tiap Subuh", "titleEn": "Steamed Daily", "description": "Semua kue dibuat di hari pengiriman tanpa pengawet.", "descriptionEn": "Baked fresh on delivery day.", "icon": "sparkles" },
            { "id": "ks-2", "title": "Paket Snack Box", "titleEn": "Event Boxes", "description": "Campur 3 hingga 5 varian kue lengkap dengan kotak rapi.", "descriptionEn": "Mix 3 to 5 pastry choices neatly boxed.", "icon": "gift" },
            { "id": "ks-3", "title": "Antar Dalam Kota", "titleEn": "City Delivery", "description": "Kurir toko mengantar pagi area Makassar.", "descriptionEn": "Morning delivery across Makassar.", "icon": "truck" }
        ],
        "products": [
            { "id": "ks-p1", "name": "Barongko Pisang Raja (isi 5)", "nameEn": "Barongko Banana Custard (5 pcs)", "price": 25000, "badge": "terlaris", "unit": "per mika", "category": "Kue Tradisional", "description": "Pisang raja matang dengan santan kental dan daun pisang wangi.", "descriptionEn": "Ripe banana custard steamed in banana leaves.", "imageUrl": "/images/showcase/kue-basah.webp", "available": true, "featured": true, "hidden": false },
            { "id": "ks-p2", "name": "Putu Cangkir Gula Aren (isi 10)", "nameEn": "Putu Cangkir (10 pcs)", "price": 20000, "originalPrice": 25000, "badge": "diskon", "unit": "per kotak", "category": "Kue Tradisional", "description": "Lembut beraroma kelapa parut muda dan gula aren asli.", "descriptionEn": "Steamed rice cakes with coconut and palm sugar.", "imageUrl": "/images/showcase/bakery-product.webp", "available": true, "featured": true, "hidden": false },
            { "id": "ks-p3", "name": "Lapis Pandan Suji", "nameEn": "Pandan Layer Cake", "price": 38000, "badge": "baru", "unit": "per kotak", "category": "Loyang & Hantaran", "description": "Kenyal dari sari pandan suji alami tanpa pewarna buatan.", "descriptionEn": "Natural pandan layered cake.", "imageUrl": "/images/showcase/bakery-product.webp", "available": true, "featured": false, "hidden": false },
            { "id": "ks-p4", "name": "Snack Box Rapat (isi 4)", "nameEn": "Meeting Snack Box (4 pcs)", "price": 18000, "priceNote": "Min 20 box", "unit": "per box", "category": "Paket Acara", "description": "Kombinasi barongko, jalangkote, lapis pandan, dan air mineral.", "descriptionEn": "Four-piece event snack assortment.", "imageUrl": "/images/showcase/kue-basah.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-ks1", "author": "Ibu Rahmawati", "role": "Panitia Arisan, Makassar", "quote": "Pesan 60 snack box untuk acara pagi, datang tepat jam 7 masih hangat.", "quoteEn": "Arrived warm and right on time for our morning event." }
        ],
        "faqs": [
            { "id": "f-ks1", "question": "Minimal berapa hari sebelum acara harus pesan?", "questionEn": "How far ahead should I book?", "answer": "Pesanan harian bisa hari yang sama; di atas 30 box sebaiknya H-1.", "answerEn": "Please order 1 day ahead for 30+ boxes." }
        ],
        "design": { "layoutId": "culinary", "paletteId": "warm-terracotta", "fontPairing": "warm", "catalogStyle": "menu" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn warung_uniros_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Rumah Makan Uni Ros",
            "tagline": "Masakan Minang rumahan dengan bumbu rempah giling segar di Padang Barat.",
            "story": "Uni Ros memasak langsung rendang daging, gulai ayam, dan dendeng balado setiap pagi menggunakan santan peras murni.",
            "category": "kuliner",
            "mode": "umkm_catalog",
            "location": { "city": "Padang", "province": "Sumatera Barat", "address": "Jl. Veteran No. 67, Padang Barat" },
            "timezone": "WIB",
            "hours": [{ "days": "Setiap hari", "open": "09.00", "close": "21.00" }],
            "whatsapp": "6281200000204",
            "payment": ["tunai", "transfer", "qris"],
            "fulfillment": ["ambil", "antar"],
            "deliveryNote": "Pesan antar area Padang Barat dan Padang Utara."
        },
        "hero": {
            "headline": "Masakan Minang autentik siap santap setiap hari",
            "subheadline": "Rendang daging empuk, dendeng balado, dan paket nasi kotak kantor lengkap dengan sambal ijo.",
            "ctaLabel": "Pilih Menu Makan",
            "imageUrl": "/images/showcase/padang-culinary.webp",
            "badgeText": "Bumbu Giling Segar"
        },
        "highlights": [
            { "id": "wr-1", "title": "Masak Tiap Pagi", "description": "Selalu dimasak segar sejak pukul 06.00.", "icon": "flame" },
            { "id": "wr-2", "title": "Paket Nasi Kotak", "description": "Melayani pesanan rapat mulai 10 kotak.", "icon": "package" },
            { "id": "wr-3", "title": "Pesan Langsung WA", "description": "Rincian lauk dan total harga langsung tercatat rapi.", "icon": "message-circle" }
        ],
        "products": [
            { "id": "wr-p1", "name": "Nasi Rendang Daging", "price": 35000, "badge": "terlaris", "unit": "per porsi", "category": "Paket Nasi", "description": "Rendang sapi empuk, sayur nangka, sambal ijo, dan nasi hangat.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": true, "hidden": false },
            { "id": "wr-p2", "name": "Gulai Ayam Kampung", "price": 28000, "badge": "rekomendasi", "unit": "per porsi", "category": "Lauk Utama", "description": "Kuah gulai kuning gurih kaya serai dan lengkuas.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": true, "hidden": false },
            { "id": "wr-p3", "name": "Dendeng Balado Merah", "price": 32000, "originalPrice": 38000, "badge": "diskon", "unit": "per porsi", "category": "Lauk Utama", "description": "Sapi tipis goreng renyah dengan balado cabai merah.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": false, "hidden": false },
            { "id": "wr-p4", "name": "Teh Talua Hangat", "price": 12000, "unit": "per gelas", "category": "Minuman", "description": "Minuman khas Sumatera Barat dengan jeruk nipis.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [{ "id": "t-wr1", "author": "Fajar Hidayat", "role": "Karyawan, Padang", "quote": "Sangat praktis buat pesan makan siang tim kantor.", "quoteEn": "Super convenient for team lunches." }],
        "faqs": [{ "id": "f-wr1", "question": "Apakah tersedia paket kotak kantor?", "questionEn": "Lunch box packages?", "answer": "Ya, mulai dari 10 porsi dengan harga khusus.", "answerEn": "Yes, starting from 10 portions." }],
        "design": { "layoutId": "culinary", "paletteId": "warm-terracotta", "fontPairing": "editorial", "catalogStyle": "menu" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn tenun_timor_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Tenun Timor Karya",
            "tagline": "Kain tenun ikat buatan tangan perajin Kupang dengan pewarna alam.",
            "taglineEn": "Handwoven ikat textiles crafted by Kupang artisans using botanical dyes.",
            "story": "Kami bekerja bersama kelompok tenun di Kupang untuk melestarikan teknik ikat tradisional untuk busana modern dan interior.",
            "storyEn": "Working with weaving collectives in Kupang to sustain natural-dyed ikat artistry.",
            "category": "kerajinan",
            "mode": "umkm_catalog",
            "bilingual": true,
            "location": { "city": "Kupang", "province": "Nusa Tenggara Timur", "address": "Jl. El Tari No. 25, Oebobo, Kupang" },
            "timezone": "WITA",
            "hours": [{ "days": "Senin - Sabtu", "open": "09.00", "close": "18.00" }],
            "whatsapp": "6281200000205",
            "badges": [{ "type": "nib", "number": "NIB 0220307711902" }],
            "payment": ["transfer", "qris"],
            "fulfillment": ["ambil", "kirim", "ekspor"],
            "deliveryNote": "Pengiriman berasuransi ke seluruh Indonesia dan mancanegara."
        },
        "hero": {
            "headline": "Wastra tenun tangan dengan warna alam Nusantara",
            "headlineEn": "Handwoven Indonesian ikat dyed with botanical tones",
            "subheadline": "Setiap lembar ditenun selama 2 hingga 4 minggu oleh perajin Kupang.",
            "subheadlineEn": "Each piece is handwoven over 2 to 4 weeks by Kupang artisans.",
            "ctaLabel": "Jelajahi Koleksi",
            "ctaLabelEn": "View Collection",
            "imageUrl": "/images/showcase/tenun-craft.webp",
            "badgeText": "Pewarna Alam",
            "badgeTextEn": "Natural Dyes"
        },
        "highlights": [
            { "id": "tt-1", "title": "100% Tenun Tangan", "titleEn": "100% Handloom", "description": "Ditenun tanpa mesin di atas alat tenun kayu tradisional.", "descriptionEn": "Woven purely on manual looms.", "icon": "sparkles" },
            { "id": "tt-2", "title": "Pewarna Akar & Daun", "titleEn": "Botanical Pigments", "description": "Terakota dari mengkudu, biru dari tarum indigo.", "descriptionEn": "Morinda root and indigo leaf dyes.", "icon": "leaf" },
            { "id": "tt-3", "title": "Kemasan Hadiah", "titleEn": "Gift Ready", "description": "Dilengkapi kotak dan kartu cerita asal kain.", "descriptionEn": "Packaged with origin card.", "icon": "gift" }
        ],
        "products": [
            { "id": "tt-p1", "name": "Selendang Ikat Indigo", "nameEn": "Indigo Ikat Scarf", "price": 325000, "badge": "terlaris", "unit": "per lembar", "category": "Selendang", "description": "Katun lembut ukuran 200 x 35 cm.", "descriptionEn": "Soft 200 x 35 cm cotton scarf.", "imageUrl": "/images/showcase/tenun-craft.webp", "available": true, "featured": true, "hidden": false },
            { "id": "tt-p2", "name": "Kain Tenun Terakota", "nameEn": "Terracotta Woven Cloth", "price": 890000, "badge": "terbatas", "unit": "per lembar", "category": "Kain Panjang", "description": "Ukuran 240 x 110 cm cocok untuk busana maupun interior.", "descriptionEn": "240 x 110 cm full-length cloth.", "imageUrl": "/images/showcase/tenun-craft.webp", "available": true, "featured": true, "hidden": false },
            { "id": "tt-p3", "name": "Set Runner Rotan", "nameEn": "Woven Table Runner Set", "price": 460000, "unit": "per set", "category": "Dekorasi", "description": "Pelengkap meja makan bernuansa hangat.", "descriptionEn": "Warm artisan table runner set.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": false, "hidden": false },
            { "id": "tt-p4", "name": "Tas Anyaman Lontar NTT", "nameEn": "Lontar Woven Tote Bag", "price": 245000, "originalPrice": 295000, "badge": "diskon", "unit": "per tas", "category": "Aksesori", "description": "Anyaman serat lontar rapi dengan tali kulit sintetis kuat.", "descriptionEn": "Handwoven palm leaf bag with sturdy strap.", "imageUrl": "/images/showcase/tenun-craft.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [{ "id": "t-tt1", "author": "Maya Setyaningrum", "role": "Desainer Interior, Bali", "quote": "Warna alaminya sangat tenang dan serasi dengan interior jati.", "quoteEn": "Natural pigments pair effortlessly with teak interiors." }],
        "faqs": [{ "id": "f-tt1", "question": "Cara merawat kain tenun warna alam?", "questionEn": "Care instructions?", "answer": "Bilas lembut dengan air dingin lalu jemur di tempat teduh.", "answerEn": "Hand-wash gently in cool water and shade-dry." }],
        "design": { "layoutId": "artisan", "paletteId": "espresso-gold", "fontPairing": "editorial", "catalogStyle": "carousel" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn kilau_shoe_care_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Kilau Shoe Care",
            "tagline": "Perawatan sepatu kulit, suede, dan sneakers profesional di Semarang.",
            "story": "Kami membersihkan sepatu satu per satu dengan sabun ramah bahan dan sikat bulu kuda lembut.",
            "category": "jasa",
            "mode": "service_local",
            "location": { "city": "Semarang", "province": "Jawa Tengah", "address": "Jl. Tirto Agung No. 14, Tembalang, Semarang" },
            "timezone": "WIB",
            "hours": [{ "days": "Selasa - Minggu", "open": "10.00", "close": "20.00" }],
            "whatsapp": "6281200000206",
            "payment": ["tunai", "transfer", "qris"],
            "fulfillment": ["ambil", "antar"],
            "deliveryNote": "Gratis antar jemput minimal 2 pasang radius 5 km."
        },
        "hero": {
            "headline": "Sepatu kesayangan kembali bersih seperti baru",
            "subheadline": "Cuci mendalam, hilangkan noda kuning midsole, hingga perawatan kulit dan suede transparan.",
            "ctaLabel": "Lihat Daftar Layanan",
            "imageUrl": "/images/showcase/shoe-care.webp",
            "badgeText": "Jemput Antar Semarang"
        },
        "highlights": [
            { "id": "sc-1", "title": "Sabun Aman Bahan", "description": "Formula khusus untuk kanvas, knit, suede, dan kulit.", "icon": "shield-check" },
            { "id": "sc-2", "title": "Estimasi Jelas", "description": "Layanan reguler 3 hari kerja atau kilat 24 jam.", "icon": "clock" },
            { "id": "sc-3", "title": "Antar Jemput", "description": "Jadwalkan penjemputan langsung lewat WhatsApp.", "icon": "truck" }
        ],
        "products": [
            { "id": "sc-p1", "name": "Deep Clean Reguler", "price": 45000, "priceNote": "3 hari kerja", "badge": "terlaris", "unit": "per pasang", "category": "Cuci Sepatu", "description": "Pembersihan menyeluruh upper, midsole, outsole, dan tali.", "imageUrl": "/images/showcase/shoe-care.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sc-p2", "name": "Fast Clean 24 Jam", "price": 65000, "priceNote": "Selesai esok", "badge": "rekomendasi", "unit": "per pasang", "category": "Cuci Sepatu", "description": "Pilihan cepat untuk sneakers yang segera dipakai.", "imageUrl": "/images/showcase/shoe-care.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sc-p3", "name": "Unyellowing Midsole", "price": 75000, "originalPrice": 95000, "priceNote": "4 hari kerja", "badge": "diskon", "unit": "per pasang", "category": "Restorasi", "description": "Menyamarkan noda kekuningan pada sol putih.", "imageUrl": "/images/showcase/shoe-care.webp", "available": true, "featured": false, "hidden": false },
            { "id": "sc-p4", "name": "Recolour & Perawatan Suede", "price": 125000, "priceNote": "5 hari kerja", "unit": "per pasang", "category": "Restorasi", "description": "Mengembalikan warna pudar dan kelembutan tekstur sepatu suede.", "imageUrl": "/images/showcase/shoe-care.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [{ "id": "t-sc1", "author": "Dimas Aditya", "role": "Mahasiswa, Tembalang", "quote": "Sneakers putih yang kusam jadi kinclong lagi dengan harga ramah.", "quoteEn": "My white sneakers look brand new." }],
        "faqs": [{ "id": "f-sc1", "question": "Apakah aman untuk sepatu suede?", "questionEn": "Safe for suede?", "answer": "Aman, kami memakai teknik dry-brush dan sabun khusus suede.", "answerEn": "Yes, specialized dry brushing and suede care." }],
        "design": { "layoutId": "service", "paletteId": "cobalt-clean", "fontPairing": "modern", "catalogStyle": "list" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn jepara_rattan_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Jepara Rattan Living",
            "tagline": "Furnitur rotan alami dan dekorasi anyaman tangan untuk hunian, kafe, dan ekspor.",
            "taglineEn": "Handcrafted natural rattan furniture for homes, cafes, and global buyers.",
            "story": "Diproduksi oleh perajin Jepara dan Cirebon dengan proses pengovenan anti-jamur standar ekspor.",
            "storyEn": "Crafted by Jepara artisans, kiln-dried and treated for lasting durability.",
            "category": "fashion",
            "mode": "export_b2b",
            "bilingual": true,
            "location": { "city": "Jepara", "province": "Jawa Tengah", "address": "Jl. Raya Tahunan KM 4, Jepara" },
            "timezone": "WIB",
            "hours": [{ "days": "Senin - Sabtu", "open": "08.00", "close": "17.00" }],
            "whatsapp": "6281200000207",
            "email": "sales@jepararattan.example",
            "badges": [{ "type": "nib", "number": "NIB 0220601144558" }],
            "payment": ["transfer"],
            "fulfillment": ["kirim", "ekspor"],
            "deliveryNote": "Kargo Jawa-Bali dan pengiriman kontainer FOB Semarang.",
            "exportMeta": { "moqDefault": "20 pcs / model", "productionCapacity": "400 pcs / bulan", "shippingPorts": "Tanjung Emas, Semarang", "leadTime": "21 - 35 hari kerja" }
        },
        "hero": {
            "headline": "Keindahan anyaman rotan untuk ruang masa kini",
            "headlineEn": "Natural rattan artistry for contemporary spaces",
            "subheadline": "Koleksi kursi santai dan keranjang penyimpanan siap untuk proyek kafe, vila, dan ekspor.",
            "subheadlineEn": "Lounge chairs and woven storage crafted for hospitality and retail.",
            "ctaLabel": "Lihat Koleksi",
            "ctaLabelEn": "Explore Collection",
            "imageUrl": "/images/showcase/craft-export.webp",
            "badgeText": "Custom Proyek & Ekspor",
            "badgeTextEn": "Hospitality & Export"
        },
        "highlights": [
            { "id": "rt-1", "title": "Rotan Grade A", "titleEn": "Grade-A Rattan", "description": "Batang rotan matang dikeringkan standar ekspor.", "descriptionEn": "Kiln-dried mature rattan canes.", "icon": "leaf" },
            { "id": "rt-2", "title": "Custom Proyek", "titleEn": "Custom Sizing", "description": "Mendukung kebutuhan arsitek, hotel, dan vila.", "descriptionEn": "Built-to-order for interior studios.", "icon": "sparkles" },
            { "id": "rt-3", "title": "Packing Kayu Aman", "titleEn": "Export Crating", "description": "Dikemas rapi tahan getaran pengiriman jauh.", "descriptionEn": "Reinforced packing for sea freight.", "icon": "package" }
        ],
        "products": [
            { "id": "rt-p1", "name": "Kursi Santai Svara", "nameEn": "Svara Rattan Lounge Chair", "price": 1450000, "badge": "terlaris", "unit": "per unit", "moq": "1 unit (ekspor 20)", "hsCode": "9401.52.00", "category": "Kursi", "description": "Rangka rotan manau melengkung ergonomis finishing matte.", "descriptionEn": "Ergonomic bent-rattan frame with matte finish.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": true, "hidden": false },
            { "id": "rt-p2", "name": "Set Keranjang Pandan (3 pcs)", "nameEn": "Woven Pandan Basket Trio", "price": 385000, "originalPrice": 450000, "badge": "diskon", "unit": "per set", "moq": "10 set", "hsCode": "4602.19.00", "category": "Penyimpanan", "description": "Tiga ukuran keranjang penyimpanan anyaman pandan.", "descriptionEn": "Nested trio of handwoven pandan baskets.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": true, "hidden": false },
            { "id": "rt-p3", "name": "Lampu Gantung Anyaman Bali", "nameEn": "Bali Woven Pendant Lamp", "price": 490000, "badge": "rekomendasi", "unit": "per unit", "moq": "10 unit", "hsCode": "9405.19.00", "category": "Pencahayaan", "description": "Kap lampu anyaman bambu dan rotan dengan pencahayaan hangat.", "descriptionEn": "Warm ambient woven bamboo and rattan lamp shade.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": false, "hidden": false },
            { "id": "rt-p4", "name": "Cermin Dinding Rotan Matahari", "nameEn": "Sunburst Rattan Wall Mirror", "price": 620000, "unit": "per unit", "moq": "10 unit", "hsCode": "7009.92.00", "category": "Dekorasi", "description": "Diameter 70 cm dengan bingkai anyaman halus standar interior.", "descriptionEn": "70 cm handwoven rattan frame mirror for modern interiors.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [{ "id": "t-rt1", "author": "Ardiansyah Wijaya", "role": "Arsitek, Bandung", "quote": "Detail ikatan rotan sangat halus untuk proyek vila kami.", "quoteEn": "Crisp weaving details and reliable lead times." }],
        "faqs": [{ "id": "f-rt1", "question": "Apakah menerima desain khusus kafe?", "questionEn": "Custom designs available?", "answer": "Ya, kirim sketsa ukuran melalui formulir RFQ atau WhatsApp.", "answerEn": "Yes, share drawings via RFQ or WhatsApp." }],
        "design": { "layoutId": "boutique", "paletteId": "slate-modern", "fontPairing": "warm", "catalogStyle": "lookbook" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn senja_atelier_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Senja Atelier",
            "tagline": "Busana harian berpotongan tegas dengan bahan katun dan suede pilihan Bandung.",
            "taglineEn": "Architectural everyday wear crafted from heavyweight cotton and suede in Bandung.",
            "story": "Lahir di Bandung, Senja Atelier merancang koleksi outerwear dan celana berpotongan rileks dalam batch terbatas agar detail jahitan dan tekstur bahan selalu terjaga.",
            "storyEn": "Born in Bandung, Senja Atelier produces relaxed-fit outerwear and trousers in small seasonal batches with attentive tailoring.",
            "category": "fashion",
            "mode": "umkm_catalog",
            "bilingual": true,
            "location": { "city": "Bandung", "province": "Jawa Barat", "address": "Jl. Trunojoyo No. 29, Bandung Wetan", "mapsUrl": "https://maps.google.com/?q=Trunojoyo+Bandung" },
            "timezone": "WIB",
            "hours": [{ "days": "Setiap hari", "open": "10.00", "close": "21.00" }],
            "whatsapp": "6281200000208",
            "email": "studio@senjaatelier.example",
            "instagram": "@senjaatelier.demo",
            "badges": [{ "type": "nib", "number": "NIB 0220503399114" }],
            "payment": ["transfer", "qris"],
            "fulfillment": ["ambil", "kirim"],
            "deliveryNote": "Pengiriman seluruh Indonesia setiap hari kerja pukul 16.00 WIB."
        },
        "hero": {
            "headline": "Potongan bersih untuk gaya harian tanpa berlebihan",
            "headlineEn": "Clean silhouettes crafted for effortless everyday wear",
            "subheadline": "Jaket suede, quarter zip katun 380 gsm, dan celana potong lurus siap dipesan langsung lewat WhatsApp.",
            "subheadlineEn": "Suede work jackets, 380 gsm cotton quarter zips, and wide-leg trousers ready via WhatsApp.",
            "ctaLabel": "Jelajahi Koleksi",
            "ctaLabelEn": "Browse Collection",
            "imageUrl": "/images/showcase/fashion-jacket-brown.webp",
            "badgeText": "Koleksi Musim Ini",
            "badgeTextEn": "Signature Pieces"
        },
        "highlights": [
            { "id": "sa-1", "title": "Bahan Gramasi Tebal", "titleEn": "Heavyweight Fabric", "description": "Menggunakan katun fleece 380 gsm dan suede lembut tahan lama.", "descriptionEn": "380 gsm brushed fleece and structured suede.", "icon": "sparkles" },
            { "id": "sa-2", "title": "Batch Produksi Rapi", "titleEn": "Small Batch Craft", "description": "Setiap ukuran dicek ulang agar jatuh potongan konsisten.", "descriptionEn": "Each size graded and inspected cleanly.", "icon": "shield-check" },
            { "id": "sa-3", "title": "Pesan Ukuran via WA", "titleEn": "Direct Size Help", "description": "Konsultasi ukuran M, L, XL langsung sebelum pengiriman.", "descriptionEn": "Confirm measurements directly on WhatsApp.", "icon": "message-circle" }
        ],
        "products": [
            { "id": "sa-p1", "name": "Signature Quarter Zip Hitam", "nameEn": "Signature Quarter Zip", "price": 525000, "originalPrice": 625000, "badge": "diskon", "unit": "per pcs", "category": "Atasan", "description": "Fleece katun 380 gsm warna hitam pekat dengan ritsleting besi ringan.", "descriptionEn": "Heavyweight matte black cotton fleece quarter zip.", "imageUrl": "/images/showcase/fashion-quarterzip.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sa-p2", "name": "Celana Loose-Fit 12 oz Ecru", "nameEn": "Loose-Fit 12 oz Trousers", "price": 510000, "badge": "baru", "unit": "per pcs", "category": "Bawahan", "description": "Potongan lurus longgar dari denim katun 12 oz warna broken white.", "descriptionEn": "Relaxed straight-cut 12 oz ecru cotton denim trousers.", "imageUrl": "/images/showcase/fashion-trousers.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sa-p3", "name": "Jaket Suede Ash Charcoal", "nameEn": "Ash Charcoal Suede Jacket", "price": 660000, "badge": "terlaris", "unit": "per pcs", "category": "Outerwear", "description": "Potongan boxy berkerah klasik dengan furing halus dan dua saku samping.", "descriptionEn": "Boxy collared suede zip jacket in ash charcoal.", "imageUrl": "/images/showcase/fashion-jacket-charcoal.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sa-p4", "name": "Jaket Suede Tobacco Brown", "nameEn": "Tobacco Brown Suede Jacket", "price": 658000, "badge": "terbatas", "unit": "per pcs", "category": "Outerwear", "description": "Saku kargo depan dengan kerah bersih warna cokelat tembakau.", "descriptionEn": "Tobacco brown workwear suede jacket with front flap pockets.", "imageUrl": "/images/showcase/fashion-jacket-brown.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-sa1", "author": "Reza Mahendra", "role": "Desainer Grafis, Jakarta", "quote": "Potongan jaketnya pas dan bahannya jatuh rapi mirip label butik luar negeri.", "quoteEn": "Sharp boxy silhouette and weighty fabric finish." }
        ],
        "faqs": [
            { "id": "f-sa1", "question": "Apakah bisa tukar ukuran bila kurang pas?", "questionEn": "Can I exchange sizes?", "answer": "Bisa dalam 7 hari selama label dan kemasan masih rapi.", "answerEn": "Yes, within 7 days with original packaging intact." }
        ],
        "design": { "layoutId": "boutique", "paletteId": "slate-modern", "fontPairing": "editorial", "catalogStyle": "lookbook" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn aroma_nusantara_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Aroma Nusantara Lab",
            "tagline": "Peracikan parfum ekstrak botani dan lilin aromaterapi Nusantara dari Ubud, Bali.",
            "taglineEn": "Botanical extrait perfumes and hand-poured aromatherapy candles distilled in Ubud, Bali.",
            "story": "Berdiri di Ubud, Aroma Nusantara Lab memadukan minyak nilam Aceh, cendana Nusa Tenggara, dan kamboja Bali menjadi ekstrak parfum tahan lama dalam botol kaca daur ulang.",
            "storyEn": "Based in Ubud, Aroma Nusantara Lab composes Aceh patchouli, Timor sandalwood, and Balinese frangipani into small-batch botanical extraits.",
            "category": "kerajinan",
            "mode": "umkm_catalog",
            "bilingual": true,
            "location": { "city": "Ubud", "province": "Bali", "address": "Jl. Nyuh Bojog No. 14, Ubud, Gianyar", "mapsUrl": "https://maps.google.com/?q=Ubud+Gianyar+Bali" },
            "timezone": "WITA",
            "hours": [{ "days": "Setiap hari", "open": "10.00", "close": "20.00" }],
            "whatsapp": "6281200000209",
            "email": "atelier@aromanusantara.example",
            "instagram": "@aromanusantara.demo",
            "badges": [{ "type": "bpom", "number": "BPOM NA18250600412" }, { "type": "nib", "number": "NIB 0220701122334" }],
            "payment": ["transfer", "qris"],
            "fulfillment": ["ambil", "kirim", "ekspor"],
            "deliveryNote": "Pengiriman botol kaca memakai kotak kayu lapis pengaman ke seluruh Indonesia dan Asia Tenggara."
        },
        "hero": {
            "headline": "Wewangian botani dalam ruang tenang bernuansa galeri",
            "headlineEn": "Botanical scents sculpted in quiet gallery light",
            "subheadline": "Ekstrak parfum konsentrat tinggi, minyak esensial dingin, dan lilin kedelai dengan aroma hutan tropis Nusantara.",
            "subheadlineEn": "Extrait de parfum, cold-pressed botanical oils, and sculpted soy candles infused with Indonesian flora.",
            "ctaLabel": "Jelajahi Koleksi Aroma",
            "ctaLabelEn": "Explore Scents",
            "imageUrl": "/images/showcase/parfum-hero.webp",
            "badgeText": "Peracikan Edisi Batch Kecil",
            "badgeTextEn": "Small-Batch Perfumery"
        },
        "highlights": [
            { "id": "ar-1", "title": "Minyak Nilam & Cendana Asli", "titleEn": "Pure Indonesian Botanicals", "description": "Disuling dari panen petani binaan di Aceh, Sulawesi, dan NTT.", "descriptionEn": "Distilled with partner growers across Aceh and eastern islands.", "icon": "leaf" },
            { "id": "ar-2", "title": "Konsentrat Ekstrak 28%", "titleEn": "28% Extrait Concentration", "description": "Ketahanan aroma 8 hingga 12 jam di kulit untuk iklim tropis.", "descriptionEn": "Formulated for 8 to 12 hours of balanced projection.", "icon": "sparkles" },
            { "id": "ar-3", "title": "Botol Kaca Isi Ulang", "titleEn": "Refillable Apothecary Glass", "description": "Kemasan tebal amber dengan tutup kayu jati bubut tangan.", "descriptionEn": "Protective amber glass topped with turned teak caps.", "icon": "package" }
        ],
        "products": [
            { "id": "ar-p1", "name": "Hutan Hujan Extrait 50 ml", "nameEn": "Rainforest Botanical Extrait 50ml", "price": 465000, "badge": "terlaris", "unit": "per botol", "category": "Ekstrak Parfum", "description": "Perpaduan nilam basah, vetiver Jawa, dan lumut segar dalam botol kaca amber.", "descriptionEn": "Aceh patchouli, Javanese vetiver, and damp cedar moss in amber glass.", "imageUrl": "/images/showcase/parfum-hero.webp", "available": true, "featured": true, "hidden": false },
            { "id": "ar-p2", "name": "Seri Minyak Esensial Ubud", "nameEn": "Ubud Botanical Body Oil", "price": 295000, "originalPrice": 350000, "badge": "diskon", "unit": "per botol 30 ml", "category": "Minyak Botani", "description": "Minyak pipet murni bunga cempaka, kenanga, dan biji kelor untuk relaksasi.", "descriptionEn": "Calming pipette blend of champaca blossom, ylang-ylang, and moringa oil.", "imageUrl": "/images/showcase/parfum-botanical.webp", "available": true, "featured": true, "hidden": false },
            { "id": "ar-p3", "name": "Lilin Aroma Kayu Cendana", "nameEn": "Cendana Ceramic Candle", "price": 320000, "badge": "baru", "unit": "per toples 220 g", "category": "Lilin Aroma", "description": "Lilin nabati tuang tangan dalam wadah keramik matte dengan dua sumbu katun.", "descriptionEn": "Hand-poured soy wax infused with Timor sandalwood and clove leaf.", "imageUrl": "/images/showcase/parfum-candle.webp", "available": true, "featured": true, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-ar1", "author": "Nadia Kusuma", "role": "Kurator Butik, Seminyak", "quote": "Aroma Hutan Hujan langsung jadi produk terlaris di rak suvenir butik kami.", "quoteEn": "Hutan Hujan immediately became our top boutique bestseller." }
        ],
        "faqs": [
            { "id": "f-ar1", "question": "Apakah tersedia vial tester sebelum membeli ukuran penuh?", "questionEn": "Do you offer discovery vials?", "answer": "Ya, paket isi 3 vial 5 ml bisa dipesan langsung lewat WhatsApp.", "answerEn": "Yes, a 3x5ml discovery set can be ordered directly on WhatsApp." }
        ],
        "design": { "layoutId": "gallery", "paletteId": "noir-gallery", "fontPairing": "editorial", "catalogStyle": "atelier" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn karya_rasa_pantry_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Karya Rasa Pantry",
            "tagline": "Bumbu dapur modern, minyak cabai artisan, dan madu hutan panen segar Malang.",
            "taglineEn": "Modern Indonesian pantry staples crafted from single-origin chilies and wild forest honey.",
            "story": "Dari dapur produksi bersih di Malang, Karya Rasa Pantry mengolah cabai gunung, kemiri sangrai, dan madu hutan tanpa pengawet buatan agar masak harian lebih praktis dan kaya rasa.",
            "storyEn": "Prepared in Malang from highland chilies, cold-infused spices, and raw forest honey without synthetic preservatives.",
            "category": "kuliner",
            "mode": "umkm_catalog",
            "bilingual": true,
            "location": { "city": "Malang", "province": "Jawa Timur", "address": "Jl. Dieng Atas No. 8, Dau, Malang", "mapsUrl": "https://maps.google.com/?q=Dieng+Malang" },
            "timezone": "WIB",
            "hours": [{ "days": "Senin - Sabtu", "open": "08.00", "close": "17.00" }],
            "whatsapp": "6281200000210",
            "email": "dapur@karyarasapantry.example",
            "instagram": "@karyarasapantry.demo",
            "badges": [{ "type": "halal", "number": "Halal ID351100088120" }, { "type": "pirt", "number": "P-IRT 2093573010511-28" }],
            "payment": ["transfer", "qris"],
            "fulfillment": ["ambil", "antar", "kirim"],
            "deliveryNote": "Kemasan botol segel berlapis bubble wrap aman kirim antarkota setiap hari kerja."
        },
        "hero": {
            "headline": "Rasa dapur rumah yang selalu siap tuang setiap hari",
            "headlineEn": "Bright, cold-infused Indonesian flavors ready to pour",
            "subheadline": "Minyak cabai renyah, bumbu dasar masak, dan madu hutan murni dengan tanggal panen tercatat jelas di setiap botol.",
            "subheadlineEn": "Crisp chili oils, everyday cooking pastes, and raw forest honey stamped with each harvest date.",
            "ctaLabel": "Isi Dapur Sekarang",
            "ctaLabelEn": "Shop Pantry Staples",
            "imageUrl": "/images/showcase/pantry-hero.webp",
            "badgeText": "Panen & Olah Segar",
            "badgeTextEn": "Fresh Harvest Batch"
        },
        "highlights": [
            { "id": "kr-1", "title": "Tanpa Pewarna & Pengawet", "titleEn": "Zero Artificial Additives", "description": "Rasa kuat murni dari rempah sangrai lambat suhu terjaga.", "descriptionEn": "Bold aroma extracted gently through slow temperature infusion.", "icon": "leaf" },
            { "id": "kr-2", "title": "Label Tanggal Panen Jelas", "titleEn": "Stamped Harvest Dates", "description": "Setiap batch menyertakan bulan produksi untuk jaminan segar.", "descriptionEn": "Every bottle shows its small-batch production stamp.", "icon": "clock" },
            { "id": "kr-3", "title": "Paket Hemat Bundling Dapur", "titleEn": "Pantry Bundle Packs", "description": "Tersedia paket isi 3 botol untuk isi ulang rumah maupun hampers.", "descriptionEn": "Three-bottle value bundles for kitchens and gifting.", "icon": "package" }
        ],
        "products": [
            { "id": "kr-p1", "name": "Minyak Bawang & Cabai Asap", "nameEn": "Smoked Shallot & Chili Oil", "price": 68000, "badge": "terlaris", "unit": "per botol 250 ml", "category": "Minyak & Bumbu", "description": "Bawang merah Brebes goreng renyah direndam dalam minyak bunga matahari hangat.", "descriptionEn": "Crisp Brebes shallots infused in golden sunflower chili oil.", "imageUrl": "/images/showcase/pantry-hero.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kr-p2", "name": "Madu Hutan Randu Mentah", "nameEn": "Raw Wildflower Honey", "price": 115000, "badge": "terbatas", "unit": "per botol 350 g", "category": "Madu & Sirup", "description": "Madu murni tanpa pemanasan tinggi dari lebah hutan Jawa Timur.", "descriptionEn": "Unheated raw forest honey with floral citrus finish.", "imageUrl": "/images/showcase/pantry-honey.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kr-p3", "name": "Sambal Bawang Jeruk Nipis", "nameEn": "Crisp Lime & Garlic Chili", "price": 54000, "originalPrice": 65000, "badge": "diskon", "unit": "per toples 200 g", "category": "Sambal Nusantara", "description": "Sambal bawang gurih pedas dengan perasan kulit jeruk nipis segar.", "descriptionEn": "Savory garlic chili crisp lifted with fresh lime zest.", "imageUrl": "/images/showcase/pantry-sambal.webp", "available": true, "featured": true, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-kr1", "author": "Dewi Anggraini", "role": "Pelanggan Rutin, Surabaya", "quote": "Minyak cabainya bikin mie instan atau nasi telur di rumah langsung terasa restoran.", "quoteEn": "Turns a five-minute rice bowl into a comfort meal." }
        ],
        "faqs": [
            { "id": "f-kr1", "question": "Berapa lama masa simpan setelah segel dibuka?", "questionEn": "Shelf life after opening?", "answer": "Simpan di suhu ruang sejuk hingga 4 bulan dengan sendok bersih dan kering.", "answerEn": "Up to 4 months at room temperature using a dry clean spoon." }
        ],
        "design": { "layoutId": "pantry", "paletteId": "olive-pantry", "fontPairing": "modern", "catalogStyle": "hud" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

fn karsa_ceramics_spec() -> SiteSpec {
    spec_from_json(json!({
        "version": 2,
        "business": {
            "name": "Karsa Ceramics & Seduh",
            "tagline": "Gerabah seduh kopi porselen buatan tangan dari bengkel keramik Kasongan, Yogyakarta.",
            "taglineEn": "Hand-thrown stoneware pour-over drippers and tea vessels crafted in Yogyakarta.",
            "story": "Dibentuk di atas meja putar perajin Yogyakarta lalu dibakar pada suhu 1.240 derajat Celsius, setiap cangkir dan teko Karsa dirancang mempertahankan panas seduhan dengan bentuk tenang di genggaman.",
            "storyEn": "Wheel-thrown in Kasongan and high-fired at 1,240C, each Karsa ceramic piece balances thermal stability with understated craft.",
            "category": "kerajinan",
            "mode": "umkm_catalog",
            "bilingual": true,
            "location": { "city": "Yogyakarta", "province": "DI Yogyakarta", "address": "Jl. Kasongan Raya No. 42, Bantul, DIY", "mapsUrl": "https://maps.google.com/?q=Kasongan+Bantul+Yogyakarta" },
            "timezone": "WIB",
            "hours": [{ "days": "Selasa - Minggu", "open": "09.00", "close": "17.30" }],
            "whatsapp": "6281200000211",
            "email": "studio@karsaceramics.example",
            "instagram": "@karsaceramics.demo",
            "badges": [{ "type": "nib", "number": "NIB 0220408812093" }],
            "payment": ["transfer", "qris"],
            "fulfillment": ["ambil", "kirim", "ekspor"],
            "deliveryNote": "Pengiriman bergaransi pecah ganti baru dengan kotak kayu dan busa bentuk khusus."
        },
        "hero": {
            "headline": "Keramik seduh yang menghadirkan jeda di pagi hari",
            "headlineEn": "Quiet handmade ceramics crafted for your daily brew",
            "subheadline": "Dripper kopi V60 keramik, cangkir batu porselen glasir alami, dan set teko seduh langsung dari perajin Yogyakarta.",
            "subheadlineEn": "Stoneware pour-over drippers, mineral-glazed tasting cups, and teapots shaped by Yogyakarta potters.",
            "ctaLabel": "Lihat Seri Gerabah",
            "ctaLabelEn": "Browse Vessels",
            "imageUrl": "/images/showcase/ceramics-hero.webp",
            "badgeText": "Pembakaran Suhu Tinggi",
            "badgeTextEn": "Handcrafted in Jogja"
        },
        "highlights": [
            { "id": "kc-1", "title": "Tanah Liat Bebas Timbal", "titleEn": "Food-Safe Glazes", "description": "Menggunakan glasir abu mineral ramah pangan yang aman dicuci harian.", "descriptionEn": "Mineral ash glazes tested safe for hot beverages.", "icon": "shield-check" },
            { "id": "kc-2", "title": "Garansi Kirim Utuh", "titleEn": "Safe Transit Guarantee", "description": "Dikemas busa rapat; bila retak saat pengiriman langsung diganti gratis.", "descriptionEn": "Double-boxed packaging with instant breakage replacement.", "icon": "package" },
            { "id": "kc-3", "title": "Custom Logo Kafe", "titleEn": "Hospitality Engraving", "description": "Menerima cap bawah khusus untuk kedai kopi, restoran, dan suvenir acara.", "descriptionEn": "Custom maker stamps available for cafes and hospitality.", "icon": "sparkles" }
        ],
        "products": [
            { "id": "kc-p1", "name": "Dripper Karsa V60 Keramik", "nameEn": "Karsa Ceramic V60 Dripper", "price": 245000, "badge": "terlaris", "unit": "per pcs", "category": "Dripper & Teko", "description": "Alur rusuk dalam membantu ekstraksi seduh tuang merata untuk kapasitas 1 hingga 2 cangkir.", "descriptionEn": "Spiral interior ribs for clean pour-over extraction (1 to 2 cups).", "imageUrl": "/images/showcase/ceramics-hero.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kc-p2", "name": "Cangkir Latte Batu Berbintik", "nameEn": "Speckled Stoneware Mug 240ml", "price": 135000, "originalPrice": 160000, "badge": "diskon", "unit": "per pcs", "category": "Cangkir Keramik", "description": "Glasir satin putih krem dengan dasar tanah liat kasar yang nyaman digenggam.", "descriptionEn": "Cream satin glaze meeting raw speckled stoneware clay base.", "imageUrl": "/images/showcase/ceramics-mug.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kc-p3", "name": "Teko Kyusu & Dua Cangkir", "nameEn": "Kyusu Teapot & Tasting Pair", "price": 390000, "badge": "baru", "unit": "per set", "category": "Set Hadiah", "description": "Teko gagang samping saringan keramik lengkap dengan dua cangkir seduh teh.", "descriptionEn": "Side-handle teapot paired with two minimalist tasting cups.", "imageUrl": "/images/showcase/ceramics-teapot.webp", "available": true, "featured": true, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-kc1", "author": "Bagas Pradipta", "role": "Kepala Barista, Bandung", "quote": "Dripper-nya menyimpan panas dengan baik dan tampilannya bersih di bar seduh kami.", "quoteEn": "Holds thermal stability cleanly across back-to-back brews." }
        ],
        "faqs": [
            { "id": "f-kc1", "question": "Apakah aman masuk mesin pencuci piring?", "questionEn": "Is it dishwasher safe?", "answer": "Ya, seluruh produk Karsa tahan suhu mesin cuci piring dan aman untuk minuman panas.", "answerEn": "Yes, high-fired stoneware is safe for both hot brews and dishwashers." }
        ],
        "design": { "layoutId": "minimal", "paletteId": "kyoto-sand", "fontPairing": "modern", "catalogStyle": "atelier" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

pub fn starter_templates() -> Vec<StarterTemplate> {
    vec![
        StarterTemplate {
            id: "tpl-fashion".into(),
            name: "Fashion & Streetwear Lookbook".into(),
            category: "fashion".into(),
            mode: "umkm_catalog".into(),
            layout_id: "boutique".into(),
            palette_id: "slate-modern".into(),
            subtitle: "Untuk label pakaian, jaket, butik, dan aksesori lokal.".into(),
            description: "Katalog lookbook 2 kolom yang tetap rapi di layar ponsel, foto tegak bersih, dan pemesanan ukuran cepat via WhatsApp.".into(),
            best_for: "Brand pakaian, jaket, streetwear, butik".into(),
            preview_image: "/images/showcase/fashion-jacket-brown.webp".into(),
            features: vec!["Lookbook 2 kolom di HP".into(), "Foto studio tegak".into(), "Filter atasan & luaran".into(), "Pesan WhatsApp".into()],
            sample_slug: "senja-atelier".into(),
            spec: senja_atelier_spec(),
        },
        StarterTemplate {
            id: "tpl-parfum".into(),
            name: "Galeri Gelap Atelier & Parfum".into(),
            category: "kerajinan".into(),
            mode: "umkm_catalog".into(),
            layout_id: "gallery".into(),
            palette_id: "noir-gallery".into(),
            subtitle: "Untuk parfum lokal, skincare botani, perhiasan, dan lilin aroma.".into(),
            description: "Kanvas arsitektural gelap berkelas galeri seni dengan bingkai foto produk berjarak lega dan tombol WhatsApp kontras tinggi.".into(),
            best_for: "Parfum ekstrak, skincare alami, perhiasan, galeri".into(),
            preview_image: "/images/showcase/parfum-hero.webp".into(),
            features: vec!["Kanvas gelap premium".into(), "Kartu foto studio".into(), "Dwibahasa ID/EN".into(), "Pesan WhatsApp".into()],
            sample_slug: "aroma-nusantara".into(),
            spec: aroma_nusantara_spec(),
        },
        StarterTemplate {
            id: "tpl-pantry".into(),
            name: "Pantry Kemasan & Bumbu".into(),
            category: "kuliner".into(),
            mode: "umkm_catalog".into(),
            layout_id: "pantry".into(),
            palette_id: "olive-pantry".into(),
            subtitle: "Untuk bumbu siap saji, sambal botolan, madu, dan snack kemasan.".into(),
            description: "Bernuansa krem hangat yang cerah dengan lencana kategori serta harga langsung menempel di atas foto kemasan produk.".into(),
            best_for: "Sambal botolan, madu, saus, produk pantry".into(),
            preview_image: "/images/showcase/pantry-hero.webp".into(),
            features: vec!["Tag kategori & harga HUD".into(), "Foto penuh berenergi".into(), "Keranjang WhatsApp".into(), "Label Halal/P-IRT".into()],
            sample_slug: "karya-rasa-pantry".into(),
            spec: karya_rasa_pantry_spec(),
        },
        StarterTemplate {
            id: "tpl-keramik".into(),
            name: "Minimalis Kyoto & Keramik".into(),
            category: "kerajinan".into(),
            mode: "umkm_catalog".into(),
            layout_id: "minimal".into(),
            palette_id: "kyoto-sand".into(),
            subtitle: "Untuk keramik, matcha, teh artisan, dan perlengkapan seduh.".into(),
            description: "Kartu judul buram halus bergaya jendela shoji di atas foto utama, diikuti garis batas tipis 1px yang tenang di mata.".into(),
            best_for: "Keramik, studio teh, matcha, perlengkapan seduh".into(),
            preview_image: "/images/showcase/ceramics-hero.webp".into(),
            features: vec!["Panel shoji transparan".into(), "Garis arsitektural tipis".into(), "Bingkai studio putih".into(), "Pesan WhatsApp".into()],
            sample_slug: "karsa-ceramics".into(),
            spec: karsa_ceramics_spec(),
        },
        StarterTemplate {
            id: "tpl-kopi".into(),
            name: "Kopi & Roastery Editorial".into(),
            category: "kopi".into(),
            mode: "umkm_catalog".into(),
            layout_id: "editorial".into(),
            palette_id: "forest-craft".into(),
            subtitle: "Untuk kopi lokal, teh, minuman, dan brand artisan.".into(),
            description: "Tata letak lapang yang menonjolkan foto produk, cerita asal bahan, dan pesan WhatsApp otomatis.".into(),
            best_for: "Roastery, minuman kemasan, brand lokal".into(),
            preview_image: "/images/showcase/coffee-roastery.webp".into(),
            features: vec!["Katalog berfilter".into(), "Cerita asal bahan".into(), "Pesan WhatsApp".into(), "Dwibahasa ID/EN".into()],
            sample_slug: "kopi-gayo-nusantara".into(),
            spec: kopi_gayo_spec(),
        },
        StarterTemplate {
            id: "tpl-ekspor".into(),
            name: "Ekspor & Profil B2B".into(),
            category: "ekspor".into(),
            mode: "export_b2b".into(),
            layout_id: "export".into(),
            palette_id: "navy-export".into(),
            subtitle: "Untuk eksportir, distributor grosir, dan produsen.".into(),
            description: "Meyakinkan buyer luar negeri dengan ringkasan kapasitas, kode HS, MOQ, legalitas, dan formulir RFQ.".into(),
            best_for: "Rempah, komoditas, manufaktur, grosir".into(),
            preview_image: "/images/showcase/spices-export.webp".into(),
            features: vec!["MOQ & kode HS".into(), "Formulir RFQ".into(), "Dwibahasa ID/EN".into(), "Lencana legalitas".into()],
            sample_slug: "rempah-maluku-jaya".into(),
            spec: rempah_ekspor_spec(),
        },
        StarterTemplate {
            id: "tpl-kuliner".into(),
            name: "Kuliner & Kue Hangat".into(),
            category: "kuliner".into(),
            mode: "umkm_catalog".into(),
            layout_id: "culinary".into(),
            palette_id: "warm-terracotta".into(),
            subtitle: "Untuk rumah makan, kue basah, katering, dan bakery.".into(),
            description: "Foto hangat menggugah selera, status buka otomatis WIB/WITA/WIT, dan keranjang menu WhatsApp.".into(),
            best_for: "Warung makan, bakery, kue basah, katering".into(),
            preview_image: "/images/showcase/padang-culinary.webp".into(),
            features: vec!["Status buka otomatis".into(), "Keranjang menu".into(), "Kartu QR meja A6".into(), "Halal terverifikasi".into()],
            sample_slug: "warung-minang-uniros".into(),
            spec: warung_uniros_spec(),
        },
        StarterTemplate {
            id: "tpl-artisan".into(),
            name: "Kriya & Tenun Nusantara".into(),
            category: "kerajinan".into(),
            mode: "umkm_catalog".into(),
            layout_id: "artisan".into(),
            palette_id: "espresso-gold".into(),
            subtitle: "Untuk kerajinan tangan, tenun, batik, dan produk budaya.".into(),
            description: "Menonjolkan proses pembuatan, keaslian perajin, dan galeri visual bernuansa hangat.".into(),
            best_for: "Tenun, batik, keramik, suvenir".into(),
            preview_image: "/images/showcase/tenun-craft.webp".into(),
            features: vec!["Bingkai galeri".into(), "Narasi perajin".into(), "Opsi ekspor".into(), "Ulasan pembeli".into()],
            sample_slug: "tenun-timor-karya".into(),
            spec: tenun_timor_spec(),
        },
        StarterTemplate {
            id: "tpl-jasa".into(),
            name: "Studio Jasa & Layanan".into(),
            category: "jasa".into(),
            mode: "service_local".into(),
            layout_id: "service".into(),
            palette_id: "cobalt-clean".into(),
            subtitle: "Untuk laundry, cuci sepatu, bengkel, klinik, dan studio.".into(),
            description: "Paket layanan jelas dengan durasi pengerjaan transparan dan pemesanan jadwal via WhatsApp.".into(),
            best_for: "Laundry, cuci sepatu, salon, bengkel".into(),
            preview_image: "/images/showcase/shoe-care.webp".into(),
            features: vec!["Paket jasa jelas".into(), "Info antar-jemput".into(), "FAQ transparan".into(), "Kontak cepat".into()],
            sample_slug: "kilau-shoe-care".into(),
            spec: kilau_shoe_care_spec(),
        },
        StarterTemplate {
            id: "tpl-butik".into(),
            name: "Lookbook Furnitur & Butik".into(),
            category: "fashion".into(),
            mode: "export_b2b".into(),
            layout_id: "boutique".into(),
            palette_id: "slate-modern".into(),
            subtitle: "Untuk furnitur, dekorasi rumah, dan merek fashion modern.".into(),
            description: "Minimalis lapang bergaya majalah dengan foto besar dan formulir permintaan proyek.".into(),
            best_for: "Furnitur rotan, interior, fashion lokal".into(),
            preview_image: "/images/showcase/craft-export.webp".into(),
            features: vec!["Header lookbook".into(), "Katalog minimalis".into(), "Permintaan proyek".into(), "Responsif HP".into()],
            sample_slug: "jepara-rattan-living".into(),
            spec: jepara_rattan_spec(),
        },
    ]
}

pub fn demo_site_seeds() -> Vec<DemoSiteSeed> {
    vec![
        DemoSiteSeed { slug: "senja-atelier", owner_email: None, template_id: "tpl-fashion", views: 465, wa_clicks: 61, spec: senja_atelier_spec() },
        DemoSiteSeed { slug: "aroma-nusantara", owner_email: None, template_id: "tpl-parfum", views: 388, wa_clicks: 52, spec: aroma_nusantara_spec() },
        DemoSiteSeed { slug: "karya-rasa-pantry", owner_email: None, template_id: "tpl-pantry", views: 412, wa_clicks: 79, spec: karya_rasa_pantry_spec() },
        DemoSiteSeed { slug: "karsa-ceramics", owner_email: None, template_id: "tpl-keramik", views: 356, wa_clicks: 44, spec: karsa_ceramics_spec() },
        DemoSiteSeed { slug: "kopi-gayo-nusantara", owner_email: Some("demo@lokaweb.id"), template_id: "tpl-kopi", views: 342, wa_clicks: 48, spec: kopi_gayo_spec() },
        DemoSiteSeed { slug: "rempah-maluku-jaya", owner_email: Some("demo@lokaweb.id"), template_id: "tpl-ekspor", views: 289, wa_clicks: 31, spec: rempah_ekspor_spec() },
        DemoSiteSeed { slug: "dapur-kue-sari", owner_email: None, template_id: "tpl-kuliner", views: 418, wa_clicks: 72, spec: kue_sari_spec() },
        DemoSiteSeed { slug: "warung-minang-uniros", owner_email: None, template_id: "tpl-kuliner", views: 512, wa_clicks: 94, spec: warung_uniros_spec() },
        DemoSiteSeed { slug: "tenun-timor-karya", owner_email: None, template_id: "tpl-artisan", views: 215, wa_clicks: 24, spec: tenun_timor_spec() },
        DemoSiteSeed { slug: "kilau-shoe-care", owner_email: None, template_id: "tpl-jasa", views: 304, wa_clicks: 63, spec: kilau_shoe_care_spec() },
        DemoSiteSeed { slug: "jepara-rattan-living", owner_email: None, template_id: "tpl-butik", views: 196, wa_clicks: 19, spec: jepara_rattan_spec() },
    ]
}
