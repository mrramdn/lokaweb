<script lang="ts">
	import { onMount } from 'svelte';
	import {
		ArrowRight,
		Check,
		CheckCircle2,
		ChevronDown,
		ExternalLink,
		Monitor,
		Smartphone
	} from 'lucide-svelte';
	import type { PageData } from './$types';
	import LokaIcon from '$lib/components/ui/LokaIcon.svelte';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import Footer from '$lib/components/ui/Footer.svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import {
		CATALOG_STYLE_META,
		CATEGORY_LABELS,
		catalogStyleLabel,
		resolveCatalogStyle,
		type CatalogStyle,
		type LayoutId,
		type SiteRecord
	} from '$lib/types/site';
	import { animateShowcaseSwap, initLandingMotion } from '$lib/utils/landingMotion';

	let { data }: { data: PageData } = $props();

	let showcaseSites = $derived(data.showcaseSites ?? []);
	const layoutShowcaseOrder: LayoutId[] = ['boutique', 'gallery', 'pantry', 'minimal', 'export', 'artisan', 'culinary', 'service', 'editorial'];
	let distinctShowcaseSites = $derived.by<SiteRecord[]>(() => {
		const picked: SiteRecord[] = [];
		const usedLayouts = new Set<string>();
		const preferSlugs: Partial<Record<LayoutId, string>> = {
			boutique: 'senja-atelier',
			gallery: 'aroma-nusantara',
			pantry: 'karya-rasa-pantry',
			minimal: 'karsa-ceramics',
			export: 'rempah-maluku-jaya',
			artisan: 'tenun-timor-karya',
			culinary: 'dapur-kue-sari',
			service: 'kilau-shoe-care',
			editorial: 'kopi-gayo-nusantara'
		};

		for (const lid of layoutShowcaseOrder) {
			const preferredSlug = preferSlugs[lid];
			const match =
				(preferredSlug && showcaseSites.find((s) => s.slug === preferredSlug)) ||
				showcaseSites.find((s) => s.spec.design.layoutId === lid && !usedLayouts.has(lid));
			if (match && !picked.some((p) => p.id === match.id)) {
				picked.push(match);
				usedLayouts.add(match.spec.design.layoutId);
			}
		}

		for (const s of showcaseSites) {
			if (picked.length >= 9) break;
			if (!picked.some((p) => p.id === s.id)) picked.push(s);
		}
		return picked;
	});

	let selectedIdx = $state(0);
	let viewport = $state<'desktop' | 'mobile'>('desktop');
	let activeFeature = $state<'catalog' | 'bilingual' | 'rfq' | 'hours'>('catalog');
	let previewCatalogOverride = $state<CatalogStyle | null>(null);
	let pageRootEl: HTMLElement | undefined = $state();
	let showcaseBodyEl: HTMLElement | undefined = $state();

	const quickHighlights = [
		{ title: '3 Langkah', subtitle: 'Dari cerita usaha hingga tayang' },
		{ title: 'Klik Langsung', subtitle: 'Edit teks, foto & produk di kanvas' },
		{ title: 'Lokal & Ekspor', subtitle: 'Keranjang WA, ID/EN & formulir RFQ' },
		{ title: 'QR A6 & HTML', subtitle: 'Siap cetak meja atau unduh mandiri' }
	];

	const industries = [
		{
			key: 'kuliner',
			label: 'Kuliner & Kue',
			desc: 'Menu rapi, keranjang pesan WhatsApp.',
			img: '/images/showcase/kue-basah.webp',
			alt: 'Aneka kue basah tradisional Indonesia'
		},
		{
			key: 'kopi',
			label: 'Kopi & Minuman',
			desc: 'Cerita asal biji dan paket langganan.',
			img: '/images/showcase/coffee-roastery.webp',
			alt: 'Kopi sangrai hangat dari roastery lokal'
		},
		{
			key: 'ekspor',
			label: 'Ekspor & B2B',
			desc: 'Katalog ID/EN lengkap MOQ, HS Code & RFQ.',
			img: '/images/showcase/spices-export.webp',
			alt: 'Rempah nusantara siap ekspor'
		},
		{
			key: 'fashion',
			label: 'Kriya & Fashion',
			desc: 'Lookbook 2 kolom atau galeri visual.',
			img: '/images/showcase/fashion-jacket-brown.webp',
			alt: 'Koleksi jaket suede dan lookbook fashion lokal'
		},
		{
			key: 'jasa',
			label: 'Jasa & Studio',
			desc: 'Daftar tarif jelas dan jadwal layanan.',
			img: '/images/showcase/shoe-care.webp',
			alt: 'Studio perawatan sepatu profesional'
		}
	];

	const workflowSteps = [
		{
			step: 'Langkah 1',
			icon: 'spark' as const,
			img: '/images/landing/step-1-cerita.webp',
			alt: 'Ilustrasi pemilik usaha memfoto produk roti dan kopi sambil menceritakan jualannya',
			title: 'Ceritakan usaha atau pilih desain',
			desc: 'Tulis nama usaha, kota, dan produk yang dijual dalam bahasa sehari-hari. Kategori dan zona waktu terdeteksi otomatis.'
		},
		{
			step: 'Langkah 2',
			icon: 'canvas' as const,
			img: '/images/landing/step-2-studio.webp',
			alt: 'Ilustrasi studio kanvas visual untuk mengedit kartu produk dan memilih palet warna',
			title: 'Edit langsung di kanvas visual',
			desc: 'Klik bagian mana pun di pratinjau untuk mengubah foto, harga, atau warna lewat pop-up sederhana, atau aktifkan Sidebar opsional.'
		},
		{
			step: 'Langkah 3',
			icon: 'globe-export' as const,
			img: '/images/landing/step-3-tayang.webp',
			alt: 'Ilustrasi paket siap kirim, daftar centang pesanan di ponsel, kartu QR meja, dan jangkauan ekspor',
			title: 'Tayangkan & bagikan tautan',
			desc: 'Aktifkan alamat lokaweb.id/s/usahamu, cetak kartu QR meja ukuran A6, atau unduh file HTML mandiri.'
		}
	];

	const featureNotes = {
		catalog: {
			title: 'Katalog Beragam & Keranjang WhatsApp',
			desc: 'Setiap jenis usaha bisa memakai tampilan Lookbook 2 kolom di HP, menu ringkas, galeri geser, atau kartu bento dengan pesan WA otomatis.',
			preferSlug: 'senja-atelier'
		},
		bilingual: {
			title: 'Bahasa Indonesia & Inggris',
			desc: 'Tombol ID / EN langsung aktif di situs eksportir agar buyer luar negeri nyaman membaca spesifikasi dan profil usaha.',
			preferSlug: 'kopi-gayo-nusantara'
		},
		rfq: {
			title: 'Tab Foto, Spek 3D & Penawaran Ekspor (RFQ)',
			desc: 'Pembeli B2B dapat menelusuri tab produk dengan tabel MOQ/HS Code lalu mengirim permintaan harga langsung ke dasbormu.',
			preferSlug: 'rempah-maluku-jaya'
		},
		hours: {
			title: 'Tabel Tarif & Status Buka WIB/WITA/WIT',
			desc: 'Website jasa menampilkan daftar harga dan estimasi pengerjaan jelas, plus status buka otomatis mengikuti zona waktu kotamu.',
			preferSlug: 'kilau-shoe-care'
		}
	} as const;

	const pricingTiers = [
		{
			name: 'Mulai Gratis',
			price: 'Rp0',
			period: 'selamanya',
			desc: 'Cocok untuk usaha yang baru merintis katalog online.',
			featured: false,
			cta: 'Coba Gratis Sekarang',
			href: '/mulai',
			perks: [
				'1 website aktif di alamat lokaweb.id/s/...',
				'Katalog produk & keranjang pesan WhatsApp',
				'Kartu QR meja siap cetak ukuran A6',
				'Ekspor file HTML mandiri kapan saja'
			]
		},
		{
			name: 'UMKM Tumbuh',
			price: 'Rp49.000',
			period: 'per bulan',
			desc: 'Untuk toko yang ingin tampil makin rapi dan kelola pesanan masuk.',
			featured: true,
			cta: 'Mulai Uji Coba',
			href: '/mulai?mode=umkm_catalog',
			perks: [
				'Hingga 5 website usaha & cabang',
				'Kotak masuk pesanan & ekspor CSV rapi',
				'Bantuan penulisan deskripsi & FAQ otomatis',
				'Hingga 10 foto produk buatan AI per bulan'
			]
		},
		{
			name: 'Siap Ekspor',
			price: 'Rp99.000',
			period: 'per bulan',
			desc: 'Dirancang untuk pemasok B2B, kriya, dan produsen rempah.',
			featured: false,
			cta: 'Pilih Paket Ekspor',
			href: '/mulai?kategori=ekspor',
			perks: [
				'Mode dwibahasa Indonesia & Inggris (ID/EN)',
				'Tabel MOQ, HS Code & kapasitas produksi',
				'Formulir penawaran harga (RFQ) internasional',
				'Prioritas verifikasi lencana NIB, Halal & ISO'
			]
		}
	];

	const faqs = [
		{
			q: 'Apakah saya harus paham coding atau desain?',
			a: 'Sama sekali tidak. Kamu cukup menulis cerita singkat seperti mengirim chat WhatsApp atau memilih salah satu desain siap pakai. Semua tulisan, foto, dan warna masih bisa diubah dengan sekali klik di kanvas.'
		},
		{
			q: 'Bagaimana cara pembeli memesan dari website saya?',
			a: 'Pembeli memilih produk di katalog, menentukan jumlah, lalu menekan tombol pesan. LokaWeb menyusun ringkasan pesanan lengkap dengan total harga dan langsung membukanya ke nomor WhatsApp usahamu.'
		},
		{
			q: 'Apakah nomor WhatsApp dan data usaha saya aman?',
			a: 'Ya. Sebelum teks dikirim ke bantuan AI eksternal (bila aktif), nomor telepon dan email disamarkan otomatis. Lencana legalitas seperti Halal, P-IRT, atau NIB hanya tampil jika kamu mengisi nomornya sendiri.'
		},
		{
			q: 'Bisakah website dipakai di luar LokaWeb?',
			a: 'Bisa. Setelah tayang, kamu dapat mengunduh satu file HTML mandiri yang bersih dan bisa diunggah ke hosting mana pun tanpa terkunci di satu platform.'
		},
		{
			q: 'Apakah tersedia untuk usaha ekspor ke luar negeri?',
			a: 'Tersedia. Pilih kategori Ekspor & B2B agar website otomatis menampilkan tombol bahasa Inggris (EN), kolom MOQ dan HS Code, serta formulir permintaan penawaran harga (RFQ).'
		}
	];

	function pickFeature(key: keyof typeof featureNotes) {
		activeFeature = key;
		previewCatalogOverride = null;
		const idx = distinctShowcaseSites.findIndex((s) => s.slug === featureNotes[key].preferSlug);
		if (idx >= 0) selectedIdx = idx;
		void animateShowcaseSwap(showcaseBodyEl ?? null);
	}

	function selectSite(idx: number) {
		selectedIdx = idx;
		previewCatalogOverride = null;
		void animateShowcaseSwap(showcaseBodyEl ?? null);
	}

	function setViewport(mode: 'desktop' | 'mobile') {
		viewport = mode;
		void animateShowcaseSwap(showcaseBodyEl ?? null);
	}

	function setShowcaseCatalog(style: CatalogStyle | null) {
		previewCatalogOverride = style;
		void animateShowcaseSwap(showcaseBodyEl ?? null);
	}

	let activeSite = $derived(distinctShowcaseSites[selectedIdx] ?? distinctShowcaseSites[0] ?? null);
	let effectiveShowcaseCatalog = $derived(
		activeSite
			? previewCatalogOverride && previewCatalogOverride !== 'auto'
				? previewCatalogOverride
				: resolveCatalogStyle(activeSite.spec.design)
			: 'grid'
	);
	let heroSite = $derived(
		showcaseSites.find((s) => s.slug === 'kopi-gayo-nusantara') ?? showcaseSites[0] ?? null
	);

	onMount(() => {
		if (!pageRootEl) return;
		let destroyed = false;
		let cleanup: (() => void) | undefined;

		void initLandingMotion(pageRootEl).then((fn) => {
			if (destroyed) {
				fn();
			} else {
				cleanup = fn;
			}
		});

		return () => {
			destroyed = true;
			cleanup?.();
		};
	});
