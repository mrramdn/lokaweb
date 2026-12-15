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
        "fashion" => "/images/showcase/craft-export.webp",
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
            { "id": "kg-1", "name": "Gayo Natural 200g", "nameEn": "Gayo Natural 200g", "price": 78000, "unit": "per pouch", "category": "Single Origin", "description": "Profil sangrai light-medium dengan aroma nangka matang dan cokelat susu.", "descriptionEn": "Light-medium roast with ripe jackfruit and milk chocolate notes.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kg-2", "name": "Gayo Wine Process 200g", "nameEn": "Gayo Wine Process 200g", "price": 95000, "unit": "per pouch", "category": "Single Origin", "description": "Fermentasi terkontrol dengan aroma anggur merah dan karamel hangat.", "descriptionEn": "Controlled fermentation with red grape aroma and caramel finish.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": true, "hidden": false },
            { "id": "kg-3", "name": "House Blend Espresso 1kg", "nameEn": "Espresso House Blend 1kg", "price": 215000, "priceNote": "Harga kedai", "unit": "per kg", "category": "Untuk Kedai", "description": "Perpaduan 70% arabika Gayo dan 30% robusta untuk espresso berbody tebal.", "descriptionEn": "70% Gayo Arabica and 30% Robusta for rich espresso crema.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": false, "hidden": false },
            { "id": "kg-4", "name": "Gayo Honey 250g", "nameEn": "Gayo Honey 250g", "price": 82000, "unit": "per pouch", "category": "Single Origin", "description": "Rasa seimbang madu hutan, jeruk keprok ringan, dan akhir rasa kacang.", "descriptionEn": "Balanced wild honey, citrus notes, and roasted almond finish.", "imageUrl": "/images/showcase/coffee-roastery.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-1", "author": "Bima Pratama", "role": "Kedai Ruang Seduh, Medan", "quote": "Konsistensi sangrai dan pengiriman tepat waktu membuat kami rutin memesan tiap dua minggu.", "quoteEn": "Consistent roasting and reliable dispatch keep us reordering biweekly." },
            { "id": "t-2", "author": "Nadia Kusuma", "role": "Pelanggan Rumahan, Jakarta", "quote": "Gayo Natural-nya wangi sekali untuk V60. Pesan lewat WhatsApp sangat praktis.", "quoteEn": "Amazing aroma on V60 pour-over and effortless WhatsApp ordering." }
        ],
        "faqs": [
            { "id": "f-1", "question": "Apakah biji kopi bisa digiling sesuai alat seduh?", "questionEn": "Can you grind beans for my brewing method?", "answer": "Bisa. Tulis pilihan gilingan kasar, sedang, atau halus di catatan pesanan WhatsApp.", "answerEn": "Yes. Note coarse, medium, or fine grind inside your WhatsApp order." },
            { "id": "f-2", "question": "Berapa minimal pemesanan harga grosir?", "questionEn": "What is the minimum wholesale order?", "answer": "Pembelian mulai 5 kg sudah mendapatkan potongan harga khusus mitra kedai.", "answerEn": "Orders from 5 kg qualify for partner wholesale pricing." }
        ],
        "design": { "layoutId": "editorial", "paletteId": "forest-craft", "fontPairing": "editorial" },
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
            { "id": "sp-1", "name": "Pala Utuh ABCD (Nutmeg)", "nameEn": "Whole Nutmeg ABCD Grade", "price": 165000, "priceNote": "FOB / kg", "unit": "per kg", "moq": "500 kg", "hsCode": "0908.11.00", "category": "Nutmeg & Mace", "description": "Kadar air maksimal 10% dengan aroma minyak atsiri kuat standar ekspor.", "descriptionEn": "Moisture under 10% with high essential oil content.", "imageUrl": "/images/showcase/spices-export.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sp-2", "name": "Cengkeh Lalpari Kering", "nameEn": "Dried Lalpari Cloves", "price": 148000, "priceNote": "FOB / kg", "unit": "per kg", "moq": "500 kg", "hsCode": "0907.10.00", "category": "Cloves", "description": "Cengkeh cokelat kemerahan, tangkai bersih maksimal 2%.", "descriptionEn": "Hand-sorted reddish cloves, stems below 2%.", "imageUrl": "/images/showcase/spices-export.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sp-3", "name": "Bunga Pala (Mace) Merah", "nameEn": "Red Whole Mace", "price": 390000, "priceNote": "FOB / kg", "unit": "per kg", "moq": "250 kg", "hsCode": "0908.21.00", "category": "Nutmeg & Mace", "description": "Fuli pala utuh kering matahari sortir standar Eropa.", "descriptionEn": "Sun-dried whole red mace sorted for European import.", "imageUrl": "/images/showcase/spices-export.webp", "available": true, "featured": false, "hidden": false },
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
        "design": { "layoutId": "export", "paletteId": "navy-export", "fontPairing": "modern" },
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
            { "id": "ks-p1", "name": "Barongko Pisang Raja (isi 5)", "nameEn": "Barongko Banana Custard (5 pcs)", "price": 25000, "unit": "per mika", "category": "Kue Tradisional", "description": "Pisang raja matang dengan santan kental dan daun pisang wangi.", "descriptionEn": "Ripe banana custard steamed in banana leaves.", "imageUrl": "/images/showcase/kue-basah.webp", "available": true, "featured": true, "hidden": false },
            { "id": "ks-p2", "name": "Putu Cangkir Gula Aren (isi 10)", "nameEn": "Putu Cangkir (10 pcs)", "price": 20000, "unit": "per kotak", "category": "Kue Tradisional", "description": "Lembut beraroma kelapa parut muda dan gula aren asli.", "descriptionEn": "Steamed rice cakes with coconut and palm sugar.", "imageUrl": "/images/showcase/bakery-product.webp", "available": true, "featured": true, "hidden": false },
            { "id": "ks-p3", "name": "Lapis Pandan Suji", "nameEn": "Pandan Layer Cake", "price": 38000, "unit": "per kotak", "category": "Loyang & Hantaran", "description": "Kenyal dari sari pandan suji alami tanpa pewarna buatan.", "descriptionEn": "Natural pandan layered cake.", "imageUrl": "/images/showcase/bakery-product.webp", "available": true, "featured": false, "hidden": false },
            { "id": "ks-p4", "name": "Snack Box Rapat (isi 4)", "nameEn": "Meeting Snack Box (4 pcs)", "price": 18000, "priceNote": "Min 20 box", "unit": "per box", "category": "Paket Acara", "description": "Kombinasi barongko, jalangkote, lapis pandan, dan air mineral.", "descriptionEn": "Four-piece event snack assortment.", "imageUrl": "/images/showcase/kue-basah.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [
            { "id": "t-ks1", "author": "Ibu Rahmawati", "role": "Panitia Arisan, Makassar", "quote": "Pesan 60 snack box untuk acara pagi, datang tepat jam 7 masih hangat.", "quoteEn": "Arrived warm and right on time for our morning event." }
        ],
        "faqs": [
            { "id": "f-ks1", "question": "Minimal berapa hari sebelum acara harus pesan?", "questionEn": "How far ahead should I book?", "answer": "Pesanan harian bisa hari yang sama; di atas 30 box sebaiknya H-1.", "answerEn": "Please order 1 day ahead for 30+ boxes." }
        ],
        "design": { "layoutId": "culinary", "paletteId": "warm-terracotta", "fontPairing": "warm" },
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
            { "id": "wr-p1", "name": "Nasi Rendang Daging", "price": 35000, "unit": "per porsi", "category": "Paket Nasi", "description": "Rendang sapi empuk, sayur nangka, sambal ijo, dan nasi hangat.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": true, "hidden": false },
            { "id": "wr-p2", "name": "Gulai Ayam Kampung", "price": 28000, "unit": "per porsi", "category": "Lauk Utama", "description": "Kuah gulai kuning gurih kaya serai dan lengkuas.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": true, "hidden": false },
            { "id": "wr-p3", "name": "Dendeng Balado Merah", "price": 32000, "unit": "per porsi", "category": "Lauk Utama", "description": "Sapi tipis goreng renyah dengan balado cabai merah.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": false, "hidden": false },
            { "id": "wr-p4", "name": "Teh Talua Hangat", "price": 12000, "unit": "per gelas", "category": "Minuman", "description": "Minuman khas Sumatera Barat dengan jeruk nipis.", "imageUrl": "/images/showcase/padang-culinary.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [{ "id": "t-wr1", "author": "Fajar Hidayat", "role": "Karyawan, Padang", "quote": "Sangat praktis buat pesan makan siang tim kantor.", "quoteEn": "Super convenient for team lunches." }],
        "faqs": [{ "id": "f-wr1", "question": "Apakah tersedia paket kotak kantor?", "questionEn": "Lunch box packages?", "answer": "Ya, mulai dari 10 porsi dengan harga khusus.", "answerEn": "Yes, starting from 10 portions." }],
        "design": { "layoutId": "culinary", "paletteId": "warm-terracotta", "fontPairing": "editorial" },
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
            { "id": "tt-p1", "name": "Selendang Ikat Indigo", "nameEn": "Indigo Ikat Scarf", "price": 325000, "unit": "per lembar", "category": "Selendang", "description": "Katun lembut ukuran 200 x 35 cm.", "descriptionEn": "Soft 200 x 35 cm cotton scarf.", "imageUrl": "/images/showcase/tenun-craft.webp", "available": true, "featured": true, "hidden": false },
            { "id": "tt-p2", "name": "Kain Tenun Terakota", "nameEn": "Terracotta Woven Cloth", "price": 890000, "unit": "per lembar", "category": "Kain Panjang", "description": "Ukuran 240 x 110 cm cocok untuk busana maupun interior.", "descriptionEn": "240 x 110 cm full-length cloth.", "imageUrl": "/images/showcase/tenun-craft.webp", "available": true, "featured": true, "hidden": false },
            { "id": "tt-p3", "name": "Set Runner Rotan", "nameEn": "Woven Table Runner Set", "price": 460000, "unit": "per set", "category": "Dekorasi", "description": "Pelengkap meja makan bernuansa hangat.", "descriptionEn": "Warm artisan table runner set.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [{ "id": "t-tt1", "author": "Maya Setyaningrum", "role": "Desainer Interior, Bali", "quote": "Warna alaminya sangat tenang dan serasi dengan interior jati.", "quoteEn": "Natural pigments pair effortlessly with teak interiors." }],
        "faqs": [{ "id": "f-tt1", "question": "Cara merawat kain tenun warna alam?", "questionEn": "Care instructions?", "answer": "Bilas lembut dengan air dingin lalu jemur di tempat teduh.", "answerEn": "Hand-wash gently in cool water and shade-dry." }],
        "design": { "layoutId": "artisan", "paletteId": "espresso-gold", "fontPairing": "editorial" },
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
            { "id": "sc-p1", "name": "Deep Clean Reguler", "price": 45000, "priceNote": "3 hari kerja", "unit": "per pasang", "category": "Cuci Sepatu", "description": "Pembersihan menyeluruh upper, midsole, outsole, dan tali.", "imageUrl": "/images/showcase/shoe-care.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sc-p2", "name": "Fast Clean 24 Jam", "price": 65000, "priceNote": "Selesai esok", "unit": "per pasang", "category": "Cuci Sepatu", "description": "Pilihan cepat untuk sneakers yang segera dipakai.", "imageUrl": "/images/showcase/shoe-care.webp", "available": true, "featured": true, "hidden": false },
            { "id": "sc-p3", "name": "Unyellowing Midsole", "price": 75000, "priceNote": "4 hari kerja", "unit": "per pasang", "category": "Restorasi", "description": "Menyamarkan noda kekuningan pada sol putih.", "imageUrl": "/images/showcase/shoe-care.webp", "available": true, "featured": false, "hidden": false }
        ],
        "testimonials": [{ "id": "t-sc1", "author": "Dimas Aditya", "role": "Mahasiswa, Tembalang", "quote": "Sneakers putih yang kusam jadi kinclong lagi dengan harga ramah.", "quoteEn": "My white sneakers look brand new." }],
        "faqs": [{ "id": "f-sc1", "question": "Apakah aman untuk sepatu suede?", "questionEn": "Safe for suede?", "answer": "Aman, kami memakai teknik dry-brush dan sabun khusus suede.", "answerEn": "Yes, specialized dry brushing and suede care." }],
        "design": { "layoutId": "service", "paletteId": "cobalt-clean", "fontPairing": "modern" },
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
            { "id": "rt-p1", "name": "Kursi Santai Svara", "nameEn": "Svara Rattan Lounge Chair", "price": 1450000, "unit": "per unit", "moq": "1 unit (ekspor 20)", "hsCode": "9401.52.00", "category": "Kursi", "description": "Rangka rotan manau melengkung ergonomis finishing matte.", "descriptionEn": "Ergonomic bent-rattan frame with matte finish.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": true, "hidden": false },
            { "id": "rt-p2", "name": "Set Keranjang Pandan (3 pcs)", "nameEn": "Woven Pandan Basket Trio", "price": 385000, "unit": "per set", "moq": "10 set", "hsCode": "4602.19.00", "category": "Penyimpanan", "description": "Tiga ukuran keranjang penyimpanan anyaman pandan.", "descriptionEn": "Nested trio of handwoven pandan baskets.", "imageUrl": "/images/showcase/craft-export.webp", "available": true, "featured": true, "hidden": false }
        ],
        "testimonials": [{ "id": "t-rt1", "author": "Ardiansyah Wijaya", "role": "Arsitek, Bandung", "quote": "Detail ikatan rotan sangat halus untuk proyek vila kami.", "quoteEn": "Crisp weaving details and reliable lead times." }],
        "faqs": [{ "id": "f-rt1", "question": "Apakah menerima desain khusus kafe?", "questionEn": "Custom designs available?", "answer": "Ya, kirim sketsa ukuran melalui formulir RFQ atau WhatsApp.", "answerEn": "Yes, share drawings via RFQ or WhatsApp." }],
        "design": { "layoutId": "boutique", "paletteId": "slate-modern", "fontPairing": "warm" },
        "meta": { "sources": { "name": "desain", "products": "desain" }, "updatedAt": "2026-12-15" }
    }))
}

