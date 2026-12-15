<script lang="ts">
	import { FileText, Pencil, Plus, Search, ShoppingBag } from 'lucide-svelte';
	import type { SiteProduct, SiteSpec } from '$lib/types/site';
	import { formatRupiah } from '$lib/utils/format';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';

	interface Props {
		spec: SiteSpec;
		lang: 'id' | 'en';
		editable?: boolean;
		onadd: (product: SiteProduct) => void;
		onrfq: (product: SiteProduct) => void;
		onselect?: (productId: string) => void;
	}

	let { spec, lang, editable = false, onadd, onrfq, onselect }: Props = $props();
	let activeCat = $state('Semua');
	let query = $state('');
	let selected = $state<SiteProduct | null>(null);

	let isEn = $derived(lang === 'en');
	let isExport = $derived(spec.business.mode === 'export_b2b' || spec.design.layoutId === 'export');
	let isService = $derived(spec.business.mode === 'service_local' || spec.design.layoutId === 'service');
	let visibleProducts = $derived(spec.products.filter((p) => !p.hidden));
	let categories = $derived(['Semua', ...Array.from(new Set(visibleProducts.map((p) => p.category).filter(Boolean)))]);
	let filtered = $derived(
		visibleProducts.filter((p) => {
			const cOk = activeCat === 'Semua' || p.category === activeCat;
			const q = query.trim().toLowerCase();
			return cOk && (!q || p.name.toLowerCase().includes(q) || p.description.toLowerCase().includes(q));
		})
	);

	function openItem(p: SiteProduct) {
		if (editable && onselect) onselect(p.id);
		else selected = p;
	}
</script>

