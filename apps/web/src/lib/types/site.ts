export type BusinessCategory =
	| 'kuliner'
	| 'kue'
	| 'kopi'
	| 'ekspor'
	| 'fashion'
	| 'kerajinan'
	| 'jasa'
	| 'lainnya';

export type BusinessMode = 'umkm_catalog' | 'export_b2b' | 'service_local';
export type Timezone = 'WIB' | 'WITA' | 'WIT';
export type PaymentMethod = 'tunai' | 'transfer' | 'qris';
export type FulfillmentMethod = 'ambil' | 'antar' | 'cod' | 'kirim' | 'ekspor';
export type BadgeType = 'halal' | 'pirt' | 'bpom' | 'nib' | 'iso';
export type LayoutId = 'editorial' | 'export' | 'culinary' | 'artisan' | 'service' | 'boutique';
export type PaletteId =
	| 'cobalt-clean'
	| 'warm-terracotta'
	| 'forest-craft'
	| 'navy-export'
	| 'espresso-gold'
	| 'slate-modern';
export type FontPairing = 'editorial' | 'modern' | 'warm';
export type SectionType =
	| 'hero'
	| 'highlights'
	| 'catalog'
	| 'about'
	| 'trust'
	| 'testimonials'
	| 'faq'
	| 'rfq'
	| 'contact';

export interface SiteHourRow {
	days: string;
	open: string;
	close: string;
}

export interface SiteBadge {
	type: BadgeType;
	number: string;
}

export interface SiteHighlight {
	id: string;
	title: string;
	titleEn: string;
	description: string;
	descriptionEn: string;
	icon: string;
}

export interface SiteProduct {
	id: string;
	name: string;
	nameEn: string;
	price: number;
	priceNote: string;
	unit: string;
	moq: string;
	hsCode: string;
	category: string;
	description: string;
	descriptionEn: string;
	imageUrl: string;
	available: boolean;
	featured: boolean;
	hidden: boolean;
}

export interface SiteTestimonial {
	id: string;
	author: string;
	role: string;
	quote: string;
	quoteEn: string;
}

export interface SiteFaq {
	id: string;
	question: string;
	questionEn: string;
	answer: string;
	answerEn: string;
}

export interface SiteSection {
	id: string;
	type: SectionType;
	visible: boolean;
}

export interface SiteSpec {
	version: number;
	business: {
		name: string;
		tagline: string;
		taglineEn: string;
		story: string;
		storyEn: string;
		category: BusinessCategory;
		mode: BusinessMode;
		bilingual: boolean;
		location: {
			city: string;
			province: string;
			address: string;
			mapsUrl: string;
		};
		timezone: Timezone;
		hours: SiteHourRow[];
		whatsapp: string;
		email: string;
		instagram: string;
		badges: SiteBadge[];
		payment: PaymentMethod[];
		fulfillment: FulfillmentMethod[];
		deliveryNote: string;
		exportMeta: {
			moqDefault: string;
			productionCapacity: string;
			shippingPorts: string;
			leadTime: string;
		};
	};
	hero: {
		headline: string;
		headlineEn: string;
		subheadline: string;
		subheadlineEn: string;
		ctaLabel: string;
		ctaLabelEn: string;
		imageUrl: string;
		badgeText: string;
		badgeTextEn: string;
	};
	highlights: SiteHighlight[];
	products: SiteProduct[];
	testimonials: SiteTestimonial[];
	faqs: SiteFaq[];
	design: {
		layoutId: LayoutId;
		paletteId: PaletteId;
		fontPairing: FontPairing;
	};
	sections: SiteSection[];
	meta: {
		sources: Record<string, string>;
		missing: string[];
		flags: string[];
		updatedAt: string;
	};
}

export interface SiteRecord {
	id: string;
	ownerId: string | null;
	guestId: string | null;
	slug: string | null;
	status: 'draft' | 'published' | 'unlisted' | 'blocked';
	templateId: string | null;
	isDemo: boolean;
	spec: SiteSpec;
	viewsCount: number;
	waClicksCount: number;
	checkedAt: string | null;
	publishedAt: string | null;
	createdAt: string;
	updatedAt: string;
}

export interface StarterTemplate {
	id: string;
	name: string;
	category: BusinessCategory;
	mode: BusinessMode;
	layoutId: LayoutId;
	paletteId: PaletteId;
	subtitle: string;
	description: string;
	bestFor: string;
	previewImage: string;
	features: string[];
	sampleSlug: string;
	spec: SiteSpec;
}

export interface InquiryRecord {
	id: string;
	siteId: string;
	siteName: string;
	siteSlug: string | null;
	type: 'order' | 'rfq';
	buyerName: string;
	buyerContact: string;
	companyName: string;
	country: string;
	summary: string;
	totalAmount: number;
	details: Record<string, unknown>;
	status: 'baru' | 'diproses' | 'selesai';
	createdAt: string;
}

export interface VersionRecord {
	id: string;
	siteId: string;
	spec: SiteSpec;
	label: string;
	createdAt: string;
}

export interface UserInfo {
	id: string;
	email: string;
	name: string;
}

export const CATEGORY_LABELS: Record<BusinessCategory, string> = {
	kuliner: 'Kuliner & Warung',
	kue: 'Kue & Bakery',
	kopi: 'Kopi & Minuman',
	ekspor: 'Ekspor & B2B',
	fashion: 'Fashion & Butik',
	kerajinan: 'Kerajinan & Kriya',
	jasa: 'Jasa & Studio',
	lainnya: 'Bisnis Lainnya'
};

export const MODE_LABELS: Record<BusinessMode, string> = {
	umkm_catalog: 'Katalog & Pesan WhatsApp',
	export_b2b: 'Profil & Ekspor B2B (RFQ)',
	service_local: 'Jasa Lokal & Booking Jadwal'
};

