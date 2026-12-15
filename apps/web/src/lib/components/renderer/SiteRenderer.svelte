<script lang="ts">
	import { ArrowDown, ArrowUp, EyeOff, Flag, Pencil, Plus, ShoppingBag } from 'lucide-svelte';
	import { SECTION_LABELS, SITE_PALETTES, type CatalogStyle, type SectionType, type SiteProduct, type SiteSpec } from '$lib/types/site';
	import { formatRupiah } from '$lib/utils/format';

	const PREVIEW_EDIT_LABELS: Record<SectionType, string> = {
		hero: 'Ganti Judul & Foto',
		catalog: 'Atur Produk & Harga',
		about: 'Ubah Cerita Usaha',
		contact: 'Ubah Jam & WhatsApp',
		highlights: 'Ubah Keunggulan',
		testimonials: 'Ubah Ulasan',
		faq: 'Ubah Tanya Jawab',
		trust: 'Ubah Nomor Izin',
		rfq: 'Ubah Info Ekspor'
	};

	const OPTIONAL_SECTION_TYPES: SectionType[] = ['highlights', 'trust', 'testimonials', 'faq', 'rfq'];

	function sectionHasContent(type: SectionType, currentSpec: SiteSpec): boolean {
		if (type === 'about') return Boolean(currentSpec.business.story.trim());
		if (type === 'highlights') return currentSpec.highlights.length > 0;
		if (type === 'trust') return currentSpec.business.badges.some((b) => b.number.trim().length > 0);
		if (type === 'testimonials') return currentSpec.testimonials.length > 0;
		if (type === 'faq') return currentSpec.faqs.length > 0;
		return true;
	}
	import HeroSection from './HeroSection.svelte';
	import CatalogSection from './CatalogSection.svelte';
	import ContentSections from './ContentSections.svelte';
	import CartAndReportModals from './CartAndReportModals.svelte';

	interface Props {
		spec: SiteSpec;
		mode: 'preview' | 'showcase' | 'live';
		slug?: string | null;
		forcedLang?: 'id' | 'en';
		forcedCatalogStyle?: CatalogStyle;
		selectedSection?: SectionType | null;
		onselectsection?: (type: SectionType) => void;
		onselectproduct?: (productId: string) => void;
		onaddproduct?: () => void;
		onmovesection?: (type: SectionType, delta: -1 | 1) => void;
		onhidesection?: (type: SectionType) => void;
		ontrackwa?: () => void;
	}

	let {
		spec,
		mode,
		slug = null,
		forcedLang,
		forcedCatalogStyle,
		selectedSection = null,
		onselectsection,
		onselectproduct,
		onaddproduct,
		onmovesection,
		onhidesection,
		ontrackwa
	}: Props = $props();

	let internalLang = $state<'id' | 'en'>('id');
	let lang = $derived(forcedLang ?? internalLang);
	let isEn = $derived(lang === 'en');

	let cart = $state<Array<{ product: SiteProduct; qty: number }>>([]);
	let cartOpen = $state(false);
	let reportOpen = $state(false);
	let rfqProduct = $state<SiteProduct | null>(null);

	let palette = $derived(SITE_PALETTES.find((p) => p.id === spec.design.paletteId) ?? SITE_PALETTES[0]);
	let headingFont = $derived(
		spec.design.fontPairing === 'modern'
			? 'var(--font-dm)'
			: spec.design.fontPairing === 'warm'
				? 'var(--font-fraunces)'
				: 'var(--font-serif)'
	);
	let bodyFont = $derived(spec.design.fontPairing === 'modern' ? 'var(--font-dm)' : 'var(--font-sans)');
	let styleVars = $derived(
		`--site-bg:${palette.bg};--site-surface:${palette.surface};--site-surface-alt:${palette.surfaceAlt};--site-ink:${palette.ink};--site-ink-muted:${palette.inkMuted};--site-primary:${palette.primary};--site-primary-ink:${palette.primaryInk};--site-accent:${palette.accent};--site-border:${palette.border};--site-heading-font:${headingFont};--site-body-font:${bodyFont};`
	);

	let totalItems = $derived(cart.reduce((a, b) => a + b.qty, 0));
	let totalAmount = $derived(cart.reduce((a, b) => a + b.product.price * b.qty, 0));
	let visibleSections = $derived(spec.sections.filter((s) => s.visible));
	let centeredHeader = $derived(
		spec.design.layoutId === 'boutique' ||
			spec.design.layoutId === 'artisan' ||
			spec.design.layoutId === 'gallery' ||
			spec.design.layoutId === 'minimal'
	);
	let richFooter = $derived(spec.design.layoutId === 'artisan' || spec.design.layoutId === 'export');

	function addToCart(product: SiteProduct) {
		const idx = cart.findIndex((i) => i.product.id === product.id);
		if (idx >= 0) {
			cart = cart.map((item, i) => (i === idx ? { ...item, qty: item.qty + 1 } : item));
		} else {
			cart = [...cart, { product, qty: 1 }];
		}
	}

	function updateQty(productId: string, delta: number) {
		cart = cart
			.map((i) => (i.product.id === productId ? { ...i, qty: i.qty + delta } : i))
			.filter((i) => i.qty > 0);
	}

	function scrollTo(id: string) {
		document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
	}

	function handleRfq(product: SiteProduct) {
		rfqProduct = product;
		if (spec.sections.some((s) => s.type === 'rfq' && s.visible)) scrollTo('rfq');
		else {
			addToCart(product);
			cartOpen = true;
		}
	}
