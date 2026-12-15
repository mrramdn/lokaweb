<script lang="ts">
	import { Flag, Pencil, ShoppingBag } from 'lucide-svelte';
	import { SITE_PALETTES, type SectionType, type SiteProduct, type SiteSpec } from '$lib/types/site';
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
	import HeroSection from './HeroSection.svelte';
	import CatalogSection from './CatalogSection.svelte';
	import ContentSections from './ContentSections.svelte';
	import CartAndReportModals from './CartAndReportModals.svelte';

	interface Props {
		spec: SiteSpec;
		mode: 'preview' | 'showcase' | 'live';
		slug?: string | null;
		forcedLang?: 'id' | 'en';
		selectedSection?: SectionType | null;
		onselectsection?: (type: SectionType) => void;
		onselectproduct?: (productId: string) => void;
		ontrackwa?: () => void;
	}

	let {
		spec,
		mode,
		slug = null,
		forcedLang,
		selectedSection = null,
		onselectsection,
		onselectproduct,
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
	</header>

	<main>
		{#each visibleSections as section (section.id)}
			{#if mode === 'preview'}
				{@const isSelected = selectedSection === section.type}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
				<div
					onclick={(e) => {
						if ((e.target as HTMLElement).closest('button,a,input,select,textarea,summary')) return;
						onselectsection?.(section.type);
					}}
					class="group relative cursor-pointer transition-all {isSelected ? 'ring-2 ring-inset ring-accent/70' : 'hover:ring-1 hover:ring-inset hover:ring-accent/35'}"
				>
					<button
						type="button"
						onclick={(e) => {
							e.stopPropagation();
							onselectsection?.(section.type);
						}}
						class="absolute top-2.5 right-2.5 z-20 inline-flex items-center gap-1.5 rounded-full px-3 py-1.5 text-[11px] font-semibold text-white shadow-sm transition-opacity {isSelected ? 'bg-[#2563eb] opacity-100' : 'bg-[#1f2328]/90 opacity-0 group-hover:opacity-100'}"
					>
						<Pencil class="h-3 w-3" aria-hidden="true" />{PREVIEW_EDIT_LABELS[section.type]}
					</button>
					{#if section.type === 'hero'}
						<HeroSection {spec} {lang} onprimary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'rfq' : 'katalog')} onsecondary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'katalog' : 'kontak')} />
					{:else if section.type === 'catalog'}
						<CatalogSection {spec} {lang} editable={true} onadd={addToCart} onrfq={handleRfq} onselect={onselectproduct} />
					{:else}
						<ContentSections type={section.type} {spec} {lang} {mode} {slug} preselectedProduct={rfqProduct} {ontrackwa} />
					{/if}
				</div>
			{:else if section.type === 'hero'}
				<HeroSection {spec} {lang} onprimary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'rfq' : 'katalog')} onsecondary={() => scrollTo(spec.business.mode === 'export_b2b' ? 'katalog' : 'kontak')} />
			{:else if section.type === 'catalog'}
				<CatalogSection {spec} {lang} editable={false} onadd={addToCart} onrfq={handleRfq} />
			{:else}
				<ContentSections type={section.type} {spec} {lang} {mode} {slug} preselectedProduct={rfqProduct} {ontrackwa} />
			{/if}
		{/each}
	</main>

	<footer class="site-pad-x mx-auto max-w-6xl border-t py-8 text-xs" style="border-color: var(--site-border); color: var(--site-ink-muted);">
		<div class="flex flex-col items-start justify-between gap-3 sm:flex-row sm:items-center">
			<div>
				<p class="font-semibold" style="color: var(--site-ink);">&copy; 2026 {spec.business.name}</p>
				<p class="mt-1">{isEn ? `Structured with LokaWeb, reviewed by owner. Updated ${spec.meta.updatedAt}.` : `Disusun dengan bantuan LokaWeb, diperiksa pemilik. Diperbarui ${spec.meta.updatedAt}.`}</p>
			</div>
			<button type="button" onclick={() => (reportOpen = true)} class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border px-3 font-medium" style="border-color: var(--site-border); color: var(--site-ink-muted);">
				<Flag class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Report site' : 'Laporkan situs'}
			</button>
		</div>
	</footer>

	{#if totalItems > 0}
		<div class="sticky bottom-3 z-30 mx-auto max-w-md px-4 pb-2">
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