<section id="katalog" class="site-pad-x mx-auto max-w-6xl border-t py-12" style="border-color: var(--site-border);">
	<div class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h2 class="site-heading-font text-2xl font-semibold sm:text-3xl" style="color: var(--site-ink);">
				{isService ? (isEn ? 'Our Services' : 'Daftar Layanan') : isExport ? (isEn ? 'Export Catalog' : 'Katalog Produk Ekspor') : (isEn ? 'Our Catalog' : 'Katalog Produk')}
			</h2>
			<p class="mt-1.5 text-sm" style="color: var(--site-ink-muted);">
				{isExport
					? isEn ? 'Specifications, minimum orders, and HS codes ready for buyer inquiry.' : 'Spesifikasi, MOQ, dan kode HS siap untuk penawaran.'
					: isEn ? 'Add items and send a clean itemized order directly via WhatsApp.' : 'Pilih produkmu lalu kirim rincian pesanan otomatis ke WhatsApp.'}
			</p>
		</div>
		{#if visibleProducts.length > 4}
			<search class="w-full sm:w-64">
				<div class="relative">
					<Search class="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2" style="color: var(--site-ink-muted);" aria-hidden="true" />
					<input
						type="search"
						bind:value={query}
						placeholder={isEn ? 'Search catalog...' : 'Cari produk...'}
						class="min-h-[44px] w-full rounded-xl border pl-9 pr-3 text-sm"
						style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink);"
					/>
				</div>
			</search>
		{/if}
	</div>

	{#if categories.length > 2}
		<div class="mt-5 flex flex-wrap gap-2">
			{#each categories as cat}
				<button
					type="button"
					onclick={() => (activeCat = cat)}
					class="min-h-[38px] rounded-full border px-4 text-xs font-semibold transition-colors"
					style={activeCat === cat
						? 'background: var(--site-primary); color: var(--site-primary-ink); border-color: var(--site-primary);'
						: 'background: var(--site-surface); color: var(--site-ink); border-color: var(--site-border);'}
				>
					{cat === 'Semua' && isEn ? 'All' : cat}
				</button>
			{/each}
		</div>
	{/if}

	<div class="mt-6 {spec.design.layoutId === 'boutique' || isExport ? 'site-grid-2' : 'site-grid-3'}">
		{#each filtered as product (product.id)}
			{@const pName = (isEn && product.nameEn) || product.name}
			{@const pDesc = (isEn && product.descriptionEn) || product.description}
			<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
			<article
				onclick={(e) => {
					if (!editable || !onselect) return;
					if ((e.target as HTMLElement).closest('button,a,input,select,textarea')) return;
					onselect(product.id);
				}}
				class="group/card relative flex flex-col overflow-hidden rounded-2xl border transition-shadow hover:shadow-[var(--shadow-sm)] {editable ? 'cursor-pointer hover:ring-2 hover:ring-accent/45' : ''}"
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
						class="absolute top-2.5 right-2.5 z-10 inline-flex items-center gap-1 rounded-full bg-[#1f2328]/90 px-2.5 py-1 text-[11px] font-semibold text-white opacity-95 shadow-sm transition-opacity hover:bg-[#2563eb] lg:opacity-0 lg:group-hover/card:opacity-100 lg:group-focus-within/card:opacity-100"
					>
						<Pencil class="h-3 w-3" aria-hidden="true" />Ubah
					</button>
				{/if}
				{#if product.imageUrl}
					<button type="button" onclick={() => openItem(product)} class="block w-full overflow-hidden text-left" aria-label={pName}>
						<img src={product.imageUrl} alt={pName} loading="lazy" class="aspect-[3/2] w-full object-cover transition-transform duration-300 hover:scale-[1.02]" />
					</button>
				{/if}
				<div class="flex flex-1 flex-col p-5">
					<span class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{product.category}</span>
					<button type="button" onclick={() => openItem(product)} class="mt-1.5 text-left text-base font-semibold leading-snug hover:underline" style="color: var(--site-ink);">{pName}</button>
					{#if pDesc}
						<p class="mt-1.5 line-clamp-2 text-sm leading-relaxed" style="color: var(--site-ink-muted);">{pDesc}</p>
					{/if}
					{#if isExport && (product.moq || product.hsCode)}
						<div class="mt-3 flex flex-wrap gap-x-4 gap-y-1 rounded-lg border px-3 py-2 text-xs" style="background: var(--site-surface-alt); border-color: var(--site-border); color: var(--site-ink);">
							{#if product.moq}<span>MOQ: <strong>{product.moq}</strong></span>{/if}
							{#if product.hsCode}<span class="tabular-nums">HS: <strong>{product.hsCode}</strong></span>{/if}
						</div>
					{/if}
					<div class="mt-auto flex items-center justify-between gap-3 pt-4">
						<div>
							<p class="tabular-nums text-base font-semibold" style="color: var(--site-ink);">
								{product.price > 0 ? formatRupiah(product.price) : isEn ? 'Ask for quote' : 'Tanya harga'}
							</p>
							<p class="text-xs" style="color: var(--site-ink-muted);">{[product.unit, product.priceNote].filter(Boolean).join(' · ')}</p>
						</div>
						{#if isExport}
							<button type="button" onclick={() => onrfq(product)} class="inline-flex min-h-[40px] shrink-0 items-center gap-1.5 rounded-xl px-3.5 text-xs font-semibold" style="background: var(--site-primary); color: var(--site-primary-ink);">
								<FileText class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Inquire' : 'Tanya RFQ'}
							</button>
						{:else}
							<button type="button" disabled={!product.available} onclick={() => onadd(product)} class="inline-flex min-h-[40px] shrink-0 items-center gap-1.5 rounded-xl px-3.5 text-xs font-semibold disabled:opacity-45" style="background: var(--site-primary); color: var(--site-primary-ink);">
								<Plus class="h-3.5 w-3.5" aria-hidden="true" />{isService ? (isEn ? 'Book' : 'Pilih') : (isEn ? 'Add' : 'Tambah')}
							</button>
						{/if}
					</div>
				</div>
			</article>
		{/each}
	</div>
</section>

<ModalDialog
	open={Boolean(selected)}
	title={selected ? (isEn && selected.nameEn) || selected.name : ''}
	subtitle={selected?.category || ''}
	onclose={() => (selected = null)}
>
	{#if selected}
		<div class="space-y-4">
			{#if selected.imageUrl}
				<img src={selected.imageUrl} alt={selected.name} class="aspect-[3/2] w-full rounded-xl object-cover" />
			{/if}
			<p class="tabular-nums text-xl font-semibold text-ink">{selected.price > 0 ? formatRupiah(selected.price) : 'Tanya harga'} <span class="text-sm font-normal text-ink-secondary">{selected.unit}</span></p>
			<p class="text-sm leading-relaxed text-ink-secondary">{(isEn && selected.descriptionEn) || selected.description}</p>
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