pub fn starter_templates() -> Vec<StarterTemplate> {
    vec![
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
        DemoSiteSeed { slug: "kopi-gayo-nusantara", owner_email: Some("demo@lokaweb.id"), template_id: "tpl-kopi", views: 342, wa_clicks: 48, spec: kopi_gayo_spec() },
        DemoSiteSeed { slug: "rempah-maluku-jaya", owner_email: Some("demo@lokaweb.id"), template_id: "tpl-ekspor", views: 289, wa_clicks: 31, spec: rempah_ekspor_spec() },
        DemoSiteSeed { slug: "dapur-kue-sari", owner_email: None, template_id: "tpl-kuliner", views: 418, wa_clicks: 72, spec: kue_sari_spec() },
        DemoSiteSeed { slug: "warung-minang-uniros", owner_email: None, template_id: "tpl-kuliner", views: 512, wa_clicks: 94, spec: warung_uniros_spec() },
        DemoSiteSeed { slug: "tenun-timor-karya", owner_email: None, template_id: "tpl-artisan", views: 215, wa_clicks: 24, spec: tenun_timor_spec() },
        DemoSiteSeed { slug: "kilau-shoe-care", owner_email: None, template_id: "tpl-jasa", views: 304, wa_clicks: 63, spec: kilau_shoe_care_spec() },
        DemoSiteSeed { slug: "jepara-rattan-living", owner_email: None, template_id: "tpl-butik", views: 196, wa_clicks: 19, spec: jepara_rattan_spec() },
    ]
}
