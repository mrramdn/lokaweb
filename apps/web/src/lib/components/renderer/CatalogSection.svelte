<script lang="ts">
	import {
		Check,
		ChevronDown,
		ChevronLeft,
		ChevronRight,
		FileText,
		Flame,
		Pencil,
		Plus,
		RotateCcw,
		Search,
		ShoppingBag,
		SlidersHorizontal,
		Tag,
		X
	} from 'lucide-svelte';
	import {
		isProductBestseller,
		isProductDiscounted,
		productBadgeDisplay,
		resolveCatalogStyle,
		type CatalogStyle,
		type ProductBadge,
		type SiteProduct,
		type SiteSpec
	} from '$lib/types/site';
	import { formatRupiah, stageTiltTransform } from '$lib/utils/format';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';

	interface Props {
		spec: SiteSpec;
		lang: 'id' | 'en';
		editable?: boolean;
		forcedCatalogStyle?: CatalogStyle;
		onadd: (product: SiteProduct) => void;
		onrfq: (product: SiteProduct) => void;
		onselect?: (productId: string) => void;
	}

	let {
		spec,
		lang,
		editable = false,
		forcedCatalogStyle,
		onadd,
		onrfq,
		onselect
	}: Props = $props();

	type HighlightFilter = 'all' | Exclude<ProductBadge, ''>;
	type SortOption = 'default' | 'promo' | 'price_asc' | 'price_desc' | 'name_asc';

	let activeHighlight = $state<HighlightFilter>('all');
	let activeCat = $state('Semua');
	let query = $state('');
	let sortBy = $state<SortOption>('default');
	let filterMenuOpen = $state(false);
	let searchOpen = $state(false);
	let filterMenuEl = $state<HTMLElement | undefined>(undefined);
	let searchInputEl = $state<HTMLInputElement | undefined>(undefined);
	let selected = $state<SiteProduct | null>(null);
	let spotlightIdx = $state(0);
	let spotlightTilt = $state('');
	let carouselEl = $state<HTMLDivElement | null>(null);

	let isEn = $derived(lang === 'en');
	let isExport = $derived(spec.business.mode === 'export_b2b');
	let isService = $derived(spec.business.mode === 'service_local');
	let effectiveCatalogStyle = $derived(
		forcedCatalogStyle && forcedCatalogStyle !== 'auto'
			? forcedCatalogStyle
			: resolveCatalogStyle(spec.design)
	);
	let visibleProducts = $derived(spec.products.filter((p) => !p.hidden));
	let categories = $derived([
		'Semua',
		...Array.from(new Set(visibleProducts.map((p) => p.category).filter(Boolean)))
	]);
	let discountedProducts = $derived(visibleProducts.filter(isProductDiscounted));
	let bestsellerProducts = $derived(visibleProducts.filter(isProductBestseller));
	let highlightPills = $derived(
		[
			{ id: 'diskon' as const, label: isEn ? 'On Sale' : 'Sedang Diskon', count: discountedProducts.length },
			{ id: 'terlaris' as const, label: isEn ? 'Best Seller' : 'Paling Laris', count: bestsellerProducts.length },
			{ id: 'baru' as const, label: isEn ? 'New' : 'Baru', count: visibleProducts.filter((p) => p.badge === 'baru').length },
			{ id: 'terbatas' as const, label: isEn ? 'Limited' : 'Stok Terbatas', count: visibleProducts.filter((p) => p.badge === 'terbatas').length },
			{ id: 'rekomendasi' as const, label: isEn ? 'Featured' : 'Rekomendasi', count: visibleProducts.filter((p) => p.badge === 'rekomendasi').length }
		].filter((x) => x.count > 0)
	);
	let isFiltering = $derived(
		activeHighlight !== 'all' || activeCat !== 'Semua' || query.trim() !== '' || sortBy !== 'default'
	);

	function matchesHighlight(p: SiteProduct, f: HighlightFilter): boolean {
		if (f === 'all') return true;
		if (f === 'diskon') return isProductDiscounted(p);
		if (f === 'terlaris') return isProductBestseller(p);
		return p.badge === f;
	}

	let filtered = $derived.by(() => {
		const q = query.trim().toLowerCase();
		const list = visibleProducts.filter((p) => {
			if (!matchesHighlight(p, activeHighlight)) return false;
			if (activeCat !== 'Semua' && p.category !== activeCat) return false;
			if (!q) return true;
			return (
				p.name.toLowerCase().includes(q) ||
				(p.nameEn ?? '').toLowerCase().includes(q) ||
				p.description.toLowerCase().includes(q) ||
				(p.descriptionEn ?? '').toLowerCase().includes(q) ||
				p.category.toLowerCase().includes(q)
			);
		});
		if (sortBy === 'default') return list;
		const sorted = [...list];
		if (sortBy === 'promo') {
			const rank = (p: SiteProduct) => (isProductDiscounted(p) ? 2 : isProductBestseller(p) ? 1 : 0);
			sorted.sort((a, b) => rank(b) - rank(a));
		} else if (sortBy === 'price_asc') {
			sorted.sort((a, b) => {
				const ap = a.price > 0 ? a.price : Number.MAX_SAFE_INTEGER;
				const bp = b.price > 0 ? b.price : Number.MAX_SAFE_INTEGER;
				return ap - bp;
			});
		} else if (sortBy === 'price_desc') {
			sorted.sort((a, b) => b.price - a.price);
		} else if (sortBy === 'name_asc') {
			sorted.sort((a, b) => a.name.localeCompare(b.name, 'id'));
		}
		return sorted;
	});

	let activeSpotlight = $derived(
		filtered[Math.min(spotlightIdx, Math.max(0, filtered.length - 1))] ?? null
	);

	const SORT_OPTIONS: Array<{ id: SortOption; labelId: string; labelEn: string }> = [
		{ id: 'default', labelId: 'Urutan Toko', labelEn: 'Store Order' },
		{ id: 'promo', labelId: 'Diskon & Terlaris', labelEn: 'Deals & Popular' },
		{ id: 'price_asc', labelId: 'Harga: Termurah', labelEn: 'Price: Low to High' },
		{ id: 'price_desc', labelId: 'Harga: Tertinggi', labelEn: 'Price: High to Low' },
		{ id: 'name_asc', labelId: 'Nama A-Z', labelEn: 'Name A-Z' }
	];

	let showCategoriesInBar = $derived(categories.length > 2);
	let activeAdvancedCount = $derived(
		(showCategoriesInBar && activeHighlight !== 'all' ? 1 : 0) + (sortBy !== 'default' ? 1 : 0)
	);

	function sortLabel(s: SortOption): string {
		const found = SORT_OPTIONS.find((o) => o.id === s) ?? SORT_OPTIONS[0];
		return isEn ? found.labelEn : found.labelId;
	}

	function highlightLabel(h: HighlightFilter): string {
		if (h === 'diskon') return isEn ? 'On Sale' : 'Sedang Diskon';
		if (h === 'terlaris') return isEn ? 'Best Seller' : 'Paling Laris';
		if (h === 'baru') return isEn ? 'New' : 'Baru';
		if (h === 'terbatas') return isEn ? 'Limited' : 'Stok Terbatas';
		if (h === 'rekomendasi') return isEn ? 'Featured' : 'Rekomendasi';
		return isEn ? 'All' : 'Semua';
	}

	function openSearch() {
		searchOpen = true;
		filterMenuOpen = false;
		requestAnimationFrame(() => searchInputEl?.focus());
	}

	function closeSearch() {
		query = '';
		searchOpen = false;
	}

	function handleWindowClick(e: MouseEvent) {
		if (filterMenuOpen && filterMenuEl && !filterMenuEl.contains(e.target as Node)) {
			filterMenuOpen = false;
		}
	}

	function handleWindowKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && filterMenuOpen) {
			filterMenuOpen = false;
		}
	}

	function resetFilters() {
		activeHighlight = 'all';
		activeCat = 'Semua';
		query = '';
		sortBy = 'default';
		spotlightIdx = 0;
		filterMenuOpen = false;
		searchOpen = false;
	}

	function selectHighlight(f: HighlightFilter) {
		activeHighlight = f;
		spotlightIdx = 0;
	}

	function openItem(p: SiteProduct) {
		if (editable && onselect) onselect(p.id);
		else selected = p;
	}

	function triggerPrimaryAction(e: Event, p: SiteProduct) {
		e.stopPropagation();
		if (isExport) onrfq(p);
		else onadd(p);
	}

	function handleCardClick(e: Event, p: SiteProduct) {
		if (!editable || !onselect) return;
		if ((e.target as HTMLElement).closest('button,a,input,select,textarea')) return;
		onselect(p.id);
	}

	function scrollCarousel(dir: -1 | 1) {
		if (!carouselEl) return;
		const step = Math.max(240, carouselEl.clientWidth * 0.72);
		carouselEl.scrollBy({ left: dir * step, behavior: 'smooth' });
	}
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<section
	id="katalog"
	class="site-pad-x mx-auto max-w-6xl border-t py-12"
	style="border-color: var(--site-border); color-scheme: {spec.design.paletteId === 'noir-gallery' ? 'dark' : 'light'};"