</script>

<svelte:head>
	<title>LokaWeb - Buat Website UMKM &amp; Ekspor Tanpa Ribet</title>
	<meta
		name="description"
		content="Builder website sederhana untuk UMKM, jasa lokal, dan eksportir Indonesia. Ceritakan usahamu, pilih desain, langsung jadi katalog WhatsApp dan RFQ siap pakai."
	/>
</svelte:head>

<div class="min-h-screen bg-canvas text-ink" bind:this={pageRootEl}>
	<div
		data-scroll-progress
		aria-hidden="true"
		class="pointer-events-none fixed inset-x-0 top-0 z-50 h-[2px] origin-left scale-x-0 bg-accent/85"
	></div>

	<Navbar />

	<main>
		<!-- Hero: Calm 2-column outcome layout inspired by Hostinger ID & Durable -->
		<section class="landing-hero-bg relative overflow-hidden border-b border-line">
			<div class="mx-auto grid max-w-6xl grid-cols-1 items-center gap-12 px-4 py-14 sm:px-6 lg:grid-cols-12 lg:py-20">
				<div class="lg:col-span-6">
					<p
						data-hero-stagger
						class="inline-flex items-center gap-2 rounded-full border border-line bg-tonal px-3.5 py-1.5 text-xs font-semibold text-ink-secondary"
					>
						<LokaIcon name="storefront" class="h-4 w-4 text-accent-ink" />
						Untuk UMKM, Jasa &amp; Ekspor Indonesia
					</p>

					<h1
						data-hero-stagger
						class="mt-5 text-[2.2rem] font-semibold leading-[1.12] tracking-[-0.03em] text-ink sm:text-[3rem]"
					>
						Bikin Website Usahamu Tanpa Ribet
					</h1>

					<p
						data-hero-stagger
						class="mt-4 max-w-xl text-[17px] leading-relaxed text-ink-secondary"
					>
						Cukup ceritakan jualanmu dalam beberapa kalimat atau pilih desain yang kamu suka. Dalam hitungan detik, katalog produk dan tombol pesan WhatsApp langsung siap dipakai pelanggan.
					</p>

					<ul data-hero-stagger class="mt-6 space-y-2.5 text-[15px] text-ink">
						<li class="flex items-center gap-2.5">
							<CheckCircle2 class="h-5 w-5 shrink-0 text-success" aria-hidden="true" />
							<span>Klik langsung di kanvas untuk ganti foto, harga &amp; tulisan tanpa coding</span>
						</li>
						<li class="flex items-center gap-2.5">
							<CheckCircle2 class="h-5 w-5 shrink-0 text-success" aria-hidden="true" />
							<span>Siap untuk WhatsApp lokal maupun penawaran ekspor ID/EN</span>
						</li>
						<li class="flex items-center gap-2.5">
							<CheckCircle2 class="h-5 w-5 shrink-0 text-success" aria-hidden="true" />
							<span>Gratis dicoba, lengkap kartu QR meja &amp; ekspor HTML</span>
						</li>
					</ul>

					<div data-hero-stagger class="mt-8 flex flex-wrap items-center gap-3">
						<a
							href="/mulai"
							class="inline-flex min-h-[52px] items-center gap-2 rounded-2xl bg-accent px-6 text-[15px] font-semibold text-white shadow-[var(--shadow-sm)] transition-colors hover:bg-accent-hover"
						>
							Buat Website Gratis
							<ArrowRight class="h-4 w-4" aria-hidden="true" />
						</a>
						<a
							href="/desain"
							class="inline-flex min-h-[52px] items-center rounded-2xl border border-control bg-surface px-6 text-[15px] font-medium text-ink transition-colors hover:bg-tonal"
						>
							Lihat Desain
						</a>
					</div>

					<p data-hero-stagger class="mt-4 text-xs text-ink-muted">
						Tidak perlu kartu kredit. Langsung bisa dicoba dan diedit sebelum ditayangkan.
					</p>
				</div>

				<!-- Right visual: Clean desktop + floating mobile mockup + live order toast -->
				<div class="relative sm:pb-10 lg:col-span-6">
					<div
						aria-hidden="true"
						class="landing-dot-accent pointer-events-none absolute -right-4 -top-5 hidden h-44 w-44 rounded-3xl opacity-75 sm:block"
					></div>

					<div
						data-hero-card
						data-parallax-soft
						class="relative rounded-3xl border border-line bg-tonal p-4 shadow-[var(--shadow-md)] sm:p-5"
					>
						<div class="overflow-hidden rounded-2xl border border-line bg-surface">
							<div class="flex items-center gap-1.5 border-b border-line bg-canvas px-4 py-2.5">
								<span class="h-2.5 w-2.5 rounded-full bg-control/45"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-control/45"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-control/45"></span>
								<span class="ml-3 truncate rounded-md bg-tonal px-2.5 py-0.5 text-[11px] font-medium text-ink-muted">
									lokaweb.id/s/{heroSite?.slug ?? 'kopi-gayo-nusantara'}
								</span>
							</div>
							<div class="relative aspect-[16/10] w-full overflow-hidden">
								<img
									src={heroSite?.spec.hero.imageUrl ?? '/images/showcase/coffee-roastery.webp'}
									alt="Contoh website {heroSite?.spec.business.name ?? 'Kopi Gayo Nusantara'}"
									class="h-full w-full object-cover"
								/>
								<div class="absolute inset-0 bg-gradient-to-t from-[#0f172a]/85 via-[#0f172a]/35 to-transparent"></div>
								<div class="absolute inset-x-0 bottom-0 p-5 text-white">
									<span class="inline-flex rounded-full bg-white/20 px-2.5 py-1 text-[11px] font-medium backdrop-blur-sm">
										{heroSite?.spec.business.location.city ?? 'Takengon'}, {heroSite?.spec.business.location.province ?? 'Aceh'}
									</span>
									<p class="mt-2 text-xl font-semibold leading-tight sm:text-2xl">
										{heroSite?.spec.business.name ?? 'Kopi Gayo Nusantara'}
									</p>
									<p class="mt-1 line-clamp-1 text-xs text-white/85 sm:text-sm">
										{heroSite?.spec.business.tagline ?? 'Arabika dataran tinggi, disangrai segar setiap minggu'}
									</p>
								</div>
							</div>
							<div class="flex items-center justify-between gap-3 px-4 py-3 text-xs">
								<span class="inline-flex items-center gap-1.5 font-medium text-success">
									<span class="h-2 w-2 rounded-full bg-success"></span>
									Buka · Pesan via WhatsApp
								</span>
								<span class="rounded-lg bg-accent px-3 py-1.5 font-semibold text-white">
									Lihat Katalog
								</span>
							</div>
						</div>
					</div>

					<!-- Floating order notification card -->
					<div
						data-hero-float="wa"
						class="mt-4 flex items-center gap-3 rounded-2xl border border-line bg-surface p-3.5 shadow-[var(--shadow-sm)] sm:absolute sm:-bottom-1 sm:left-4 sm:mt-0 sm:max-w-[270px]"
					>
						<span class="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-success-bg text-success">
							<LokaIcon name="whatsapp" class="h-5 w-5" />
						</span>
						<div class="min-w-0">
							<p class="text-xs font-semibold text-ink">Pesanan Baru via WA</p>
							<p class="truncate text-xs text-ink-secondary">2x Kopi Arabika · <span class="tabular-nums font-medium text-ink">Rp156.000</span></p>
						</div>
					</div>

					<!-- Floating phone badge on larger screens -->
					<div
						data-hero-float="qr"
						class="hidden items-center gap-2 rounded-2xl border border-line bg-surface px-3.5 py-2.5 shadow-[var(--shadow-sm)] sm:absolute sm:-right-4 sm:-top-4 sm:flex"
					>
						<LokaIcon name="qr" class="h-4 w-4 text-accent-ink" />
						<span class="text-xs font-medium text-ink">Kartu QR A6 Siap Cetak</span>
					</div>
				</div>
			</div>
		</section>

		<!-- Quick Capability Strip -->
		<section aria-label="Keunggulan utama LokaWeb" class="border-b border-line bg-canvas py-6 sm:py-7">
			<div data-reveal-grid class="mx-auto grid max-w-6xl grid-cols-2 gap-3.5 px-4 sm:px-6 lg:grid-cols-4 lg:gap-4">
				{#each quickHighlights as item (item.title)}
					<div
						data-reveal-item
						class="rounded-2xl border border-line bg-surface px-4 py-3.5 shadow-[var(--shadow-xs)]"
					>
						<p class="text-sm font-semibold text-ink">{item.title}</p>
						<p class="mt-0.5 text-xs leading-relaxed text-ink-secondary">{item.subtitle}</p>
					</div>
				{/each}
			</div>
		</section>

		<!-- Industry Photo Cards (Durable-inspired visual starter strip) -->
		<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
			<div data-reveal-heading class="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-end">
				<div>
					<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
						Usaha apa yang kamu jalankan?
					</h2>
					<p class="mt-2 max-w-xl text-[15px] text-ink-secondary">
						Pilih bidang usahamu agar kami langsung menyiapkan contoh foto, katalog, dan tombol yang paling pas.
					</p>
				</div>
				<a href="/desain" class="inline-flex items-center gap-1.5 text-sm font-semibold text-accent-ink hover:underline">
					Semua desain
					<ArrowRight class="h-4 w-4" aria-hidden="true" />
				</a>
			</div>

			<div data-reveal-grid class="mt-8 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-5">
				{#each industries as ind (ind.key)}
					<a
						data-reveal-item
						href="/mulai?kategori={ind.key}"
						class="group overflow-hidden rounded-2xl border border-line bg-surface transition-[transform,border-color,box-shadow] duration-200 hover:-translate-y-1 hover:border-accent hover:shadow-[var(--shadow-sm)]"
					>
						<div class="aspect-[4/3] overflow-hidden bg-tonal">
							<img
								src={ind.img}
								alt={ind.alt}
								loading="lazy"
								class="h-full w-full object-cover transition-transform duration-300 group-hover:scale-105"
							/>
						</div>
						<div class="p-4">
							<p class="text-[15px] font-semibold text-ink">{ind.label}</p>
							<p class="mt-1 text-xs leading-relaxed text-ink-secondary">{ind.desc}</p>
						</div>
					</a>
				{/each}
			</div>
		</section>

		<!-- Interactive Live Showcase using SiteRenderer mode="showcase" -->
		{#if distinctShowcaseSites.length > 0 && activeSite}
			<section id="contoh" class="border-y border-line bg-tonal/70 py-16 sm:py-20">
				<div class="mx-auto max-w-6xl px-4 sm:px-6">
					<div data-reveal-heading class="max-w-2xl">
						<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
							Coba langsung 9 tata letak website berbeda
						</h2>
						<p class="mt-2 text-[15px] text-ink-secondary">
							Setiap usaha punya gaya tampil yang berbeda. Ganti tab usaha atau ubah gaya katalog di bawah untuk merasakan perbedaannya di laptop maupun ponsel.
						</p>
					</div>

					<!-- Feature disclosure pills -->
					<div class="mt-6 flex flex-wrap gap-2">
						{#each [
							{ id: 'catalog', label: 'Lookbook & Katalog WA' },
							{ id: 'bilingual', label: 'Dwibahasa ID/EN' },
							{ id: 'rfq', label: 'Tab Spek Ekspor (RFQ)' },
							{ id: 'hours', label: 'Tarif Jasa & Jam Buka' }
						] as pill}
							<button
								type="button"
								onclick={() => pickFeature(pill.id as keyof typeof featureNotes)}
								aria-pressed={activeFeature === pill.id}
								class="min-h-[40px] rounded-full border px-4 text-sm font-medium transition-colors {activeFeature === pill.id
									? 'border-accent bg-accent text-white'
									: 'border-line bg-surface text-ink-secondary hover:border-control hover:text-ink'}"
							>
								{pill.label}
							</button>
						{/each}
					</div>

					<p class="mt-3 max-w-2xl text-sm text-ink-secondary">
						<strong class="text-ink">{featureNotes[activeFeature].title}:</strong>
						{featureNotes[activeFeature].desc}
					</p>

					<!-- 6 Distinct Site tabs + viewport switcher -->
					<div class="mt-6 flex flex-wrap items-center justify-between gap-3">
						<div class="flex flex-wrap gap-2">
							{#each distinctShowcaseSites as site, idx (site.id)}
								{@const sLabel = catalogStyleLabel(resolveCatalogStyle(site.spec.design))}
								<button
									type="button"
									onclick={() => selectSite(idx)}
									aria-pressed={selectedIdx === idx}
									class="inline-flex min-h-[40px] items-center gap-2 rounded-xl border px-3 text-xs font-semibold transition-colors {selectedIdx === idx
										? 'border-accent bg-accent-tint text-accent-ink'
										: 'border-line bg-surface text-ink-secondary hover:text-ink'}"
								>
									<span>{site.spec.business.name}</span>
									<span class="rounded-md px-1.5 py-0.5 text-[10px] font-medium {selectedIdx === idx ? 'bg-accent text-white' : 'bg-tonal text-ink-muted'}">
										{sLabel}
									</span>
								</button>
							{/each}
						</div>

						<div class="inline-flex rounded-xl border border-line bg-surface p-1">
							<button
								type="button"
								onclick={() => setViewport('desktop')}
								aria-pressed={viewport === 'desktop'}
								class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium transition-colors {viewport === 'desktop' ? 'bg-tonal text-ink' : 'text-ink-muted hover:text-ink'}"
							>
								<Monitor class="h-3.5 w-3.5" aria-hidden="true" />Desktop
							</button>
							<button
								type="button"
								onclick={() => setViewport('mobile')}
								aria-pressed={viewport === 'mobile'}
								class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium transition-colors {viewport === 'mobile' ? 'bg-tonal text-ink' : 'text-ink-muted hover:text-ink'}"
							>
								<Smartphone class="h-3.5 w-3.5" aria-hidden="true" />Ponsel
							</button>
						</div>
					</div>

					<!-- Live catalog style experiment bar -->
					<div class="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-2xl border border-line bg-surface px-3.5 py-2.5">
						<div class="flex flex-wrap items-center gap-1.5">
							<span class="mr-1 text-[11px] font-semibold text-ink-muted">Coba gaya katalog lain:</span>
							{#each CATALOG_STYLE_META as opt (opt.id)}
								{@const active = effectiveShowcaseCatalog === opt.id}
								<button
									type="button"
									onclick={() => setShowcaseCatalog(opt.id)}
									aria-pressed={active}
									class="min-h-[30px] rounded-full border px-2.5 text-[11px] font-medium transition-colors {active
										? 'border-accent bg-accent text-white'
										: 'border-line bg-canvas text-ink-secondary hover:border-control hover:text-ink'}"
								>
									{opt.shortLabel}
								</button>
							{/each}
						</div>

						<a
							href="/mulai?kategori={activeSite.spec.business.category}&layout={activeSite.spec.design.layoutId}&katalog={effectiveShowcaseCatalog}{activeSite.templateId ? `&desain=${activeSite.templateId}` : ''}"
							class="inline-flex min-h-[32px] shrink-0 items-center gap-1 rounded-xl bg-accent-tint px-3 text-xs font-semibold text-accent-ink hover:bg-accent hover:text-white transition-colors"
						>
							Pakai Gaya Ini
							<ArrowRight class="h-3.5 w-3.5" aria-hidden="true" />
						</a>
					</div>

					<!-- Framed live preview -->
					<div data-reveal-panel class="mt-4 flex justify-center">
						<div
							class="w-full overflow-hidden rounded-2xl border border-line bg-white shadow-[var(--shadow-md)] transition-[max-width] duration-300 ease-out {viewport === 'mobile' ? 'max-w-[390px]' : ''}"
						>
							<div class="flex items-center justify-between gap-2 border-b border-line bg-surface px-4 py-2.5 text-xs text-ink-muted">
								<span class="truncate">lokaweb.id/s/{activeSite.slug}</span>
								<a
									href="/s/{activeSite.slug}"
									class="inline-flex shrink-0 items-center gap-1 font-semibold text-accent-ink hover:underline"
								>
									Buka halaman penuh
									<ExternalLink class="h-3.5 w-3.5" aria-hidden="true" />
								</a>
							</div>
							<div bind:this={showcaseBodyEl} class="max-h-[560px] overflow-y-auto">
								<SiteRenderer
									spec={activeSite.spec}
									mode="showcase"
									slug={activeSite.slug}
									forcedCatalogStyle={previewCatalogOverride ?? undefined}
								/>
							</div>
						</div>
					</div>
				</div>
			</section>
		{/if}

		<!-- Before & After WhatsApp Proof -->
		<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
			<div data-reveal-heading class="mx-auto max-w-2xl text-center">
				<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
					Bandingkan cara lama dan cara rapi
				</h2>
				<p class="mt-2 text-[15px] text-ink-secondary">
					Pelanggan lebih cepat yakin belanja saat harga, foto, dan jam buka tertata dalam satu tautan.
				</p>
			</div>

			<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-2">
				<div data-reveal-item class="rounded-3xl border border-line bg-tonal p-6 sm:p-8">
					<span class="inline-flex rounded-full border border-line bg-surface px-3 py-1 text-[11px] font-semibold uppercase tracking-wider text-ink-muted">
						Sebelum pakai LokaWeb
					</span>
					<h3 class="mt-3 text-lg font-semibold text-ink">Chat menumpuk &amp; pertanyaan berulang</h3>
					<ul class="mt-5 space-y-3 text-[15px] text-ink-secondary">
						<li class="rounded-2xl bg-surface p-3.5 text-sm shadow-[var(--shadow-xs)]">"Kak, daftar harga dan menu lengkapnya ada di mana?"</li>
						<li class="rounded-2xl bg-surface p-3.5 text-sm shadow-[var(--shadow-xs)]">"Masih buka jam segini kak? Alamat pastinya sebelah mana?"</li>
						<li class="rounded-2xl bg-surface p-3.5 text-sm shadow-[var(--shadow-xs)]">"Bisa kirim brosur bahasa Inggris dan MOQ untuk ekspor?"</li>
					</ul>
				</div>

				<div data-reveal-item class="rounded-3xl border border-accent/30 bg-accent-tint/60 p-6 sm:p-8">
					<span class="inline-flex rounded-full bg-accent px-3 py-1 text-[11px] font-semibold uppercase tracking-wider text-white">
						Sesudah pakai LokaWeb
					</span>
					<h3 class="mt-3 text-lg font-semibold text-ink">Satu tautan menjawab semuanya</h3>
					<ul class="mt-5 space-y-3 text-[15px] text-ink">
						<li class="flex items-start gap-3 rounded-2xl border border-line bg-surface p-3.5 text-sm">
							<Check class="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden="true" />
							<span>Foto, harga, dan pilihan satuan tampil rapi di ponsel maupun laptop.</span>
						</li>
						<li class="flex items-start gap-3 rounded-2xl border border-line bg-surface p-3.5 text-sm">
							<Check class="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden="true" />
							<span>Pesanan masuk ke WhatsApp sudah berisi rincian item, jumlah, dan total rupiah.</span>
						</li>
						<li class="flex items-start gap-3 rounded-2xl border border-line bg-surface p-3.5 text-sm">
							<Check class="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden="true" />
							<span>Situs ekspor dilengkapi tombol EN dan formulir penawaran resmi (RFQ).</span>
						</li>
					</ul>
				</div>
			</div>
		</section>

		<!-- 3 Simple Steps with Meta AI Editorial Illustrations -->
		<section id="cara-kerja" class="border-y border-line bg-surface py-16 sm:py-20">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div data-reveal-heading class="max-w-2xl">
					<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
						Tiga langkah sederhana sampai tayang
					</h2>
					<p class="mt-2 text-[15px] text-ink-secondary">
						Tidak perlu menunggu berhari-hari atau membayar mahal jasa pembuatan web.
					</p>
				</div>

				<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-3">
					{#each workflowSteps as item (item.step)}
						<div
							data-reveal-item
							class="group flex flex-col overflow-hidden rounded-3xl border border-line bg-canvas transition-[transform,border-color,box-shadow] duration-200 hover:-translate-y-1 hover:border-control hover:shadow-[var(--shadow-sm)]"
						>
							<div class="landing-illus-frame aspect-[16/10] w-full overflow-hidden border-b border-line bg-tonal">
								<img
									data-illus-img
									src={item.img}
									alt={item.alt}
									width="960"
									height="600"
									loading="lazy"
									class="h-full w-full object-cover transition-transform duration-500 group-hover:scale-[1.03]"
								/>
							</div>
							<div class="flex flex-1 flex-col p-6">
								<div class="flex items-center justify-between">
									<span class="rounded-full bg-tonal px-3 py-1 text-xs font-semibold text-ink-secondary">{item.step}</span>
									<LokaIcon name={item.icon} class="h-5 w-5 text-accent-ink" />
								</div>
								<h3 class="mt-4 text-lg font-semibold text-ink">{item.title}</h3>
								<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">{item.desc}</p>
							</div>
						</div>
					{/each}
				</div>
			</div>
		</section>

		<!-- Real Live Example Directory (6 distinct layout styles) -->
		{#if distinctShowcaseSites.length > 0}
			<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
				<div data-reveal-heading class="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-end">
					<div>
						<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
							Jelajahi contoh situs usaha Nusantara
						</h2>
						<p class="mt-2 text-[15px] text-ink-secondary">
							Kesembilan halaman demo berikut memakai gaya tampilan dan susunan katalog yang berbeda sesuai karakter usahanya.
						</p>
					</div>
				</div>

				<div data-reveal-grid class="mt-8 grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-3">
					{#each distinctShowcaseSites as s (s.id)}
						<a
							data-reveal-item
							href="/s/{s.slug}"
							class="group overflow-hidden rounded-2xl border border-line bg-surface transition-[transform,border-color,box-shadow] duration-200 hover:-translate-y-1 hover:border-accent hover:shadow-[var(--shadow-sm)]"
						>
							<div class="aspect-[16/10] overflow-hidden bg-tonal">
								<img
									src={s.spec.hero.imageUrl}
									alt={s.spec.business.name}
									loading="lazy"
									class="h-full w-full object-cover transition-transform duration-300 group-hover:scale-105"
								/>
							</div>
							<div class="p-5">
								<div class="flex flex-wrap items-center justify-between gap-2 text-xs text-ink-muted">
									<div class="flex flex-wrap items-center gap-1.5">
										<span class="rounded-full bg-tonal px-2.5 py-0.5 font-medium text-ink-secondary">
											{CATEGORY_LABELS[s.spec.business.category] ?? 'UMKM'}
										</span>
										<span class="rounded-full bg-accent-tint px-2.5 py-0.5 font-medium text-accent-ink">
											{catalogStyleLabel(resolveCatalogStyle(s.spec.design))}
										</span>
									</div>
									<span>{s.spec.business.location.city}</span>
								</div>
								<h3 class="mt-2.5 text-lg font-semibold text-ink">{s.spec.business.name}</h3>
								<p class="mt-1 line-clamp-2 text-sm text-ink-secondary">{s.spec.business.tagline}</p>
							</div>
						</a>
					{/each}
				</div>
			</section>
		{/if}

		<!-- Sub-Tema 2 / SDG 8 Impact Section with Flagship Illustration -->
		<section id="dampak" class="border-t border-line bg-surface py-16 sm:py-20">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div class="grid grid-cols-1 items-center gap-8 lg:grid-cols-12 lg:gap-10">
					<div data-reveal-heading class="lg:col-span-6">
						<p class="text-xs font-semibold uppercase tracking-wider text-accent-ink">
							Sub-Tema 2: Economy &amp; Digital Empowerment (SDG 8)
						</p>
						<h2 class="mt-2 text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
							Dampak nyata untuk usaha lokal Indonesia
						</h2>
						<p class="mt-3 text-[15px] leading-relaxed text-ink-secondary">
							Dirancang untuk menjawab tiga kebutuhan utama digitalisasi UMKM: menjangkau pelanggan lokal hingga luar negeri, merapikan pencatatan pesanan, serta menjaga kemudahan pakai dari kota mana pun.
						</p>
						<div class="mt-5 flex flex-wrap gap-2">
							<span class="rounded-full border border-line bg-canvas px-3 py-1 text-xs font-medium text-ink-secondary">
								Pasar Lokal &amp; Ekspor
							</span>
							<span class="rounded-full border border-line bg-canvas px-3 py-1 text-xs font-medium text-ink-secondary">
								Order WA &amp; RFQ
							</span>
							<span class="rounded-full border border-line bg-canvas px-3 py-1 text-xs font-medium text-ink-secondary">
								WIB · WITA · WIT
							</span>
						</div>
					</div>

					<div data-reveal-panel class="lg:col-span-6">
						<div class="landing-illus-frame overflow-hidden rounded-3xl border border-line bg-tonal shadow-[var(--shadow-md)]">
							<div class="aspect-[16/10] overflow-hidden">
								<img
									data-illus-img
									src="/images/landing/sdg8-empowerment.webp"
									alt="Ilustrasi pelaku usaha sangrai kopi, pembuat roti, dan perajin tenun Indonesia terhubung ke pasar digital dan ekspor"
									width="1200"
									height="750"
									loading="lazy"
									class="h-full w-full object-cover"
								/>
							</div>
						</div>
					</div>
				</div>

				<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-3">
					<div
						data-reveal-item
						class="rounded-3xl border border-line bg-canvas p-6 transition-[transform,border-color,box-shadow] duration-200 hover:-translate-y-0.5 hover:border-control hover:shadow-[var(--shadow-xs)]"
					>
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-accent-tint text-accent-ink">
							<LokaIcon name="globe-export" class="h-5 w-5" />
						</span>
						<h3 class="mt-4 text-lg font-semibold text-ink">Memperluas akses pasar</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Etalase publik ringan yang siap ditempel di Instagram, Google Maps, kartu QR meja A6, maupun dikirim ke buyer ekspor dalam bahasa Inggris.
						</p>
					</div>

					<div
						data-reveal-item
						class="rounded-3xl border border-line bg-canvas p-6 transition-[transform,border-color,box-shadow] duration-200 hover:-translate-y-0.5 hover:border-control hover:shadow-[var(--shadow-xs)]"
					>
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-success-bg text-success">
							<LokaIcon name="whatsapp" class="h-5 w-5" />
						</span>
						<h3 class="mt-4 text-lg font-semibold text-ink">Meningkatkan efisiensi operasional</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Keranjang otomatis menyusun rincian pesanan ke WhatsApp dan menampung permintaan penawaran B2B (RFQ) rapi di satu kotak masuk.
						</p>
					</div>

					<div
						data-reveal-item
						class="rounded-3xl border border-line bg-canvas p-6 transition-[transform,border-color,box-shadow] duration-200 hover:-translate-y-0.5 hover:border-control hover:shadow-[var(--shadow-xs)]"
					>
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-tonal text-ink">
							<LokaIcon name="storefront" class="h-5 w-5" />
						</span>
						<h3 class="mt-4 text-lg font-semibold text-ink">Mendorong pertumbuhan ekonomi lokal yang inklusif</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Tanpa coding, ringan untuk jaringan luar Jawa, dan otomatis mengikuti zona waktu lokal WIB, WITA, serta WIT.
						</p>
					</div>
				</div>
			</div>
		</section>

		<!-- Pricing Tiers -->
		<section id="harga" class="border-t border-line bg-tonal/60 py-16 sm:py-20">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div data-reveal-heading class="mx-auto max-w-2xl text-center">
					<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
						Biaya jelas dan terjangkau
					</h2>
					<p class="mt-2 text-[15px] text-ink-secondary">
						Mulai gratis hari ini. Seluruh fitur aktif penuh tanpa biaya selama masa uji coba dan penjurian; skema di bawah adalah model keberlanjutan bisnis jangka panjang.
					</p>
				</div>

				<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 lg:grid-cols-3">
					{#each pricingTiers as tier (tier.name)}
						<div
							data-reveal-item
							class="flex flex-col rounded-3xl border p-6 sm:p-7 {tier.featured ? 'border-accent bg-surface shadow-[var(--shadow-md)]' : 'border-line bg-surface'}"
						>
							<div class="flex items-center justify-between gap-2">
								<h3 class="text-lg font-semibold text-ink">{tier.name}</h3>
								{#if tier.featured}
									<span class="rounded-full bg-accent-tint px-3 py-1 text-xs font-semibold text-accent-ink">Paling Diminati</span>
								{/if}
							</div>
							<p class="mt-2 text-sm text-ink-secondary">{tier.desc}</p>
							<div class="mt-5 flex items-baseline gap-1.5">
								<span class="tabular-nums text-3xl font-semibold text-ink">{tier.price}</span>
								<span class="text-sm text-ink-muted">/ {tier.period}</span>
							</div>
							<ul class="mt-6 flex-1 space-y-3 text-sm text-ink-secondary">
								{#each tier.perks as perk}
									<li class="flex items-start gap-2.5">
										<Check class="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden="true" />
										<span>{perk}</span>
									</li>
								{/each}
							</ul>
							<a
								href={tier.href}
								class="mt-7 inline-flex min-h-[48px] w-full items-center justify-center rounded-2xl text-sm font-semibold transition-colors {tier.featured ? 'bg-accent text-white hover:bg-accent-hover' : 'border border-control bg-surface text-ink hover:bg-tonal'}"
							>
								{tier.cta}
							</a>
						</div>
					{/each}
				</div>
				<p class="mt-6 text-center text-xs text-ink-muted">
					<LokaIcon name="shield" class="mr-1 inline h-4 w-4 text-success" />
					Pada prototipe lomba ini seluruh fitur dapat dicoba gratis tanpa tagihan nyata.
				</p>
			</div>
		</section>

		<!-- Plain-language FAQ -->
		<section class="mx-auto max-w-3xl px-4 py-16 sm:px-6 sm:py-20">
			<h2 data-reveal-heading class="text-center text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
				Pertanyaan yang sering ditanyakan
			</h2>
			<div data-reveal-grid class="mt-8 space-y-3">
				{#each faqs as f (f.q)}
					<details data-reveal-item class="group rounded-2xl border border-line bg-surface px-5 py-4">
						<summary class="flex cursor-pointer list-none items-center justify-between gap-4 text-[15px] font-semibold text-ink">
							<span>{f.q}</span>
							<ChevronDown class="h-4 w-4 shrink-0 text-ink-muted transition-transform group-open:rotate-180" aria-hidden="true" />
						</summary>
						<p class="mt-3 text-[15px] leading-relaxed text-ink-secondary">{f.a}</p>
					</details>
				{/each}
			</div>
		</section>

		<!-- Warm Closing CTA -->
		<section class="border-t border-line bg-surface py-16 sm:py-20">
			<div class="mx-auto max-w-4xl px-4 sm:px-6">
				<div
					data-reveal-panel
					class="rounded-3xl border border-line bg-tonal/70 px-6 py-12 text-center shadow-[var(--shadow-sm)] sm:px-12 sm:py-14"
				>
					<h2 class="text-balance text-2xl font-semibold tracking-tight text-ink sm:text-4xl">
						Siap punya website rapi untuk usahamu hari ini?
					</h2>
					<p class="mx-auto mt-3 max-w-xl text-[16px] text-ink-secondary">
						Mulai dari satu paragraf cerita tentang produkmu. Ubah kapan saja langsung dari ponsel atau laptop.
					</p>
					<div class="mt-7 flex flex-wrap justify-center gap-3">
						<a
							href="/mulai"
							class="inline-flex min-h-[52px] items-center gap-2 rounded-2xl bg-accent px-7 text-[15px] font-semibold text-white shadow-[var(--shadow-sm)] transition-colors hover:bg-accent-hover"
						>
							Buat Website Gratis
							<ArrowRight class="h-4 w-4" aria-hidden="true" />
						</a>
						<a
							href="/masuk"
							class="inline-flex min-h-[52px] items-center rounded-2xl border border-control bg-surface px-6 text-[15px] font-medium text-ink transition-colors hover:bg-canvas"
						>
							Coba Akun Demo UMKM
						</a>
					</div>
				</div>
			</div>
		</section>
	</main>

	<Footer />
</div>