</script>

<div style={styleVars} class="site-canvas site-preview-frame relative min-h-[420px]">
	<header class="sticky top-0 z-30 border-b backdrop-blur-sm" style="background: color-mix(in srgb, var(--site-bg) 95%, transparent); border-color: var(--site-border);">
		{#if centeredHeader}
			<div class="site-pad-x site-header-centered mx-auto flex h-16 max-w-6xl items-center justify-between gap-4">
				<nav class="site-nav-links items-center gap-5 text-xs font-semibold uppercase tracking-wider" style="color: var(--site-ink-muted);">
					<button type="button" onclick={() => scrollTo('katalog')}>{isEn ? 'Catalog' : 'Katalog'}</button>
					<button type="button" onclick={() => scrollTo('tentang')}>{isEn ? 'Story' : 'Cerita'}</button>
					{#if spec.sections.some((s) => s.type === 'rfq' && s.visible)}
						<button type="button" onclick={() => scrollTo('rfq')}>{isEn ? 'RFQ' : 'Penawaran'}</button>
					{/if}
					<button type="button" onclick={() => scrollTo('kontak')}>{isEn ? 'Contact' : 'Kontak'}</button>
				</nav>

				<span class="site-heading-font truncate text-center text-lg font-semibold tracking-wide" style="color: var(--site-ink);">{spec.business.name}</span>

				<div class="flex shrink-0 items-center justify-end gap-2">
					{#if spec.business.bilingual && !forcedLang}
						<div class="inline-flex rounded-lg border p-0.5 text-xs font-semibold" style="border-color: var(--site-border); background: var(--site-surface);">
							<button type="button" onclick={() => (internalLang = 'id')} class="rounded-md px-2 py-1" style={lang === 'id' ? 'background: var(--site-primary); color: var(--site-primary-ink);' : 'color: var(--site-ink-muted);'}>ID</button>
							<button type="button" onclick={() => (internalLang = 'en')} class="rounded-md px-2 py-1" style={lang === 'en' ? 'background: var(--site-primary); color: var(--site-primary-ink);' : 'color: var(--site-ink-muted);'}>EN</button>
						</div>
					{/if}
					<button
						type="button"
						onclick={() => (cartOpen = true)}
						class="inline-flex min-h-[38px] items-center gap-1.5 rounded-full border px-3 text-xs font-semibold"
						style={totalItems > 0 ? 'background: var(--site-primary); color: var(--site-primary-ink); border-color: var(--site-primary);' : 'background: var(--site-surface); color: var(--site-ink); border-color: var(--site-border);'}
					>
						<ShoppingBag class="h-3.5 w-3.5" aria-hidden="true" />
						<span class="tabular-nums">{totalItems}</span>
					</button>
				</div>
			</div>
		{:else}
			<div class="site-pad-x mx-auto flex h-16 max-w-6xl items-center justify-between gap-4">
				<span class="site-heading-font truncate text-lg font-semibold" style="color: var(--site-ink);">{spec.business.name}</span>

				<nav class="site-nav-links items-center gap-5 text-sm font-medium" style="color: var(--site-ink-muted);">
					<button type="button" onclick={() => scrollTo('katalog')}>{isEn ? 'Catalog' : 'Katalog'}</button>
					<button type="button" onclick={() => scrollTo('tentang')}>{isEn ? 'Story' : 'Tentang'}</button>
					{#if spec.sections.some((s) => s.type === 'rfq' && s.visible)}
						<button type="button" onclick={() => scrollTo('rfq')}>{isEn ? 'RFQ' : 'Penawaran'}</button>
					{/if}
					<button type="button" onclick={() => scrollTo('kontak')}>{isEn ? 'Contact' : 'Kontak'}</button>
				</nav>

				<div class="flex shrink-0 items-center gap-2">
					{#if spec.business.bilingual && !forcedLang}
						<div class="inline-flex rounded-lg border p-0.5 text-xs font-semibold" style="border-color: var(--site-border); background: var(--site-surface);">
							<button type="button" onclick={() => (internalLang = 'id')} class="rounded-md px-2 py-1" style={lang === 'id' ? 'background: var(--site-primary); color: var(--site-primary-ink);' : 'color: var(--site-ink-muted);'}>ID</button>
							<button type="button" onclick={() => (internalLang = 'en')} class="rounded-md px-2 py-1" style={lang === 'en' ? 'background: var(--site-primary); color: var(--site-primary-ink);' : 'color: var(--site-ink-muted);'}>EN</button>
						</div>
					{/if}
					<button
						type="button"
						onclick={() => (cartOpen = true)}
						class="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg border px-3 text-xs font-semibold"
						style={totalItems > 0 ? 'background: var(--site-primary); color: var(--site-primary-ink); border-color: var(--site-primary);' : 'background: var(--site-surface); color: var(--site-ink); border-color: var(--site-border);'}
					>
						<ShoppingBag class="h-3.5 w-3.5" aria-hidden="true" />
						<span class="tabular-nums">{totalItems}</span>
					</button>
				</div>
			</div>
		{/if}
	</header>

	<main>
		{#each visibleSections as section, idx (section.id)}
			{#if mode === 'preview'}
				{@const isSelected = selectedSection === section.type}
				{@const isOptional = OPTIONAL_SECTION_TYPES.includes(section.type)}
				{@const hasContent = sectionHasContent(section.type, spec)}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
				<div
					onclick={(e) => {
						if ((e.target as HTMLElement).closest('button,a,input,select,textarea,summary')) return;
						onselectsection?.(section.type);
					}}
					class="group relative cursor-pointer transition-all {isSelected ? 'ring-2 ring-inset ring-accent/70' : 'hover:ring-2 hover:ring-inset hover:ring-accent/45'}"
				>
					<div
						class="absolute top-2.5 right-2.5 z-20 flex flex-wrap items-center justify-end gap-1.5 opacity-95 transition-opacity lg:opacity-0 lg:group-hover:opacity-100 lg:group-focus-within:opacity-100 {isSelected ? 'lg:!opacity-100' : ''}"
					>
						<button
							type="button"
							onclick={(e) => {
								e.stopPropagation();
								onselectsection?.(section.type);
							}}
							class="inline-flex min-h-[30px] items-center gap-1.5 rounded-full bg-[#2563eb] px-3 py-1 text-[11px] font-semibold text-white shadow-sm hover:bg-[#1d4ed8]"
						>
							<Pencil class="h-3 w-3" aria-hidden="true" />{PREVIEW_EDIT_LABELS[section.type]}
						</button>

						{#if section.type === 'catalog' && onaddproduct}
							<button
								type="button"
								onclick={(e) => {
									e.stopPropagation();
									onaddproduct();
								}}
								class="inline-flex min-h-[30px] items-center gap-1 rounded-full border border-black/15 bg-white px-2.5 py-1 text-[11px] font-semibold text-[#1f2328] shadow-sm hover:bg-[#f3f2ee]"
							>
								<Plus class="h-3 w-3" aria-hidden="true" />Tambah Produk
							</button>
						{/if}

						{#if onmovesection || (isOptional && onhidesection)}
							<div class="hidden items-center rounded-full border border-black/15 bg-white/95 p-0.5 text-[#1f2328] shadow-sm sm:inline-flex">
								{#if onmovesection}
									<button
										type="button"
										disabled={idx === 0}
										onclick={(e) => {
											e.stopPropagation();
											onmovesection(section.type, -1);
										}}
										aria-label="Naikkan bagian {SECTION_LABELS[section.type]}"
										title="Naikkan"
										class="inline-flex h-6 w-6 items-center justify-center rounded-full hover:bg-black/10 disabled:opacity-30"
									>
										<ArrowUp class="h-3 w-3" aria-hidden="true" />
									</button>
									<button
										type="button"
										disabled={idx === visibleSections.length - 1}
										onclick={(e) => {
											e.stopPropagation();
											onmovesection(section.type, 1);
										}}
										aria-label="Turunkan bagian {SECTION_LABELS[section.type]}"
										title="Turunkan"
										class="inline-flex h-6 w-6 items-center justify-center rounded-full hover:bg-black/10 disabled:opacity-30"
									>
										<ArrowDown class="h-3 w-3" aria-hidden="true" />
									</button>
								{/if}
								{#if isOptional && onhidesection}
									<button
										type="button"
										onclick={(e) => {
											e.stopPropagation();
											onhidesection(section.type);
										}}
										aria-label="Sembunyikan bagian {SECTION_LABELS[section.type]}"
										title="Sembunyikan bagian"
										class="inline-flex h-6 w-6 items-center justify-center rounded-full text-[#b91c1c] hover:bg-[#fef2f2]"
									>
										<EyeOff class="h-3 w-3" aria-hidden="true" />
									</button>
								{/if}
							</div>
						{/if}
					</div>

					{#if !hasContent}
						<section class="site-pad-x mx-auto max-w-6xl border-t py-8" style="border-color: var(--site-border);">
							<div class="rounded-2xl border border-dashed px-6 py-8 text-center" style="border-color: var(--site-border); background: var(--site-surface-alt);">
								<p class="text-sm font-medium" style="color: var(--site-ink);">
									Bagian {SECTION_LABELS[section.type]} belum terisi.
								</p>
								<p class="mt-1 text-xs" style="color: var(--site-ink-muted);">
									Klik di sini untuk menambahkan isinya.
								</p>
							</div>
						</section>
					{:else if section.type === 'hero'}
						<HeroSection {spec} {lang} onprimary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'rfq' : 'katalog')} onsecondary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'katalog' : 'kontak')} />
					{:else if section.type === 'catalog'}
						<CatalogSection {spec} {lang} {forcedCatalogStyle} editable={true} onadd={addToCart} onrfq={handleRfq} onselect={onselectproduct} />
					{:else}
						<ContentSections type={section.type} {spec} {lang} {mode} {slug} preselectedProduct={rfqProduct} {ontrackwa} />
					{/if}
				</div>
			{:else if section.type === 'hero'}
				<HeroSection {spec} {lang} onprimary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'rfq' : 'katalog')} onsecondary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'katalog' : 'kontak')} />
			{:else if section.type === 'catalog'}
				<CatalogSection {spec} {lang} {forcedCatalogStyle} editable={false} onadd={addToCart} onrfq={handleRfq} />
			{:else}
				<ContentSections type={section.type} {spec} {lang} {mode} {slug} preselectedProduct={rfqProduct} {ontrackwa} />
			{/if}
		{/each}
	</main>

	<footer
		class="site-pad-x border-t py-8 text-xs"
		style={richFooter
			? 'background: var(--site-primary); color: color-mix(in srgb, var(--site-primary-ink) 82%, transparent); border-color: transparent;'
			: 'border-color: var(--site-border); color: var(--site-ink-muted);'}
	>
		<div class="mx-auto flex max-w-6xl flex-col items-start justify-between gap-3 sm:flex-row sm:items-center">
			<div>
				<p class="font-semibold" style="color: {richFooter ? 'var(--site-primary-ink)' : 'var(--site-ink)'};">&copy; 2026 {spec.business.name}</p>
				<p class="mt-1">{isEn ? `Structured with LokaWeb, reviewed by owner. Updated ${spec.meta.updatedAt}.` : `Disusun dengan bantuan LokaWeb, diperiksa pemilik. Diperbarui ${spec.meta.updatedAt}.`}</p>
			</div>
			<button
				type="button"
				onclick={() => (reportOpen = true)}
				class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border px-3 font-medium"
				style={richFooter
					? 'border-color: color-mix(in srgb, var(--site-primary-ink) 35%, transparent); color: var(--site-primary-ink);'
					: 'border-color: var(--site-border); color: var(--site-ink-muted);'}
			>
				<Flag class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Report site' : 'Laporkan situs'}
			</button>
		</div>
	</footer>

	{#if totalItems > 0}
		<div class="sticky z-20 mx-auto max-w-md px-4 pb-2 {mode === 'preview' ? 'bottom-24' : 'bottom-3'}">
			<button type="button" onclick={() => (cartOpen = true)} class="flex min-h-[52px] w-full items-center justify-between gap-3 rounded-2xl bg-[#15803d] px-5 text-sm font-semibold text-white shadow-[var(--shadow-lg)]">
				<span class="inline-flex items-center gap-2"><ShoppingBag class="h-4 w-4" aria-hidden="true" /><span class="tabular-nums">{totalItems} item</span></span>
				<span class="tabular-nums">{formatRupiah(totalAmount)} &rarr;</span>
			</button>
		</div>
	{/if}

	<CartAndReportModals
		{cartOpen}
		{reportOpen}
		{spec}
		items={cart}
		{lang}
		{mode}
		{slug}
		onupdateqty={updateQty}
		onclearcart={() => (cart = [])}
		onclosecart={() => (cartOpen = false)}
		onclosereport={() => (reportOpen = false)}
		{ontrackwa}
	/>
</div>