>
	{#snippet promoShelf(
		title: string,
		subtitle: string,
		kind: 'diskon' | 'terlaris',
		items: SiteProduct[]
	)}
		<div class="mt-8">
			<div class="flex flex-wrap items-center justify-between gap-2 border-b pb-3" style="border-color: var(--site-border);">
				<div class="flex items-center gap-2.5">
					<span
						class="inline-flex h-8 w-8 items-center justify-center rounded-xl"
						style="background: {kind === 'diskon' ? '#dc2626' : '#b45309'}; color: #ffffff;"
					>
						{#if kind === 'diskon'}
							<Tag class="h-4 w-4" aria-hidden="true" />
						{:else}
							<Flame class="h-4 w-4" aria-hidden="true" />
						{/if}
					</span>
					<div>
						<div class="flex items-center gap-2">
							<h3 class="site-heading-font text-lg font-semibold sm:text-xl" style="color: var(--site-ink);">{title}</h3>
							<span class="rounded-full px-2 py-0.5 tabular-nums text-[11px] font-semibold" style="background: var(--site-surface-alt); color: var(--site-ink);">
								{items.length}
							</span>
						</div>
						<p class="text-xs" style="color: var(--site-ink-muted);">{subtitle}</p>
					</div>
				</div>
				<button
					type="button"
					onclick={() => selectHighlight(kind)}
					class="inline-flex min-h-[34px] items-center rounded-full border px-3 text-xs font-semibold transition-colors hover:opacity-85"
					style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink);"
				>
					{kind === 'diskon' ? (isEn ? 'Filter on sale' : 'Lihat semua diskon') : (isEn ? 'Filter popular' : 'Lihat terlaris')}
				</button>
			</div>

			<div class="site-promo-grid mt-4">
				{#each items as product (product.id)}
					{@const pName = (isEn && product.nameEn) || product.name}
					{@const badge = productBadgeDisplay(product, lang)}
					{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
					<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
					<article
						onclick={(e) => handleCardClick(e, product)}
						class="group/card relative flex overflow-hidden rounded-2xl border transition-shadow hover:shadow-[var(--shadow-sm)] {editable ? 'cursor-pointer hover:ring-2 hover:ring-accent/45' : ''}"
						style="border-color: var(--site-border); background: var(--site-surface);"
					>
						<button type="button" onclick={() => openItem(product)} class="relative h-28 w-28 shrink-0 overflow-hidden text-left" style="background: var(--site-surface-alt);" aria-label={pName}>
							{#if product.imageUrl}
								<img src={product.imageUrl} alt={pName} loading="lazy" class="h-full w-full object-cover transition-transform duration-300 group-hover/card:scale-[1.04]" />
							{/if}
							{#if badge}
								<span
									class="pointer-events-none absolute top-2 left-2 rounded-full px-2 py-0.5 text-[10px] font-bold shadow-sm"
									style="background: {badge.bg}; color: {badge.fg};"
								>
									{badge.text}
								</span>
							{/if}
						</button>
						<div class="flex min-w-0 flex-1 flex-col justify-between p-3.5">
							<div class="min-w-0">
								<div class="flex items-start justify-between gap-2">
									<span class="truncate text-[10px] font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{product.category}</span>
									{#if editable && onselect}
										<button
											type="button"
											onclick={(e) => {
												e.stopPropagation();
												onselect(product.id);
											}}
											aria-label="Ubah {pName}"
											class="inline-flex shrink-0 items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-2 py-0.5 text-[10px] font-semibold text-white hover:bg-[#2563eb]"
										>
											<Pencil class="h-2.5 w-2.5" aria-hidden="true" />Ubah
										</button>
									{/if}
								</div>
								<button type="button" onclick={() => openItem(product)} class="mt-0.5 line-clamp-2 text-left text-sm font-semibold leading-snug hover:underline" style="color: var(--site-ink);">
									{pName}
								</button>
							</div>
							<div class="mt-2 flex flex-wrap items-end justify-between gap-2">
								<div class="min-w-0">
									{#if hasStrike}
										<p class="tabular-nums text-[11px] line-through" style="color: var(--site-ink-muted);">
											{formatRupiah(Number(product.originalPrice ?? 0))}
										</p>
									{/if}
									<p class="tabular-nums whitespace-nowrap text-sm font-bold" style="color: var(--site-ink);">
										{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Quote' : 'Tanya harga'}
									</p>
								</div>
								<button
									type="button"
									disabled={!isExport && !product.available}
									onclick={(e) => triggerPrimaryAction(e, product)}
									class="inline-flex min-h-[34px] shrink-0 items-center gap-1 rounded-full px-3 text-xs font-semibold disabled:opacity-45"
									style="background: var(--site-primary); color: var(--site-primary-ink);"
								>
									{#if isExport}<FileText class="h-3 w-3" aria-hidden="true" />RFQ{:else}<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? (isEn ? 'Book' : 'Pilih') : (isEn ? 'Add' : 'Tambah')}{/if}
								</button>
							</div>
						</div>
					</article>
				{/each}
			</div>
		</div>
	{/snippet}

	{#if effectiveCatalogStyle === 'lookbook' && spec.design.layoutId === 'boutique'}
		<div class="mx-auto max-w-xl text-center">
			<p class="text-[11px] font-semibold uppercase tracking-[0.2em]" style="color: var(--site-primary);">
				{isEn ? 'Browse Collection' : 'Koleksi Pilihan'}
			</p>
			<h2 class="site-heading-font mt-1.5 text-2xl font-medium sm:text-3xl" style="color: var(--site-ink);">
				{isExport ? (isEn ? 'Signature Export Pieces' : 'Produk Unggulan') : (isEn ? 'Signature Pieces' : 'Katalog Lookbook')}
			</h2>
			<p class="mt-1.5 text-sm" style="color: var(--site-ink-muted);">
				{isEn ? 'Tap any item to inspect details or add to your WhatsApp bag.' : 'Ketuk foto untuk melihat detail atau langsung tambah ke keranjang WhatsApp.'}
			</p>
		</div>
	{:else if effectiveCatalogStyle === 'atelier' && (spec.design.layoutId === 'gallery' || spec.design.layoutId === 'minimal')}
		<div class="mx-auto max-w-xl text-center">
			<p class="text-[11px] font-semibold uppercase tracking-[0.22em]" style="color: var(--site-primary);">
				{isEn ? 'Curated Selection' : 'Kurasi Studio'}
			</p>
			<h2 class="site-heading-font mt-2 text-2xl font-normal sm:text-3xl" style="color: var(--site-ink);">
				{spec.design.layoutId === 'minimal'
					? isEn ? 'Crafted Vessels & Pieces' : 'Koleksi Kerajinan & Seduh'
					: isEn ? 'Botanical Archive' : 'Galeri Koleksi'}
			</h2>
			<p class="mt-2 text-sm" style="color: var(--site-ink-muted);">
				{isEn ? 'Select an edition below to read tasting notes or order via WhatsApp.' : 'Pilih edisi di bawah untuk membaca detail bahan atau memesan via WhatsApp.'}
			</p>
		</div>
	{:else}
		<div>
			<h2
				class="site-heading-font text-2xl font-semibold sm:text-3xl {effectiveCatalogStyle === 'hud' ? 'inline-block border-b-4 pb-1 font-bold' : ''}"
				style="color: var(--site-ink); {effectiveCatalogStyle === 'hud' ? 'border-color: var(--site-primary);' : ''}"
			>
				{isService
					? isEn ? 'Our Services' : 'Daftar Layanan & Tarif'
					: isExport
						? isEn ? 'Product Specifications' : 'Spesifikasi & Katalog Ekspor'
						: effectiveCatalogStyle === 'hud'
							? isEn ? 'Ready to Pour & Pantry' : 'Pilihan Kemasan Harian'
							: isEn ? 'Our Catalog' : effectiveCatalogStyle === 'menu' ? 'Daftar Menu' : 'Katalog Produk'}
			</h2>
			<p class="mt-1.5 text-sm" style="color: var(--site-ink-muted);">
				{isExport
					? isEn ? 'Specifications, minimum orders, and HS codes ready for buyer inquiry.' : 'Spesifikasi, MOQ, dan kode HS siap untuk permintaan penawaran.'
					: isEn ? 'Add items and send a clean itemized order directly via WhatsApp.' : 'Pilih produkmu lalu kirim rincian pesanan otomatis ke WhatsApp.'}
			</p>
		</div>
	{/if}

	<!-- Calm Single-Line Customer Filter Toolbar -->
	{#if visibleProducts.length >= 2 || isFiltering}
		<div class="relative z-20 mt-7">
			<div class="site-filter-bar border-b pb-3" style="border-color: var(--site-border);">
				<!-- Left: Borderless text tabs (active only gets primary pill) -->
				<div class="landing-scroll-strip flex min-w-0 flex-1 items-center gap-1 overflow-x-auto" role="group" aria-label={showCategoriesInBar ? (isEn ? 'Filter by category' : 'Filter kategori') : (isEn ? 'Filter by highlight' : 'Filter label produk')}>
					{#if showCategoriesInBar}
						{#each categories as cat (cat)}
							{@const active = activeCat === cat}
							<button
								type="button"
								onclick={() => {
									activeCat = cat;
									spotlightIdx = 0;
								}}
								aria-pressed={active}
								class="min-h-[34px] shrink-0 whitespace-nowrap rounded-full px-3.5 py-1.5 text-xs transition-colors {active ? 'font-semibold' : 'font-medium opacity-80 hover:opacity-100'}"
								style={active
									? 'background: var(--site-primary); color: var(--site-primary-ink);'
									: 'background: transparent; color: var(--site-ink-muted);'}
							>
								{cat === 'Semua' ? (isEn ? 'All' : 'Semua') : cat}
							</button>
						{/each}
					{:else if highlightPills.length > 0}
						<button
							type="button"
							onclick={() => selectHighlight('all')}
							aria-pressed={activeHighlight === 'all'}
							class="min-h-[34px] shrink-0 whitespace-nowrap rounded-full px-3.5 py-1.5 text-xs transition-colors {activeHighlight === 'all' ? 'font-semibold' : 'font-medium opacity-80 hover:opacity-100'}"
							style={activeHighlight === 'all'
								? 'background: var(--site-primary); color: var(--site-primary-ink);'
								: 'background: transparent; color: var(--site-ink-muted);'}
						>
							{isEn ? 'All' : 'Semua'}
						</button>
						{#each highlightPills as pill (pill.id)}
							{@const active = activeHighlight === pill.id}
							<button
								type="button"
								onclick={() => selectHighlight(pill.id)}
								aria-pressed={active}
								class="min-h-[34px] shrink-0 whitespace-nowrap rounded-full px-3.5 py-1.5 text-xs transition-colors {active ? 'font-semibold' : 'font-medium opacity-80 hover:opacity-100'}"
								style={active
									? 'background: var(--site-primary); color: var(--site-primary-ink);'
									: 'background: transparent; color: var(--site-ink-muted);'}
							>
								{pill.label} <span class="tabular-nums opacity-75">· {pill.count}</span>
							</button>
						{/each}
					{/if}
				</div>

				<!-- Right: Expandable Search + Custom Filter & Sort Popover -->
				<div class="flex shrink-0 items-center justify-end gap-2">
					<button
						type="button"
						onclick={() => (searchOpen || query ? closeSearch() : openSearch())}
						aria-expanded={searchOpen || Boolean(query)}
						class="inline-flex min-h-[36px] items-center gap-1.5 rounded-full border px-3 text-xs font-medium transition-colors"
						style={searchOpen || query
							? 'border-color: var(--site-primary); background: var(--site-surface-alt); color: var(--site-ink);'
							: 'border-color: var(--site-border); background: transparent; color: var(--site-ink);'}
					>
						<Search class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
						<span>{isEn ? 'Search' : 'Cari'}</span>
					</button>

					<div class="relative" bind:this={filterMenuEl}>
						<button
							type="button"
							onclick={() => {
								filterMenuOpen = !filterMenuOpen;
								if (filterMenuOpen && !query) searchOpen = false;
							}}
							aria-haspopup="menu"
							aria-expanded={filterMenuOpen}
							class="inline-flex min-h-[36px] items-center gap-1.5 rounded-full border px-3 text-xs font-medium transition-colors"
							style={filterMenuOpen || activeAdvancedCount > 0
								? 'border-color: var(--site-primary); background: var(--site-surface-alt); color: var(--site-ink);'
								: 'border-color: var(--site-border); background: transparent; color: var(--site-ink);'}
						>
							<SlidersHorizontal class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
							<span>{isEn ? 'Filter & Sort' : 'Filter & Urutkan'}</span>
							{#if activeAdvancedCount > 0}
								<span
									class="tabular-nums rounded-full px-1.5 py-0.5 text-[10px] font-bold leading-none"
									style="background: var(--site-primary); color: var(--site-primary-ink);"
								>
									{activeAdvancedCount}
								</span>
							{/if}
							<ChevronDown class="h-3.5 w-3.5 shrink-0 transition-transform {filterMenuOpen ? 'rotate-180' : ''}" aria-hidden="true" />
						</button>

						{#if filterMenuOpen}
							<div
								role="menu"
								aria-label={isEn ? 'Filter and sort catalog' : 'Filter dan urutkan katalog'}
								class="absolute right-0 top-[calc(100%+8px)] z-40 w-[272px] max-w-[calc(100vw-32px)] rounded-2xl border p-3 shadow-[var(--shadow-lg)]"
								style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink);"
							>
								{#if showCategoriesInBar && highlightPills.length > 0}
									<div>
										<p class="text-[11px] font-semibold" style="color: var(--site-ink-muted);">
											{isEn ? 'Product Labels' : 'Label Produk'}
										</p>
										<div class="mt-2 flex flex-wrap gap-1.5">
											<button
												type="button"
												onclick={() => {
													selectHighlight('all');
													filterMenuOpen = false;
												}}
												aria-pressed={activeHighlight === 'all'}
												class="min-h-[32px] rounded-full border px-3 text-xs font-medium transition-colors"
												style={activeHighlight === 'all'
													? 'background: var(--site-primary); color: var(--site-primary-ink); border-color: var(--site-primary);'
													: 'background: var(--site-bg); color: var(--site-ink); border-color: var(--site-border);'}
											>
												{isEn ? 'All' : 'Semua'}
											</button>
											{#each highlightPills as pill (pill.id)}
												{@const active = activeHighlight === pill.id}
												<button
													type="button"
													onclick={() => {
														selectHighlight(pill.id);
														filterMenuOpen = false;
													}}
													aria-pressed={active}
													class="min-h-[32px] rounded-full border px-3 text-xs font-medium transition-colors"
													style={active
														? 'background: var(--site-primary); color: var(--site-primary-ink); border-color: var(--site-primary);'
														: 'background: var(--site-bg); color: var(--site-ink); border-color: var(--site-border);'}
												>
													{pill.label} <span class="tabular-nums opacity-75">({pill.count})</span>
												</button>
											{/each}
										</div>
									</div>
								{/if}

								<div class={showCategoriesInBar && highlightPills.length > 0 ? 'mt-3 border-t pt-3' : ''} style="border-color: var(--site-border);">
									<p class="text-[11px] font-semibold" style="color: var(--site-ink-muted);">
										{isEn ? 'Sort By' : 'Urutkan'}
									</p>
									<div class="mt-1.5 space-y-0.5">
										{#each SORT_OPTIONS as opt (opt.id)}
											{@const active = sortBy === opt.id}
											<button
												type="button"
												role="menuitemradio"
												aria-checked={active}
												onclick={() => {
													sortBy = opt.id;
													spotlightIdx = 0;
													filterMenuOpen = false;
												}}
												class="flex min-h-[34px] w-full items-center justify-between rounded-xl px-2.5 text-left text-xs transition-colors"
												style={active
													? 'background: var(--site-surface-alt); color: var(--site-ink); font-weight: 600;'
													: 'background: transparent; color: var(--site-ink-muted);'}
											>
												<span>{isEn ? opt.labelEn : opt.labelId}</span>
												{#if active}
													<Check class="h-3.5 w-3.5 shrink-0" style="color: var(--site-primary);" aria-hidden="true" />
												{/if}
											</button>
										{/each}
									</div>
								</div>
							</div>
						{/if}
					</div>
				</div>
			</div>

			{#if searchOpen || query}
				<search class="relative mt-3 block">
					<Search class="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2" style="color: var(--site-ink-muted);" aria-hidden="true" />
					<input
						id="catalog-search"
						name="catalogSearch"
						bind:this={searchInputEl}
						type="search"
						bind:value={query}
						aria-label={isEn ? 'Search catalog' : 'Cari produk atau layanan'}
						placeholder={isEn ? 'Search product name or ingredient...' : 'Cari nama produk atau kata kunci...'}
						class="min-h-[40px] w-full rounded-xl border pr-9 pl-10 text-sm"
						style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink);"
					/>
					<button
						type="button"
						onclick={closeSearch}
						aria-label={isEn ? 'Close search' : 'Tutup pencarian'}
						class="absolute top-1/2 right-2 inline-flex h-7 w-7 -translate-y-1/2 items-center justify-center rounded-full hover:opacity-75"
						style="color: var(--site-ink-muted);"
					>
						<X class="h-3.5 w-3.5" aria-hidden="true" />
					</button>
				</search>
			{/if}

			{#if isFiltering}
				<div class="mt-3 flex flex-wrap items-center justify-between gap-2 text-xs" style="color: var(--site-ink-muted);">
					<div class="flex flex-wrap items-center gap-1.5">
						<span>
							{isEn
								? `Showing ${filtered.length} of ${visibleProducts.length}`
								: `Menampilkan ${filtered.length} dari ${visibleProducts.length} produk`}
						</span>
						{#if activeHighlight !== 'all'}
							<button
								type="button"
								onclick={() => selectHighlight('all')}
								class="inline-flex min-h-[24px] items-center gap-1 rounded-full px-2.5 text-[11px] font-medium hover:opacity-80"
								style="background: var(--site-surface-alt); color: var(--site-ink);"
							>
								<span>{highlightLabel(activeHighlight)}</span>
								<X class="h-3 w-3" aria-hidden="true" />
							</button>
						{/if}
						{#if sortBy !== 'default'}
							<button
								type="button"
								onclick={() => {
									sortBy = 'default';
									spotlightIdx = 0;
								}}
								class="inline-flex min-h-[24px] items-center gap-1 rounded-full px-2.5 text-[11px] font-medium hover:opacity-80"
								style="background: var(--site-surface-alt); color: var(--site-ink);"
							>
								<span>{sortLabel(sortBy)}</span>
								<X class="h-3 w-3" aria-hidden="true" />
							</button>
						{/if}
					</div>
					<button
						type="button"
						onclick={resetFilters}
						class="inline-flex min-h-[28px] items-center gap-1 font-semibold hover:underline"
						style="color: var(--site-primary);"
					>
						<RotateCcw class="h-3 w-3" aria-hidden="true" />
						{isEn ? 'Reset' : 'Reset'}
					</button>
				</div>
			{/if}
		</div>
	{/if}

	{#if !isFiltering && (discountedProducts.length > 0 || bestsellerProducts.length > 0)}
		<!-- 3-Tier Merchandising Structure: Top Discounted, Middle Best-Sellers, Bottom All Catalog -->
		{#if discountedProducts.length > 0}
			{@render promoShelf(
				isEn ? 'On Sale Now' : 'Sedang Diskon',
				isEn ? 'Limited price drops ready to order today.' : 'Potongan harga spesial yang sedang aktif saat ini.',
				'diskon',
				discountedProducts
			)}
		{/if}

		{#if bestsellerProducts.length > 0}
			{@render promoShelf(
				isEn ? 'Most Popular' : 'Paling Banyak Dibeli',
				isEn ? 'Customer favorites picked most often via WhatsApp.' : 'Produk pilihan favorit yang paling sering dipesan pelanggan.',
				'terlaris',
				bestsellerProducts
			)}
		{/if}

		<div id="katalog-semua" class="mt-10 flex items-center justify-between gap-2 border-b pb-3" style="border-color: var(--site-border);">
			<div>
				<h3 class="site-heading-font text-lg font-semibold sm:text-xl" style="color: var(--site-ink);">
					{isEn ? 'All Catalog' : 'Semua Katalog'}
				</h3>
				<p class="text-xs" style="color: var(--site-ink-muted);">
					{isEn ? 'Complete list of products and services.' : 'Seluruh daftar produk dan layanan lengkap.'}
				</p>
			</div>
			<span class="rounded-full px-2.5 py-1 tabular-nums text-xs font-semibold" style="background: var(--site-surface-alt); color: var(--site-ink);">
				{visibleProducts.length} {isEn ? 'items' : 'item'}
			</span>
		</div>
	{/if}

	{#if filtered.length === 0}
		<div class="mt-6 rounded-2xl border border-dashed p-8 text-center text-sm" style="border-color: var(--site-border); color: var(--site-ink-muted);">
			<p>{isEn ? 'No matching items found.' : 'Belum ada produk yang sesuai filter atau pencarianmu.'}</p>
			{#if isFiltering}
				<button
					type="button"
					onclick={resetFilters}
					class="mt-3 inline-flex min-h-[38px] items-center gap-1.5 rounded-full border px-4 text-xs font-semibold"
					style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink);"
				>
					<RotateCcw class="h-3.5 w-3.5" aria-hidden="true" />
					{isEn ? 'Show All Products' : 'Tampilkan Semua Produk'}
				</button>
			{/if}
		</div>

	{:else if effectiveCatalogStyle === 'lookbook'}
		<!-- 1. Lookbook 2-Column Portrait Grid even on Mobile (SaintP inspired) -->
		<div class="site-lookbook-grid mt-6">
			{#each filtered as product (product.id)}
				{@const pName = (isEn && product.nameEn) || product.name}
				{@const pBadge = productBadgeDisplay(product, lang)}
				{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
				<article
					onclick={(e) => handleCardClick(e, product)}
					class="group/card relative flex flex-col {editable ? 'cursor-pointer rounded-xl p-1 hover:ring-2 hover:ring-accent/45' : ''}"
				>
					<div class="relative aspect-[4/5] w-full overflow-hidden rounded-xl border" style="background: var(--site-surface-alt); border-color: var(--site-border);">
						{#if pBadge}
							<span
								class="pointer-events-none absolute top-2 left-2 z-10 rounded-full px-2.5 py-0.5 text-[10px] font-bold shadow-sm"
								style="background: {pBadge.bg}; color: {pBadge.fg};"
							>
								{pBadge.text}
							</span>
						{/if}
						{#if editable && onselect}
							<button
								type="button"
								onclick={(e) => {
									e.stopPropagation();
									onselect(product.id);
								}}
								aria-label="Ubah {pName}"
								class="absolute top-2 right-2 z-10 inline-flex items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-2.5 py-1 text-[11px] font-semibold text-white opacity-95 shadow-sm hover:bg-[#2563eb] lg:opacity-0 lg:group-hover/card:opacity-100 lg:group-focus-within/card:opacity-100"
							>
								<Pencil class="h-3 w-3" aria-hidden="true" />Ubah
							</button>
						{/if}
						<button type="button" onclick={() => openItem(product)} class="block h-full w-full text-left" aria-label={pName}>
							{#if product.imageUrl}
								<img src={product.imageUrl} alt={pName} loading="lazy" class="h-full w-full object-cover transition-transform duration-300 group-hover/card:scale-[1.03]" />
							{/if}
						</button>
						<button
							type="button"
							disabled={!isExport && !product.available}
							onclick={(e) => triggerPrimaryAction(e, product)}
							aria-label={isExport ? `Tanya ${pName}` : `Tambah ${pName}`}
							class="absolute right-2 bottom-2 inline-flex h-9 w-9 items-center justify-center rounded-full shadow-md transition-transform hover:scale-105 disabled:opacity-45"
							style="background: var(--site-primary); color: var(--site-primary-ink);"
						>
							{#if isExport}<FileText class="h-4 w-4" aria-hidden="true" />{:else}<Plus class="h-4 w-4" aria-hidden="true" />{/if}
						</button>
					</div>
					<button
						type="button"
						onclick={() => openItem(product)}
						class="mt-2.5 line-clamp-2 text-left text-[13px] font-medium leading-snug hover:underline sm:text-sm"
						style="color: var(--site-ink);"
					>
						{pName}
					</button>
					<div class="mt-0.5 flex flex-wrap items-baseline gap-1.5 tabular-nums text-[13px] sm:text-sm">
						{#if hasStrike}
							<span class="text-xs line-through" style="color: var(--site-ink-muted);">{formatRupiah(Number(product.originalPrice ?? 0))}</span>
						{/if}
						<span class="font-normal" style="color: {hasStrike ? 'var(--site-primary)' : 'var(--site-ink-muted)'};">
							{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Ask for quote' : 'Tanya harga'}
						</span>
					</div>
				</article>
			{/each}
		</div>

	{:else if effectiveCatalogStyle === 'spotlight' && activeSpotlight}
		<!-- 2. Tabbed Photo Selector + Split 3D Tilt Spotlight + Spec Sheet (Vanilla Vieny-Su & Indcocopro inspired) -->
		{@const sName = (isEn && activeSpotlight.nameEn) || activeSpotlight.name}
		{@const sDesc = (isEn && activeSpotlight.descriptionEn) || activeSpotlight.description}
		{@const sBadge = productBadgeDisplay(activeSpotlight, lang)}
		{@const sStrike = activeSpotlight.price > 0 && Number(activeSpotlight.originalPrice ?? 0) > activeSpotlight.price}
		<div class="mt-6 space-y-6">
			<div class="site-spotlight-tabs border-b pb-3" style="border-color: var(--site-border);">
				{#each filtered as item, idx (item.id)}
					{@const tName = (isEn && item.nameEn) || item.name}
					{@const active = item.id === activeSpotlight.id}
					<button
						type="button"
						onclick={() => (spotlightIdx = idx)}
						class="group/tab flex min-w-[126px] shrink-0 snap-start flex-col items-start gap-2 rounded-xl border p-2 text-left transition-colors"
						style={active
							? 'border-color: var(--site-primary); background: var(--site-surface-alt);'
							: 'border-color: var(--site-border); background: var(--site-surface); opacity: 0.84;'}
					>
						{#if item.imageUrl}
							<img src={item.imageUrl} alt={tName} class="aspect-[16/10] w-full rounded-lg object-cover" />
						{/if}
						<span class="line-clamp-1 w-full text-xs font-semibold uppercase tracking-wide" style="color: {active ? 'var(--site-primary)' : 'var(--site-ink)'};">
							{tName}
						</span>
					</button>
				{/each}
			</div>

			<div class="site-spotlight-split">
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div
					class="product-stage-3d group/stage relative overflow-hidden rounded-2xl border shadow-[var(--shadow-sm)]"
					style="border-color: var(--site-border); background: var(--site-surface-alt); transform: {spotlightTilt || 'none'};"
					onpointermove={(e) => (spotlightTilt = stageTiltTransform(e, 5.5))}
					onpointerleave={() => (spotlightTilt = '')}
				>
					{#if editable && onselect}
						<button
							type="button"
							onclick={() => onselect(activeSpotlight.id)}
							aria-label="Ubah {sName}"
							class="absolute top-3 right-3 z-10 inline-flex items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-3 py-1.5 text-xs font-semibold text-white shadow-sm hover:bg-[#2563eb]"
						>
							<Pencil class="h-3.5 w-3.5" aria-hidden="true" />Ubah Produk Ini
						</button>
					{/if}
					<span
						class="absolute top-3 left-3 z-10 rounded-full px-2.5 py-1 text-[11px] font-semibold tabular-nums"
						style="background: var(--site-bg); color: var(--site-ink); border: 1px solid var(--site-border);"
					>
						{String(Math.min(spotlightIdx, filtered.length - 1) + 1).padStart(2, '0')} / {String(filtered.length).padStart(2, '0')}
					</span>
					<button type="button" onclick={() => openItem(activeSpotlight)} class="block w-full text-left" aria-label={sName}>
						{#if activeSpotlight.imageUrl}
							<img src={activeSpotlight.imageUrl} alt={sName} class="aspect-[4/3] w-full object-cover sm:aspect-square" />
						{/if}
					</button>
					{#if filtered.length > 1}
						<div class="absolute right-3 bottom-3 flex items-center gap-1.5">
							<button
								type="button"
								onclick={() => (spotlightIdx = (spotlightIdx - 1 + filtered.length) % filtered.length)}
								aria-label={isEn ? 'Previous product' : 'Produk sebelumnya'}
								class="inline-flex h-9 w-9 items-center justify-center rounded-full border shadow-sm"
								style="background: var(--site-bg); border-color: var(--site-border); color: var(--site-ink);"
							>
								<ChevronLeft class="h-4 w-4" aria-hidden="true" />
							</button>
							<button
								type="button"
								onclick={() => (spotlightIdx = (spotlightIdx + 1) % filtered.length)}
								aria-label={isEn ? 'Next product' : 'Produk berikutnya'}
								class="inline-flex h-9 w-9 items-center justify-center rounded-full border shadow-sm"
								style="background: var(--site-bg); border-color: var(--site-border); color: var(--site-ink);"
							>
								<ChevronRight class="h-4 w-4" aria-hidden="true" />
							</button>
						</div>
					{/if}
				</div>

				<div class="space-y-4">
					<div>
						<div class="flex flex-wrap items-center gap-2">
							<p class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{activeSpotlight.category}</p>
							{#if sBadge}
								<span class="rounded-full px-2.5 py-0.5 text-[10px] font-bold" style="background: {sBadge.bg}; color: {sBadge.fg};">{sBadge.text}</span>
							{/if}
						</div>
						<h3 class="site-heading-font mt-1 text-2xl font-semibold sm:text-3xl" style="color: var(--site-ink);">{sName}</h3>
						{#if sDesc}
							<p class="mt-2.5 text-sm leading-relaxed" style="color: var(--site-ink-muted);">{sDesc}</p>
						{/if}
					</div>

					<dl class="divide-y border-y text-sm" style="border-color: var(--site-border);">
						<div class="flex items-center justify-between gap-4 py-2.5">
							<dt style="color: var(--site-ink-muted);">{isEn ? 'Reference Price' : 'Harga'}</dt>
							<dd class="tabular-nums font-semibold" style="color: var(--site-ink);">
								{#if sStrike}
									<span class="mr-2 text-xs font-normal line-through" style="color: var(--site-ink-muted);">{formatRupiah(Number(activeSpotlight.originalPrice ?? 0))}</span>
								{/if}
								{activeSpotlight.price > 0 ? formatRupiah(activeSpotlight.price) : isEn ? 'Ask for quote' : 'Tanya harga'}
							</dd>
						</div>
						<div class="flex items-center justify-between gap-4 py-2.5">
							<dt style="color: var(--site-ink-muted);">{isEn ? 'Unit / Packaging' : 'Satuan'}</dt>
							<dd class="font-medium" style="color: var(--site-ink);">{[activeSpotlight.unit, activeSpotlight.priceNote].filter(Boolean).join(' · ') || '-'}</dd>
						</div>
						{#if activeSpotlight.moq}
							<div class="flex items-center justify-between gap-4 py-2.5">
								<dt style="color: var(--site-ink-muted);">MOQ</dt>
								<dd class="tabular-nums font-semibold" style="color: var(--site-ink);">{activeSpotlight.moq}</dd>
							</div>
						{/if}
						{#if activeSpotlight.hsCode}
							<div class="flex items-center justify-between gap-4 py-2.5">
								<dt style="color: var(--site-ink-muted);">{isEn ? 'HS Code' : 'Kode HS'}</dt>
								<dd class="tabular-nums font-semibold" style="color: var(--site-ink);">{activeSpotlight.hsCode}</dd>
							</div>
						{/if}
						<div class="flex items-center justify-between gap-4 py-2.5">
							<dt style="color: var(--site-ink-muted);">{isEn ? 'Availability' : 'Ketersediaan'}</dt>
							<dd class="font-medium" style="color: {activeSpotlight.available ? '#15803d' : '#b91c1c'};">
								{activeSpotlight.available ? (isEn ? 'Ready to order' : 'Tersedia') : (isEn ? 'Pre-order' : 'Stok habis')}
							</dd>
						</div>
					</dl>

					<div class="flex flex-wrap gap-3 pt-1">
						<button
							type="button"
							disabled={!isExport && !activeSpotlight.available}
							onclick={(e) => triggerPrimaryAction(e, activeSpotlight)}
							class="inline-flex min-h-[46px] items-center gap-2 rounded-full px-6 text-sm font-semibold disabled:opacity-45"
							style="background: var(--site-primary); color: var(--site-primary-ink);"
						>
							{#if isExport}
								<FileText class="h-4 w-4" aria-hidden="true" />{isEn ? 'Request Quotation' : 'Minta Penawaran RFQ'}
							{:else}
								<ShoppingBag class="h-4 w-4" aria-hidden="true" />{isService ? (isEn ? 'Book Service' : 'Pilih Layanan') : (isEn ? 'Add to Order' : 'Tambah ke Keranjang')}
							{/if}
						</button>
						<button
							type="button"
							onclick={() => openItem(activeSpotlight)}
							class="inline-flex min-h-[46px] items-center rounded-full border px-5 text-sm font-medium"
							style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-surface);"
						>
							{editable ? 'Edit Detail' : isEn ? 'Full Preview' : 'Lihat Detail'}
						</button>
					</div>
				</div>
			</div>
		</div>

	{:else if effectiveCatalogStyle === 'carousel'}
		<!-- 3. Horizontal Snap-Scroll Rail (Telepati.che inspired) -->
		<div class="mt-6 space-y-3">
			<div class="flex items-center justify-between gap-2 text-xs" style="color: var(--site-ink-muted);">
				<span>{filtered.length} {isEn ? 'items · swipe horizontally' : 'item · geser ke samping'}</span>
				<div class="flex items-center gap-1.5">
					<button
						type="button"
						onclick={() => scrollCarousel(-1)}
						aria-label={isEn ? 'Scroll left' : 'Geser kiri'}
						class="inline-flex h-8 w-8 items-center justify-center rounded-full border"
						style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink);"
					>
						<ChevronLeft class="h-4 w-4" aria-hidden="true" />
					</button>
					<button
						type="button"
						onclick={() => scrollCarousel(1)}
						aria-label={isEn ? 'Scroll right' : 'Geser kanan'}
						class="inline-flex h-8 w-8 items-center justify-center rounded-full border"
						style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink);"
					>
						<ChevronRight class="h-4 w-4" aria-hidden="true" />
					</button>
				</div>
			</div>

			<div bind:this={carouselEl} class="site-carousel-track">
				{#each filtered as product (product.id)}
					{@const pName = (isEn && product.nameEn) || product.name}
					{@const pBadge = productBadgeDisplay(product, lang)}
					{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
					<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
					<article
						onclick={(e) => handleCardClick(e, product)}
						class="site-carousel-card group/card relative flex flex-col overflow-hidden rounded-2xl border {editable ? 'cursor-pointer hover:ring-2 hover:ring-accent/45' : ''}"
						style="border-color: var(--site-border); background: var(--site-surface);"
					>
						{#if pBadge}
							<span
								class="pointer-events-none absolute top-2 left-2 z-10 rounded-full px-2.5 py-0.5 text-[10px] font-bold shadow-sm"
								style="background: {pBadge.bg}; color: {pBadge.fg};"
							>
								{pBadge.text}
							</span>
						{:else if product.featured || !product.available}
							<span
								class="absolute top-2 left-2 z-10 rounded-full px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide"
								style="background: var(--site-bg); color: var(--site-ink); border: 1px solid var(--site-border);"
							>
								{!product.available ? (isEn ? 'Sold' : 'Habis') : (isEn ? 'Featured' : 'Unggulan')}
							</span>
						{/if}
						{#if editable && onselect}
							<button
								type="button"
								onclick={(e) => {
									e.stopPropagation();
									onselect(product.id);
								}}
								aria-label="Ubah {pName}"
								class="absolute top-2 right-2 z-10 inline-flex items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-2.5 py-1 text-[11px] font-semibold text-white opacity-95 shadow-sm hover:bg-[#2563eb]"
							>
								<Pencil class="h-3 w-3" aria-hidden="true" />Ubah
							</button>
						{/if}

						<button type="button" onclick={() => openItem(product)} class="block w-full overflow-hidden text-left" aria-label={pName}>
							{#if product.imageUrl}
								<img src={product.imageUrl} alt={pName} loading="lazy" class="aspect-square w-full object-cover transition-transform duration-300 group-hover/card:scale-[1.03]" />
							{/if}
						</button>
						<div class="flex flex-1 flex-col items-center p-4 text-center">
							<span class="text-[10px] font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{product.category}</span>
							<button type="button" onclick={() => openItem(product)} class="mt-1 line-clamp-2 text-sm font-semibold hover:underline" style="color: var(--site-ink);">
								{pName}
							</button>
							<div class="mt-1.5 flex flex-wrap items-baseline justify-center gap-1.5 tabular-nums text-sm">
								{#if hasStrike}
									<span class="text-xs line-through" style="color: var(--site-ink-muted);">{formatRupiah(Number(product.originalPrice ?? 0))}</span>
								{/if}
								<span class="font-medium" style="color: var(--site-ink-muted);">
									{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Ask quote' : 'Tanya harga'}
								</span>
							</div>
							<button
								type="button"
								disabled={!isExport && !product.available}
								onclick={(e) => triggerPrimaryAction(e, product)}
								class="mt-3 inline-flex min-h-[38px] w-full items-center justify-center gap-1.5 rounded-xl text-xs font-semibold disabled:opacity-45"
								style="background: var(--site-primary); color: var(--site-primary-ink);"
							>
								{#if isExport}<FileText class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Inquire' : 'Tanya RFQ'}{:else}<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? (isEn ? 'Book' : 'Pilih') : (isEn ? 'Add' : 'Tambah')}{/if}
							</button>
						</div>
					</article>
				{/each}
			</div>
		</div>

	{:else if effectiveCatalogStyle === 'menu'}
		<!-- 4. Compact Horizontal F&B Menu Rows -->
		<div class="site-menu-grid mt-6">
			{#each filtered as product (product.id)}
				{@const pName = (isEn && product.nameEn) || product.name}
				{@const pDesc = (isEn && product.descriptionEn) || product.description}
				{@const pBadge = productBadgeDisplay(product, lang)}
				{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
				<article
					onclick={(e) => handleCardClick(e, product)}
					class="group/card relative flex items-center gap-3.5 rounded-2xl border p-3 transition-shadow hover:shadow-[var(--shadow-sm)] {editable ? 'cursor-pointer hover:ring-2 hover:ring-accent/45' : ''}"
					style="border-color: var(--site-border); background: var(--site-surface);"
				>
					{#if editable && onselect}
						<button
							type="button"
							onclick={(e) => {
								e.stopPropagation();
								onselect(product.id);
							}}
							aria-label="Ubah {pName}"
							class="absolute top-2 right-2 z-10 inline-flex items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-2 py-0.5 text-[10px] font-semibold text-white opacity-95 lg:opacity-0 lg:group-hover/card:opacity-100"
						>
							<Pencil class="h-2.5 w-2.5" aria-hidden="true" />Ubah
						</button>
					{/if}
					{#if product.imageUrl}
						<button type="button" onclick={() => openItem(product)} class="h-24 w-24 shrink-0 overflow-hidden rounded-xl" aria-label={pName}>
							<img src={product.imageUrl} alt={pName} loading="lazy" class="h-full w-full object-cover" />
						</button>
					{/if}
					<div class="flex min-w-0 flex-1 flex-col">
						<div class="flex flex-wrap items-center gap-1.5">
							<span class="text-[11px] font-semibold uppercase tracking-wide" style="color: var(--site-primary);">{product.category}</span>
							{#if pBadge}
								<span class="rounded-full px-2 py-0.5 text-[10px] font-bold" style="background: {pBadge.bg}; color: {pBadge.fg};">{pBadge.text}</span>
							{/if}
						</div>
						<button type="button" onclick={() => openItem(product)} class="truncate text-left text-[15px] font-semibold hover:underline" style="color: var(--site-ink);">
							{pName}
						</button>
						{#if pDesc}
							<p class="mt-0.5 line-clamp-2 text-xs leading-relaxed" style="color: var(--site-ink-muted);">{pDesc}</p>
						{/if}
						<div class="mt-2.5 flex items-center justify-between gap-2">
							<div class="min-w-0">
								{#if hasStrike}
									<span class="mr-1.5 tabular-nums text-xs line-through" style="color: var(--site-ink-muted);">{formatRupiah(Number(product.originalPrice ?? 0))}</span>
								{/if}
								<span class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">
									{product.price > 0 ? formatRupiah(product.price) : 'Tanya harga'}
								</span>
								<span class="ml-1 text-[11px]" style="color: var(--site-ink-muted);">{product.unit}</span>
							</div>
							<button
								type="button"
								disabled={!isExport && !product.available}
								onclick={(e) => triggerPrimaryAction(e, product)}
								class="inline-flex min-h-[34px] shrink-0 items-center gap-1 rounded-full px-3 text-xs font-semibold disabled:opacity-45"
								style="background: var(--site-primary); color: var(--site-primary-ink);"
							>
								{#if isExport}<FileText class="h-3 w-3" aria-hidden="true" />RFQ{:else}<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? 'Pilih' : 'Tambah'}{/if}
							</button>
						</div>
					</div>
				</article>
			{/each}
		</div>

	{:else if effectiveCatalogStyle === 'list'}
		<!-- 5. Clean Structured Service Pricelist / Tariff Table -->
		<div class="mt-6 divide-y overflow-hidden rounded-2xl border" style="border-color: var(--site-border); background: var(--site-surface);">
			{#each filtered as product (product.id)}
				{@const pName = (isEn && product.nameEn) || product.name}
				{@const pDesc = (isEn && product.descriptionEn) || product.description}
				{@const pBadge = productBadgeDisplay(product, lang)}
				{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
				<article
					onclick={(e) => handleCardClick(e, product)}
					class="group/card relative flex flex-col gap-3 p-4 transition-colors sm:flex-row sm:items-center sm:justify-between sm:px-5 {editable ? 'cursor-pointer hover:bg-black/[0.02]' : ''}"
				>
					<div class="flex min-w-0 items-start gap-3.5 sm:items-center">
						{#if product.imageUrl}
							<button type="button" onclick={() => openItem(product)} class="h-14 w-14 shrink-0 overflow-hidden rounded-xl border" style="border-color: var(--site-border);" aria-label={pName}>
								<img src={product.imageUrl} alt={pName} loading="lazy" class="h-full w-full object-cover" />
							</button>
						{/if}
						<div class="min-w-0">
							<div class="flex flex-wrap items-center gap-2">
								<button type="button" onclick={() => openItem(product)} class="text-left text-base font-semibold hover:underline" style="color: var(--site-ink);">
									{pName}
								</button>
								{#if pBadge}
									<span class="rounded-full px-2.5 py-0.5 text-[10px] font-bold" style="background: {pBadge.bg}; color: {pBadge.fg};">
										{pBadge.text}
									</span>
								{/if}
								{#if product.priceNote}
									<span class="rounded-full px-2.5 py-0.5 text-[11px] font-medium" style="background: var(--site-surface-alt); color: var(--site-primary);">
										{product.priceNote}
									</span>
								{/if}
							</div>
							{#if pDesc}
								<p class="mt-1 text-xs leading-relaxed sm:text-sm" style="color: var(--site-ink-muted);">{pDesc}</p>
							{/if}
						</div>
					</div>

					<div class="flex shrink-0 items-center justify-between gap-3 sm:justify-end">
						<div class="sm:text-right">
							<div class="flex flex-wrap items-baseline gap-1.5 sm:justify-end">
								{#if hasStrike}
									<span class="tabular-nums text-xs line-through" style="color: var(--site-ink-muted);">{formatRupiah(Number(product.originalPrice ?? 0))}</span>
								{/if}
								<p class="tabular-nums text-base font-semibold" style="color: var(--site-ink);">
									{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Ask quote' : 'Tanya harga'}
								</p>
							</div>
							<p class="text-xs" style="color: var(--site-ink-muted);">{product.unit}</p>
						</div>
						{#if editable && onselect}
							<button
								type="button"
								onclick={(e) => {
									e.stopPropagation();
									onselect(product.id);
								}}
								aria-label="Ubah {pName}"
								class="inline-flex min-h-[38px] items-center gap-1 rounded-xl border px-3 text-xs font-semibold hover:opacity-85"
								style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-bg);"
							>
								<Pencil class="h-3.5 w-3.5" aria-hidden="true" />Ubah
							</button>
						{/if}
						<button
							type="button"
							disabled={!isExport && !product.available}
							onclick={(e) => triggerPrimaryAction(e, product)}
							class="inline-flex min-h-[40px] items-center gap-1.5 rounded-xl px-4 text-xs font-semibold disabled:opacity-45"
							style="background: var(--site-primary); color: var(--site-primary-ink);"
						>
							{#if isExport}<FileText class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Inquire' : 'Tanya RFQ'}{:else}<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? (isEn ? 'Book' : 'Pilih') : (isEn ? 'Add' : 'Tambah')}{/if}
						</button>
					</div>
				</article>
			{/each}
		</div>

	{:else if effectiveCatalogStyle === 'hud'}
		<!-- 6. Packaging HUD Overlay Cards (Graza Pantry inspired) -->
		<div class="site-hud-grid mt-6">
			{#each filtered as product (product.id)}
				{@const pName = (isEn && product.nameEn) || product.name}
				{@const pDesc = (isEn && product.descriptionEn) || product.description}
				{@const pBadge = productBadgeDisplay(product, lang)}
				{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
				<article
					onclick={(e) => handleCardClick(e, product)}
					class="group/card relative flex flex-col overflow-hidden rounded-[22px] border transition-shadow hover:shadow-[var(--shadow-sm)] {editable ? 'cursor-pointer hover:ring-2 hover:ring-accent/45' : ''}"
					style="border-color: var(--site-border); background: var(--site-surface);"
				>
					<div class="relative aspect-square w-full overflow-hidden" style="background: var(--site-surface-alt);">
						<button type="button" onclick={() => openItem(product)} class="block h-full w-full text-left" aria-label={pName}>
							{#if product.imageUrl}
								<img src={product.imageUrl} alt={pName} loading="lazy" class="h-full w-full object-cover transition-transform duration-300 group-hover/card:scale-[1.03]" />
							{/if}
						</button>
						<span
							class="pointer-events-none absolute top-3 left-3 z-10 rounded-full border px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide shadow-sm"
							style="background: var(--site-bg); color: var(--site-ink); border-color: var(--site-border);"
						>
							{product.category}
						</span>
						<span
							class="pointer-events-none absolute top-3 right-3 z-10 rounded-full px-3 py-1 tabular-nums text-xs font-bold shadow-sm"
							style="background: var(--site-primary); color: var(--site-primary-ink);"
						>
							{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Quote' : 'Tanya'}
						</span>
						{#if pBadge}
							<span
								class="pointer-events-none absolute bottom-3 left-3 z-10 rounded-full px-2.5 py-1 text-[11px] font-bold shadow-sm"
								style="background: {pBadge.bg}; color: {pBadge.fg};"
							>
								{pBadge.text}
							</span>
						{/if}
						{#if editable && onselect}
							<button
								type="button"
								onclick={(e) => {
									e.stopPropagation();
									onselect(product.id);
								}}
								aria-label="Ubah {pName}"
								class="absolute right-3 bottom-3 z-10 inline-flex items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-2.5 py-1 text-[11px] font-semibold text-white opacity-95 shadow-sm hover:bg-[#2563eb]"
							>
								<Pencil class="h-3 w-3" aria-hidden="true" />Ubah
							</button>
						{/if}
					</div>

					<div class="flex flex-1 flex-col p-5">
						<button type="button" onclick={() => openItem(product)} class="site-heading-font text-left text-lg font-bold leading-snug hover:underline" style="color: var(--site-ink);">
							{pName}
						</button>
						<p class="mt-0.5 text-xs font-medium" style="color: var(--site-ink-muted);">
							{#if hasStrike}
								<span class="mr-1.5 tabular-nums line-through">{formatRupiah(Number(product.originalPrice ?? 0))}</span>
							{/if}
							{[product.unit, product.priceNote].filter(Boolean).join(' · ')}
						</p>
						{#if pDesc}
							<p class="mt-2 line-clamp-2 text-sm leading-relaxed" style="color: var(--site-ink-muted);">{pDesc}</p>
						{/if}
						<button
							type="button"
							disabled={!isExport && !product.available}
							onclick={(e) => triggerPrimaryAction(e, product)}
							class="mt-auto inline-flex min-h-[42px] w-full items-center justify-center gap-1.5 rounded-full px-4 pt-0 text-xs font-semibold transition-transform hover:scale-[1.01] disabled:opacity-45"
							style="margin-top: 1rem; background: var(--site-primary); color: var(--site-primary-ink);"
						>
							{#if isExport}<FileText class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Request Quote' : 'Tanya RFQ'}{:else}<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? (isEn ? 'Book' : 'Pilih Layanan') : (isEn ? 'Add to Bag' : 'Tambah ke Keranjang')}{/if}
						</button>
					</div>
				</article>
			{/each}
		</div>

	{:else if effectiveCatalogStyle === 'atelier'}
		<!-- 7. Studio Matted Atelier Exhibition Cards (Oaken Lab / Kurasu / SukkhaCitta inspired) -->
		{@const isSharpMinimal = spec.design.layoutId === 'minimal'}
		<div class="site-atelier-grid mt-6">
			{#each filtered as product (product.id)}
				{@const pName = (isEn && product.nameEn) || product.name}
				{@const pDesc = (isEn && product.descriptionEn) || product.description}
				{@const pBadge = productBadgeDisplay(product, lang)}
				{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
				<article
					onclick={(e) => handleCardClick(e, product)}
					class="group/card relative flex h-full flex-col border transition-shadow hover:shadow-[var(--shadow-sm)] {isSharpMinimal ? 'rounded-sm' : 'rounded-md'} {editable ? 'cursor-pointer hover:ring-2 hover:ring-accent/45' : ''}"
					style="border-color: var(--site-border); background: var(--site-surface);"
				>
					{#if pBadge}
						<span
							class="pointer-events-none absolute top-4 left-4 z-10 rounded-full px-2.5 py-0.5 text-[10px] font-bold shadow-sm"
							style="background: {pBadge.bg}; color: {pBadge.fg};"
						>
							{pBadge.text}
						</span>
					{/if}
					{#if editable && onselect}
						<button
							type="button"
							onclick={(e) => {
								e.stopPropagation();
								onselect(product.id);
							}}
							aria-label="Ubah {pName}"
							class="absolute top-3.5 right-3.5 z-10 inline-flex items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-2.5 py-1 text-[11px] font-semibold text-white opacity-95 shadow-sm hover:bg-[#2563eb] lg:opacity-0 lg:group-hover/card:opacity-100 lg:group-focus-within/card:opacity-100"
						>
							<Pencil class="h-3 w-3" aria-hidden="true" />Ubah
						</button>
					{/if}
					<div class="p-3 pb-0">
						<button
							type="button"
							onclick={() => openItem(product)}
							class="block w-full overflow-hidden p-2.5 text-left {isSharpMinimal ? 'rounded-sm' : 'rounded'}"
							style="background: #f4f4f1;"
							aria-label={pName}
						>
							{#if product.imageUrl}
								<img src={product.imageUrl} alt={pName} loading="lazy" class="aspect-[4/5] w-full object-cover transition-transform duration-300 group-hover/card:scale-[1.03]" />
							{/if}
						</button>
					</div>
					<div class="flex flex-1 flex-col p-5">
						<span class="text-[10px] font-semibold uppercase tracking-[0.18em]" style="color: var(--site-primary);">
							{product.category}
						</span>
						<button type="button" onclick={() => openItem(product)} class="site-heading-font mt-1.5 text-left text-lg font-normal leading-snug hover:underline" style="color: var(--site-ink);">
							{pName}
						</button>
						{#if pDesc}
							<p class="mt-1.5 mb-4 line-clamp-2 text-xs leading-relaxed" style="color: var(--site-ink-muted);">{pDesc}</p>
						{:else}
							<div class="mb-4"></div>
						{/if}
						<div class="mt-auto flex items-center justify-between gap-3 border-t pt-4" style="border-color: var(--site-border);">
							<div>
								<div class="flex flex-wrap items-baseline gap-1.5">
									{#if hasStrike}
										<span class="tabular-nums text-xs line-through" style="color: var(--site-ink-muted);">{formatRupiah(Number(product.originalPrice ?? 0))}</span>
									{/if}
									<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">
										{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Ask quote' : 'Tanya harga'}
									</p>
								</div>
								<p class="text-[11px]" style="color: var(--site-ink-muted);">{product.unit}</p>
							</div>
							<button
								type="button"
								disabled={!isExport && !product.available}
								onclick={(e) => triggerPrimaryAction(e, product)}
								class="inline-flex min-h-[38px] shrink-0 items-center gap-1.5 px-4 text-xs font-semibold disabled:opacity-45 {isSharpMinimal ? 'rounded-sm' : 'rounded-md'}"
								style="background: var(--site-primary); color: var(--site-primary-ink);"
							>
								{#if isExport}<FileText class="h-3.5 w-3.5" aria-hidden="true" />RFQ{:else}<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? (isEn ? 'Book' : 'Pilih') : (isEn ? 'Add' : 'Tambah')}{/if}
							</button>
						</div>
					</div>
				</article>
			{/each}
		</div>

	{:else}
		<!-- 8. Editorial Bento Grid (Wide Lead Card + Clean Editorial Cards) -->
		<div class="mt-6 {filtered.length >= 3 ? 'site-bento-grid' : 'site-grid-3'}">
			{#each filtered as product, idx (product.id)}
				{@const pName = (isEn && product.nameEn) || product.name}
				{@const pDesc = (isEn && product.descriptionEn) || product.description}
				{@const pBadge = productBadgeDisplay(product, lang)}
				{@const hasStrike = product.price > 0 && Number(product.originalPrice ?? 0) > product.price}
				{@const isLead = filtered.length >= 3 && idx === 0}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
				<article
					onclick={(e) => handleCardClick(e, product)}
					class="group/card relative overflow-hidden rounded-2xl border transition-shadow hover:shadow-[var(--shadow-sm)] {isLead ? 'site-bento-lead site-bento-lead-inner' : 'flex flex-col'} {editable ? 'cursor-pointer hover:ring-2 hover:ring-accent/45' : ''}"
					style="border-color: var(--site-border); background: var(--site-surface);"
				>
					{#if editable && onselect}
						<button
							type="button"
							onclick={(e) => {
								e.stopPropagation();
								onselect(product.id);
							}}
							aria-label="Ubah {pName}"
							class="absolute top-2.5 right-2.5 z-10 inline-flex items-center gap-1 rounded-full border border-white/25 bg-[#1f2328]/90 px-2.5 py-1 text-[11px] font-semibold text-white opacity-95 shadow-sm hover:bg-[#2563eb] lg:opacity-0 lg:group-hover/card:opacity-100 lg:group-focus-within/card:opacity-100"
						>
							<Pencil class="h-3 w-3" aria-hidden="true" />Ubah
						</button>
					{/if}
					{#if product.imageUrl}
						<button type="button" onclick={() => openItem(product)} class="block w-full overflow-hidden text-left {isLead ? 'h-full' : ''}" aria-label={pName}>
							<img src={product.imageUrl} alt={pName} loading="lazy" class="w-full object-cover transition-transform duration-300 hover:scale-[1.02] {isLead ? 'h-full min-h-[220px] aspect-[3/2]' : 'aspect-[3/2]'}" />
						</button>
					{/if}
					<div class="flex flex-1 flex-col p-5 {isLead ? 'justify-between p-6' : ''}">
						<div>
							<div class="flex flex-wrap items-center gap-2">
								<span class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{product.category}</span>
								{#if pBadge}
									<span class="rounded-full px-2.5 py-0.5 text-[10px] font-bold" style="background: {pBadge.bg}; color: {pBadge.fg};">
										{pBadge.text}
									</span>
								{:else if isLead}
									<span class="rounded-full px-2.5 py-0.5 text-[10px] font-semibold" style="background: var(--site-surface-alt); color: var(--site-primary);">
										{isEn ? 'Best Seller' : 'Pilihan Utama'}
									</span>
								{/if}
							</div>
							<button type="button" onclick={() => openItem(product)} class="mt-1.5 text-left font-semibold leading-snug hover:underline {isLead ? 'site-heading-font text-xl' : 'text-base'}" style="color: var(--site-ink);">
								{pName}
							</button>
							{#if pDesc}
								<p class="mt-1.5 text-sm leading-relaxed {isLead ? 'line-clamp-3' : 'line-clamp-2'}" style="color: var(--site-ink-muted);">{pDesc}</p>
							{/if}
							{#if isExport && (product.moq || product.hsCode)}
								<div class="mt-3 flex flex-wrap gap-x-4 gap-y-1 rounded-lg border px-3 py-2 text-xs" style="background: var(--site-surface-alt); border-color: var(--site-border); color: var(--site-ink);">
									{#if product.moq}<span>MOQ: <strong>{product.moq}</strong></span>{/if}
									{#if product.hsCode}<span class="tabular-nums">HS: <strong>{product.hsCode}</strong></span>{/if}
								</div>
							{/if}
						</div>
						<div class="mt-auto flex items-center justify-between gap-3 pt-4">
							<div>
								<div class="flex flex-wrap items-baseline gap-1.5">
									{#if hasStrike}
										<span class="tabular-nums text-xs line-through" style="color: var(--site-ink-muted);">{formatRupiah(Number(product.originalPrice ?? 0))}</span>
									{/if}
									<p class="tabular-nums text-base font-semibold" style="color: var(--site-ink);">
										{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Ask for quote' : 'Tanya harga'}
									</p>
								</div>
								<p class="text-xs" style="color: var(--site-ink-muted);">{[product.unit, product.priceNote].filter(Boolean).join(' · ')}</p>
							</div>
							<button
								type="button"
								disabled={!isExport && !product.available}
								onclick={(e) => triggerPrimaryAction(e, product)}
								class="inline-flex min-h-[40px] shrink-0 items-center gap-1.5 rounded-xl px-3.5 text-xs font-semibold disabled:opacity-45"
								style="background: var(--site-primary); color: var(--site-primary-ink);"
							>
								{#if isExport}<FileText class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Inquire' : 'Tanya RFQ'}{:else}<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? (isEn ? 'Book' : 'Pilih') : (isEn ? 'Add' : 'Tambah')}{/if}
							</button>
						</div>
					</div>
				</article>
			{/each}
		</div>
	{/if}
</section>

<ModalDialog
	open={Boolean(selected)}
	title={selected ? (isEn && selected.nameEn) || selected.name : ''}
	subtitle={selected?.category || ''}
	onclose={() => (selected = null)}
>
	{#if selected}
		{@const modalBadge = productBadgeDisplay(selected, lang)}
		{@const modalStrike = selected.price > 0 && Number(selected.originalPrice ?? 0) > selected.price}
		<div class="space-y-4">
			{#if selected.imageUrl}
				<div class="flex max-h-[340px] items-center justify-center overflow-hidden rounded-xl border border-line bg-tonal">
					<img src={selected.imageUrl} alt={selected.name} class="max-h-[340px] w-full object-contain" />
				</div>
			{/if}
			{#if modalBadge}
				<span class="inline-flex rounded-full px-2.5 py-1 text-xs font-bold" style="background: {modalBadge.bg}; color: {modalBadge.fg};">
					{modalBadge.text}
				</span>
			{/if}
			<div class="flex flex-wrap items-baseline gap-2">
				{#if modalStrike}
					<span class="tabular-nums text-sm text-ink-muted line-through">{formatRupiah(Number(selected.originalPrice ?? 0))}</span>
				{/if}
				<p class="tabular-nums text-xl font-semibold text-ink">{selected.price > 0 ? formatRupiah(selected.price) : isEn ? 'Ask for quote' : 'Tanya harga'} <span class="text-sm font-normal text-ink-secondary">{selected.unit}</span></p>
			</div>
			<p class="text-sm leading-relaxed text-ink-secondary">{(isEn && selected.descriptionEn) || selected.description}</p>
			{#if selected.moq || selected.hsCode}
				<div class="flex flex-wrap gap-3 rounded-xl border border-line bg-tonal px-3.5 py-2.5 text-xs text-ink">
					{#if selected.moq}<span>MOQ: <strong>{selected.moq}</strong></span>{/if}
					{#if selected.hsCode}<span class="tabular-nums">HS: <strong>{selected.hsCode}</strong></span>{/if}
				</div>
			{/if}
		</div>
	{/if}
	{#snippet footer()}
		{#if selected}
			<button type="button" onclick={() => (selected = null)} class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink">{isEn ? 'Close' : 'Tutup'}</button>
			<button
				type="button"
				onclick={() => {
					if (!selected) return;
					if (isExport) onrfq(selected);
					else onadd(selected);
					selected = null;
				}}
				class="inline-flex min-h-[44px] items-center gap-2 rounded-xl bg-accent px-5 text-sm font-semibold text-white"
			>
				{#if isExport}<FileText class="h-4 w-4" aria-hidden="true" />{isEn ? 'Request Quote' : 'Minta Penawaran'}{:else}<ShoppingBag class="h-4 w-4" aria-hidden="true" />{isEn ? 'Add to Order' : 'Tambah ke Keranjang'}{/if}
			</button>
		{/if}
	{/snippet}
</ModalDialog>
