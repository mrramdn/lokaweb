<script lang="ts">
	import {
		ArrowRight,
		Check,
		CheckCircle2,
		ChevronDown,
		Clock,
		ExternalLink,
		Globe,
		MessageCircle,
		Monitor,
		QrCode,
		ShieldCheck,
		Smartphone,
		Sparkles,
		Store
	} from 'lucide-svelte';
	import type { PageData } from './$types';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import Footer from '$lib/components/ui/Footer.svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import { CATEGORY_LABELS } from '$lib/types/site';

	let { data }: { data: PageData } = $props();

	let showcaseSites = $derived(data.showcaseSites ?? []);
	let selectedIdx = $state(0);
	let viewport = $state<'desktop' | 'mobile'>('desktop');
	let activeFeature = $state<'catalog' | 'bilingual' | 'rfq' | 'hours'>('catalog');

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
			key: 'kerajinan',
			label: 'Kriya & Fashion',
			desc: 'Galeri visual tenang untuk karya lokal.',
			img: '/images/showcase/tenun-craft.webp',
			alt: 'Kain tenun dan kerajinan tangan Nusantara'
		},
		{
			key: 'jasa',
			label: 'Jasa & Studio',
			desc: 'Daftar tarif jelas dan jadwal layanan.',
			img: '/images/showcase/shoe-care.webp',
			alt: 'Studio perawatan sepatu profesional'
		}
	];

	const featureNotes = {
		catalog: {
			title: 'Katalog & Keranjang WhatsApp',
			desc: 'Pembeli tinggal pilih produk, jumlah, dan metode ambil/kirim. Pesan terkirim rapi dengan total otomatis ke WhatsApp usahamu.',
			preferSlug: 'dapur-kue-sari'
		},
		bilingual: {
			title: 'Bahasa Indonesia & Inggris',
			desc: 'Tombol ID / EN langsung aktif di situs eksportir agar buyer luar negeri nyaman membaca spesifikasi dan profil usaha.',
			preferSlug: 'kopi-gayo-nusantara'
		},
		rfq: {
			title: 'Formulir Penawaran Ekspor (RFQ)',
			desc: 'Pembeli B2B dapat mengirim permintaan harga lengkap dengan MOQ, negara tujuan, dan pelabuhan muat langsung ke dasbormu.',
			preferSlug: 'rempah-maluku-jaya'
		},
		hours: {
			title: 'Status Buka Otomatis WIB/WITA/WIT',
			desc: 'Website otomatis menampilkan status buka atau tutup mengikuti zona waktu kotamu agar pembeli tidak bingung.',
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
			a: 'Sama sekali tidak. Kamu cukup menulis cerita singkat seperti mengirim chat WhatsApp atau memilih salah satu desain siap pakai. Semua tulisan, foto, dan warna masih bisa diubah dengan sekali klik.'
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
		const idx = showcaseSites.findIndex((s) => s.slug === featureNotes[key].preferSlug);
		if (idx >= 0) selectedIdx = idx;
	}

	let activeSite = $derived(showcaseSites[selectedIdx] ?? showcaseSites[0] ?? null);
	let heroSite = $derived(
		showcaseSites.find((s) => s.slug === 'kopi-gayo-nusantara') ?? showcaseSites[0] ?? null
	);
</script>

<svelte:head>
	<title>LokaWeb - Buat Website UMKM &amp; Ekspor Tanpa Ribet</title>
	<meta
		name="description"
		content="Builder website sederhana untuk UMKM, jasa lokal, dan eksportir Indonesia. Ceritakan usahamu, pilih desain, langsung jadi katalog WhatsApp dan RFQ siap pakai."
	/>
</svelte:head>

<div class="min-h-screen bg-canvas text-ink">
	<Navbar />

	<main>
		<!-- Hero: Calm 2-column outcome layout inspired by Hostinger ID & Durable -->
		<section class="border-b border-line bg-surface">
			<div class="mx-auto grid max-w-6xl grid-cols-1 items-center gap-12 px-4 py-14 sm:px-6 lg:grid-cols-12 lg:py-20">
				<div class="lg:col-span-6">
					<p class="inline-flex items-center gap-2 rounded-full border border-line bg-tonal px-3.5 py-1.5 text-xs font-semibold text-ink-secondary">
						<Store class="h-3.5 w-3.5 text-accent-ink" aria-hidden="true" />
						Untuk UMKM, Jasa &amp; Ekspor Indonesia
					</p>

					<h1 class="mt-5 text-[2.2rem] font-semibold leading-[1.12] tracking-[-0.03em] text-ink sm:text-[3rem]">
						Bikin Website Usahamu Tanpa Ribet
					</h1>

					<p class="mt-4 max-w-xl text-[17px] leading-relaxed text-ink-secondary">
						Cukup ceritakan jualanmu dalam beberapa kalimat atau pilih desain yang kamu suka. Dalam hitungan detik, katalog produk dan tombol pesan WhatsApp langsung siap dipakai pelanggan.
					</p>

					<ul class="mt-6 space-y-2.5 text-[15px] text-ink">
						<li class="flex items-center gap-2.5">
							<CheckCircle2 class="h-5 w-5 shrink-0 text-success" aria-hidden="true" />
							<span>Tanpa coding, tanpa istilah teknis yang membingungkan</span>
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

					<div class="mt-8 flex flex-wrap items-center gap-3">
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

					<p class="mt-4 text-xs text-ink-muted">
						Tidak perlu kartu kredit. Langsung bisa dicoba dan diedit sebelum ditayangkan.
					</p>
				</div>

				<!-- Right visual: Clean desktop + floating mobile mockup + live order toast -->
				<div class="relative sm:pb-10 lg:col-span-6">
					<div class="rounded-3xl border border-line bg-tonal p-4 shadow-[var(--shadow-md)] sm:p-5">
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
					<div class="mt-4 flex items-center gap-3 rounded-2xl border border-line bg-surface p-3.5 shadow-[var(--shadow-sm)] sm:absolute sm:-bottom-1 sm:left-4 sm:mt-0 sm:max-w-[270px]">
						<span class="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-success-bg text-success">
							<MessageCircle class="h-5 w-5" aria-hidden="true" />
						</span>
						<div class="min-w-0">
							<p class="text-xs font-semibold text-ink">Pesanan Baru via WA</p>
							<p class="truncate text-xs text-ink-secondary">2x Kopi Arabika · <span class="tabular-nums font-medium text-ink">Rp156.000</span></p>
						</div>
					</div>

					<!-- Floating phone badge on larger screens -->
					<div class="hidden items-center gap-2 rounded-2xl border border-line bg-surface px-3.5 py-2.5 shadow-[var(--shadow-sm)] sm:absolute sm:-right-4 sm:-top-4 sm:flex">
						<QrCode class="h-4 w-4 text-accent-ink" aria-hidden="true" />
						<span class="text-xs font-medium text-ink">Kartu QR A6 Siap Cetak</span>
					</div>
				</div>
			</div>
		</section>

		<!-- Industry Photo Cards (Durable-inspired visual starter strip) -->
		<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
			<div class="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-end">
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

			<div class="mt-8 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-5">
				{#each industries as ind (ind.key)}
					<a
						href="/mulai?kategori={ind.key}"
						class="group overflow-hidden rounded-2xl border border-line bg-surface transition-all hover:-translate-y-0.5 hover:border-accent hover:shadow-[var(--shadow-sm)]"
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
		{#if showcaseSites.length > 0 && activeSite}
			<section id="contoh" class="border-y border-line bg-tonal/70 py-16 sm:py-20">
				<div class="mx-auto max-w-6xl px-4 sm:px-6">
					<div class="max-w-2xl">
						<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
							Coba langsung tampilan website jadinya
						</h2>
						<p class="mt-2 text-[15px] text-ink-secondary">
							Klik salah satu fitur atau jenis usaha di bawah. Ini tampilan asli yang nanti dilihat pelangganmu di laptop maupun ponsel.
						</p>
					</div>

					<!-- Feature disclosure pills -->
					<div class="mt-6 flex flex-wrap gap-2">
						{#each [
							{ id: 'catalog', label: 'Keranjang WhatsApp' },
							{ id: 'bilingual', label: 'Dwibahasa ID/EN' },
							{ id: 'rfq', label: 'Penawaran Ekspor (RFQ)' },
							{ id: 'hours', label: 'Status Buka WIB/WITA/WIT' }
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

					<!-- Site tabs + viewport switcher -->
					<div class="mt-6 flex flex-wrap items-center justify-between gap-3">
						<div class="flex flex-wrap gap-2">
							{#each showcaseSites.slice(0, 5) as site, idx (site.id)}
								<button
									type="button"
									onclick={() => (selectedIdx = idx)}
									aria-pressed={selectedIdx === idx}
									class="min-h-[38px] rounded-xl border px-3.5 text-xs font-semibold transition-colors {selectedIdx === idx
										? 'border-accent bg-accent-tint text-accent-ink'
										: 'border-line bg-surface text-ink-secondary hover:text-ink'}"
								>
									{site.spec.business.name}
								</button>
							{/each}
						</div>

						<div class="inline-flex rounded-xl border border-line bg-surface p-1">
							<button
								type="button"
								onclick={() => (viewport = 'desktop')}
								aria-pressed={viewport === 'desktop'}
								class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium {viewport === 'desktop' ? 'bg-tonal text-ink' : 'text-ink-muted hover:text-ink'}"
							>
								<Monitor class="h-3.5 w-3.5" aria-hidden="true" />Desktop
							</button>
							<button
								type="button"
								onclick={() => (viewport = 'mobile')}
								aria-pressed={viewport === 'mobile'}
								class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium {viewport === 'mobile' ? 'bg-tonal text-ink' : 'text-ink-muted hover:text-ink'}"
							>
								<Smartphone class="h-3.5 w-3.5" aria-hidden="true" />Ponsel
							</button>
						</div>
					</div>

					<!-- Framed live preview -->
					<div class="mt-4 flex justify-center">
						<div
							class="w-full overflow-hidden rounded-2xl border border-line bg-white shadow-[var(--shadow-md)] transition-all duration-200 {viewport === 'mobile' ? 'max-w-[390px]' : ''}"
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
							<div class="max-h-[540px] overflow-y-auto">
								<SiteRenderer spec={activeSite.spec} mode="showcase" slug={activeSite.slug} />
							</div>
						</div>
					</div>
				</div>
			</section>
		{/if}

		<!-- Before & After WhatsApp Proof -->
		<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
			<div class="mx-auto max-w-2xl text-center">
				<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
					Bandingkan cara lama dan cara rapi
				</h2>
				<p class="mt-2 text-[15px] text-ink-secondary">
					Pelanggan lebih cepat yakin belanja saat harga, foto, dan jam buka tertata dalam satu tautan.
				</p>
			</div>

			<div class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-2">
				<div class="rounded-3xl border border-line bg-tonal p-6 sm:p-8">
					<p class="text-xs font-semibold uppercase tracking-wider text-ink-muted">Sebelum pakai LokaWeb</p>
					<h3 class="mt-2 text-lg font-semibold text-ink">Chat menumpuk &amp; pertanyaan berulang</h3>
					<ul class="mt-5 space-y-3 text-[15px] text-ink-secondary">
						<li class="rounded-2xl bg-surface p-3.5 text-sm shadow-[var(--shadow-xs)]">"Kak, daftar harga dan menu lengkapnya ada di mana?"</li>
						<li class="rounded-2xl bg-surface p-3.5 text-sm shadow-[var(--shadow-xs)]">"Masih buka jam segini kak? Alamat pastinya sebelah mana?"</li>
						<li class="rounded-2xl bg-surface p-3.5 text-sm shadow-[var(--shadow-xs)]">"Bisa kirim brosur bahasa Inggris dan MOQ untuk ekspor?"</li>
					</ul>
				</div>

				<div class="rounded-3xl border border-accent/30 bg-accent-tint/60 p-6 sm:p-8">
					<p class="text-xs font-semibold uppercase tracking-wider text-accent-ink">Sesudah pakai LokaWeb</p>
					<h3 class="mt-2 text-lg font-semibold text-ink">Satu tautan menjawab semuanya</h3>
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

		<!-- 3 Simple Steps -->
		<section id="cara-kerja" class="border-y border-line bg-surface py-16 sm:py-20">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div class="max-w-2xl">
					<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
						Tiga langkah sederhana sampai tayang
					</h2>
					<p class="mt-2 text-[15px] text-ink-secondary">
						Tidak perlu menunggu berhari-hari atau membayar mahal jasa pembuatan web.
					</p>
				</div>

				<div class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-3">
					{#each [
						{
							step: 'Langkah 1',
							icon: Sparkles,
							title: 'Ceritakan usaha atau pilih desain',
							desc: 'Tulis nama usaha, kota, dan produk yang dijual dalam bahasa sehari-hari. Kategori dan zona waktu terdeteksi otomatis.'
						},
						{
							step: 'Langkah 2',
							icon: Clock,
							title: 'Rapikan foto, harga & warna',
							desc: 'Ganti tulisan langsung di studio yang bersih. Unggah fotomu sendiri atau buat foto baru memakai bantuan AI.'
						},
						{
							step: 'Langkah 3',
							icon: Globe,
							title: 'Tayangkan & bagikan tautan',
							desc: 'Aktifkan alamat lokaweb.id/s/usahamu, cetak kartu QR meja ukuran A6, atau unduh file HTML mandiri.'
						}
					] as item}
						<div class="rounded-3xl border border-line bg-canvas p-6">
							<div class="flex items-center justify-between">
								<span class="rounded-full bg-tonal px-3 py-1 text-xs font-semibold text-ink-secondary">{item.step}</span>
								<item.icon class="h-5 w-5 text-accent-ink" aria-hidden="true" />
							</div>
							<h3 class="mt-5 text-lg font-semibold text-ink">{item.title}</h3>
							<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">{item.desc}</p>
						</div>
					{/each}
				</div>
			</div>
		</section>

		<!-- Real Live Example Directory -->
		{#if showcaseSites.length > 0}
			<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
				<div class="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-end">
					<div>
						<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
							Jelajahi contoh situs usaha Nusantara
						</h2>
						<p class="mt-2 text-[15px] text-ink-secondary">
							Seluruh halaman demo berikut aktif dan dapat diuji fitur keranjang WhatsApp maupun RFQ-nya.
						</p>
					</div>
				</div>

				<div class="mt-8 grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-3">
					{#each showcaseSites.slice(0, 6) as s (s.id)}
						<a
							href="/s/{s.slug}"
							class="group overflow-hidden rounded-2xl border border-line bg-surface transition-all hover:-translate-y-0.5 hover:border-accent hover:shadow-[var(--shadow-sm)]"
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
								<div class="flex items-center justify-between gap-2 text-xs text-ink-muted">
									<span class="rounded-full bg-tonal px-2.5 py-0.5 font-medium text-ink-secondary">
										{CATEGORY_LABELS[s.spec.business.category] ?? 'UMKM'}
									</span>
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

		<!-- Sub-Tema 2 / SDG 8 Impact Section -->
		<section id="dampak" class="border-t border-line bg-surface py-16 sm:py-20">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div class="max-w-2xl">
					<p class="text-xs font-semibold uppercase tracking-wider text-accent-ink">
						Sub-Tema 2: Economy &amp; Digital Empowerment (SDG 8)
					</p>
					<h2 class="mt-2 text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
						Dampak nyata untuk usaha lokal Indonesia
					</h2>
					<p class="mt-2 text-[15px] text-ink-secondary">
						Dirancang untuk menjawab tiga kebutuhan utama digitalisasi UMKM tanpa mengorbankan kesederhanaan.
					</p>
				</div>

				<div class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-3">
					<div class="rounded-3xl border border-line bg-canvas p-6">
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-accent-tint text-accent-ink">
							<Globe class="h-5 w-5" aria-hidden="true" />
						</span>
						<h3 class="mt-4 text-lg font-semibold text-ink">Memperluas akses pasar</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Etalase publik ringan yang siap ditempel di Instagram, Google Maps, kartu QR meja A6, maupun dikirim ke buyer ekspor dalam bahasa Inggris.
						</p>
					</div>

					<div class="rounded-3xl border border-line bg-canvas p-6">
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-success-bg text-success">
							<MessageCircle class="h-5 w-5" aria-hidden="true" />
						</span>
						<h3 class="mt-4 text-lg font-semibold text-ink">Meningkatkan efisiensi operasional</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Keranjang otomatis menyusun rincian pesanan ke WhatsApp dan menampung permintaan penawaran B2B (RFQ) rapi di satu kotak masuk.
						</p>
					</div>

					<div class="rounded-3xl border border-line bg-canvas p-6">
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-tonal text-ink">
							<Store class="h-5 w-5" aria-hidden="true" />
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
				<div class="mx-auto max-w-2xl text-center">
					<h2 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
						Biaya jelas dan terjangkau
					</h2>
					<p class="mt-2 text-[15px] text-ink-secondary">
						Mulai gratis hari ini. Seluruh fitur aktif penuh tanpa biaya selama masa uji coba dan penjurian; skema di bawah adalah model keberlanjutan bisnis jangka panjang.
					</p>
				</div>

				<div class="mt-10 grid grid-cols-1 gap-6 lg:grid-cols-3">
					{#each pricingTiers as tier (tier.name)}
						<div class="flex flex-col rounded-3xl border p-6 sm:p-7 {tier.featured ? 'border-accent bg-surface shadow-[var(--shadow-md)]' : 'border-line bg-surface'}">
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
					<ShieldCheck class="mr-1 inline h-3.5 w-3.5 text-success" aria-hidden="true" />
					Pada prototipe lomba ini seluruh fitur dapat dicoba gratis tanpa tagihan nyata.
				</p>
			</div>
		</section>

		<!-- Plain-language FAQ -->
		<section class="mx-auto max-w-3xl px-4 py-16 sm:px-6 sm:py-20">
			<h2 class="text-center text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
				Pertanyaan yang sering ditanyakan
			</h2>
			<div class="mt-8 space-y-3">
				{#each faqs as f (f.q)}
					<details class="group rounded-2xl border border-line bg-surface px-5 py-4">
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
			<div class="mx-auto max-w-3xl px-4 text-center sm:px-6">
				<h2 class="text-balance text-2xl font-semibold tracking-tight text-ink sm:text-4xl">
					Siap punya website rapi untuk usahamu hari ini?
				</h2>
				<p class="mx-auto mt-3 max-w-xl text-[16px] text-ink-secondary">
					Mulai dari satu paragraf cerita tentang produkmu. Ubah kapan saja langsung dari ponsel atau laptop.
				</p>
				<div class="mt-7 flex flex-wrap justify-center gap-3">
					<a
						href="/mulai"
						class="inline-flex min-h-[52px] items-center gap-2 rounded-2xl bg-accent px-7 text-[15px] font-semibold text-white shadow-[var(--shadow-sm)] hover:bg-accent-hover"
					>
						Buat Website Gratis
						<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</a>
					<a
						href="/masuk"
						class="inline-flex min-h-[52px] items-center rounded-2xl border border-control bg-surface px-6 text-[15px] font-medium text-ink hover:bg-tonal"
					>
						Coba Akun Demo UMKM
					</a>
				</div>
			</div>
		</section>
	</main>

	<Footer />
</div>