export const LAYOUT_LABELS: Record<LayoutId, string> = {
	editorial: 'Editorial Modern',
	export: 'Korporat Ekspor B2B',
	culinary: 'Kuliner Hangat',
	artisan: 'Kriya & Cerita Asal',
	service: 'Studio Jasa Bersih',
	boutique: 'Lookbook Butik'
};

export const SECTION_LABELS: Record<SectionType, string> = {
	hero: 'Header Utama',
	highlights: 'Keunggulan Usaha',
	catalog: 'Katalog Produk / Jasa',
	about: 'Cerita Usaha',
	trust: 'Legalitas & Izin',
	testimonials: 'Ulasan Pelanggan',
	faq: 'Tanya Jawab (FAQ)',
	rfq: 'Formulir Penawaran (RFQ)',
	contact: 'Lokasi, Jam & Kontak'
};

export const PAYMENT_LABELS: Record<PaymentMethod, string> = {
	tunai: 'Tunai',
	transfer: 'Transfer Bank',
	qris: 'QRIS'
};

export const FULFILLMENT_LABELS: Record<FulfillmentMethod, string> = {
	ambil: 'Ambil sendiri',
	antar: 'Diantar kurir toko',
	cod: 'Bayar di tempat (COD)',
	kirim: 'Kirim ekspedisi',
	ekspor: 'Pengiriman ekspor (FOB/CIF)'
};

export const BADGE_LABELS: Record<BadgeType, string> = {
	halal: 'Halal MUI/BPJPH',
	pirt: 'P-IRT',
	bpom: 'BPOM',
	nib: 'NIB Resmi',
	iso: 'ISO'
};

export const SOURCE_LABELS: Record<string, string> = {
	cerita: 'Dari ceritamu',
	ai: 'Disarankan AI',
	pemilik: 'Kamu ubah',
	desain: 'Dari desain'
};

export const SITE_PALETTES = [
	{
		id: 'cobalt-clean' as PaletteId,
		name: 'Biru Bersih',
		desc: 'Ramah dan modern untuk bisnis & jasa.',
		bg: '#ffffff',
		surface: '#f8fafc',
		surfaceAlt: '#eff6ff',
		ink: '#0f172a',
		inkMuted: '#475569',
		primary: '#2563eb',
		primaryInk: '#ffffff',
		accent: '#1d4ed8',
		border: '#e2e8f0'
	},
	{
		id: 'warm-terracotta' as PaletteId,
		name: 'Terakota Hangat',
		desc: 'Hangat dan menggugah selera untuk kuliner & kue.',
		bg: '#fffaf5',
		surface: '#ffffff',
		surfaceAlt: '#f6ebe1',
		ink: '#2c1a12',
		inkMuted: '#614538',
		primary: '#9a3412',
		primaryInk: '#ffffff',
		accent: '#c2410c',
		border: '#e8d5c4'
	},
	{
		id: 'forest-craft' as PaletteId,
		name: 'Hijau Alami',
		desc: 'Segar untuk kopi, teh, dan produk alam.',
		bg: '#fcfaf5',
		surface: '#ffffff',
		surfaceAlt: '#eef3ec',
		ink: '#1a281d',
		inkMuted: '#475c4b',
		primary: '#215a36',
		primaryInk: '#ffffff',
		accent: '#3f7a4d',
		border: '#d5dfd3'
	},
	{
		id: 'navy-export' as PaletteId,
		name: 'Navy Ekspor',
		desc: 'Tegas dan kredibel untuk ekspor & B2B.',
		bg: '#ffffff',
		surface: '#f4f6fa',
		surfaceAlt: '#eaf0f8',
		ink: '#10213d',
		inkMuted: '#425470',
		primary: '#1e3a8a',
		primaryInk: '#ffffff',
		accent: '#b45309',
		border: '#d7e0ed'
	},
	{
		id: 'espresso-gold' as PaletteId,
		name: 'Espresso & Emas',
		desc: 'Elegan untuk tenun, kriya, dan oleh-oleh.',
		bg: '#fcf9f4',
		surface: '#ffffff',
		surfaceAlt: '#f2ece1',
		ink: '#261c15',
		inkMuted: '#5c4a3c',
		primary: '#4a3020',
		primaryInk: '#ffffff',
		accent: '#9a6b19',
		border: '#e3d8c6'
	},
	{
		id: 'slate-modern' as PaletteId,
		name: 'Abu Minimalis',
		desc: 'Lapang dan bersih untuk studio & furnitur.',
		bg: '#fafafa',
		surface: '#ffffff',
		surfaceAlt: '#f1f2f4',
		ink: '#18181b',
		inkMuted: '#52525b',
		primary: '#18181b',
		primaryInk: '#ffffff',
		accent: '#0f766e',
		border: '#e4e4e7'
	}
];

export const SHOWCASE_GALLERY_IMAGES = [
	{ url: '/images/showcase/coffee-roastery.webp', label: 'Kopi & Roastery' },
	{ url: '/images/showcase/kue-basah.webp', label: 'Kue Basah' },
	{ url: '/images/showcase/padang-culinary.webp', label: 'Kuliner Nusantara' },
	{ url: '/images/showcase/tenun-craft.webp', label: 'Tenun & Wastra' },
	{ url: '/images/showcase/shoe-care.webp', label: 'Jasa & Studio' },
	{ url: '/images/showcase/spices-export.webp', label: 'Rempah Ekspor' },
	{ url: '/images/showcase/bakery-product.webp', label: 'Roti & Bakery' },
	{ url: '/images/showcase/craft-export.webp', label: 'Furnitur & Rotan' }
];
