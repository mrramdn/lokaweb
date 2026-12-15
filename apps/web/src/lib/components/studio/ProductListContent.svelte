<script lang="ts">
	import { AlertTriangle, Eye, EyeOff, Pencil, Plus, Trash2 } from 'lucide-svelte';
	import { productBadgeDisplay, type SiteProduct, type SiteSpec } from '$lib/types/site';
	import { formatRupiah } from '$lib/utils/format';

	interface Props {
		spec: SiteSpec;
		onadd: () => void;
		onedit: (prod: SiteProduct) => void;
		ontogglehidden: (prod: SiteProduct) => void;
		ondelete: (prod: SiteProduct) => void;
	}

	let { spec, onadd, onedit, ontogglehidden, ondelete }: Props = $props();

	let unpricedVisibleCount = $derived(
		spec.business.mode === 'export_b2b'
			? 0
			: spec.products.filter((p) => !p.hidden && p.price <= 0).length
	);
</script>

<div class="space-y-4">
	<button
		type="button"
		onclick={onadd}
		class="inline-flex min-h-[46px] w-full items-center justify-center gap-2 rounded-xl bg-accent px-4 text-sm font-semibold text-white hover:bg-accent-hover"
	>
		<Plus class="h-4 w-4" aria-hidden="true" />Tambah Produk / Jasa
	</button>

	{#if unpricedVisibleCount > 0}
		<div class="flex items-start gap-2.5 rounded-xl border border-warning/35 bg-warning-bg p-3 text-xs text-ink">
			<AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden="true" />
			<p class="leading-relaxed">
				Ada <strong class="tabular-nums">{unpricedVisibleCount}</strong> produk belum punya harga. Isi harga atau sembunyikan sementara agar siap tayang.
			</p>
		</div>
	{/if}

	<div class="flex items-center justify-between px-0.5">
		<p class="text-xs text-ink-muted">Daftar katalog (<strong class="tabular-nums text-ink">{spec.products.length}</strong> item)</p>
		<p class="text-[11px] text-ink-muted">Ketuk ikon mata untuk sembunyikan</p>
	</div>

	{#if spec.products.length === 0}
		<div class="rounded-2xl border border-dashed border-control bg-canvas px-4 py-8 text-center">
			<p class="text-sm font-medium text-ink">Belum ada produk atau jasa</p>
			<p class="mt-1 text-xs text-ink-muted">Tambahkan minimal 1 item supaya pelanggan bisa langsung memesan lewat WhatsApp.</p>
		</div>
	{:else}
		<ul class="space-y-2.5">
			{#each spec.products as prod (prod.id)}
				{@const needsPrice = spec.business.mode !== 'export_b2b' && !prod.hidden && prod.price <= 0}
				{@const pBadge = productBadgeDisplay(prod, 'id')}
				{@const hasStrike = prod.price > 0 && Number(prod.originalPrice ?? 0) > prod.price}
				<li class="flex items-center gap-3 rounded-xl border bg-surface p-2.5 transition-opacity {prod.hidden ? 'border-line opacity-65' : needsPrice ? 'border-warning/45' : 'border-line'}">
					<img src={prod.imageUrl || '/images/showcase/coffee-roastery.webp'} alt={prod.name} class="h-12 w-12 shrink-0 rounded-lg object-cover" />
					<div class="min-w-0 flex-1">
						<div class="flex flex-wrap items-center gap-1.5">
							<p class="truncate text-sm font-medium text-ink {prod.hidden ? 'line-through' : ''}">{prod.name}</p>
							{#if pBadge}
								<span class="shrink-0 rounded-full px-2 py-0.5 text-[10px] font-bold" style="background: {pBadge.bg}; color: {pBadge.fg};">
									{pBadge.text}
								</span>
							{/if}
						</div>
						<div class="mt-0.5 flex flex-wrap items-center gap-1.5">
							{#if prod.price > 0}
								{#if hasStrike}
									<span class="tabular-nums text-[11px] text-ink-muted line-through">{formatRupiah(Number(prod.originalPrice ?? 0))}</span>
								{/if}
								<p class="tabular-nums text-xs text-ink-muted">{formatRupiah(prod.price)}</p>
							{:else if spec.business.mode === 'export_b2b'}
								<p class="text-xs text-ink-muted">Harga RFQ</p>
							{:else}
								<span class="rounded-full bg-warning-bg px-2 py-0.5 text-[10px] font-semibold text-warning">Belum ada harga</span>
							{/if}
							{#if prod.hidden}
								<span class="rounded-full bg-tonal px-2 py-0.5 text-[10px] font-medium text-ink-muted">Disembunyikan</span>
							{/if}
						</div>
					</div>
					<div class="flex shrink-0 items-center gap-1">
						<button
							type="button"
							onclick={() => ontogglehidden(prod)}
							aria-label={prod.hidden ? `Tampilkan ${prod.name}` : `Sembunyikan ${prod.name}`}
							title={prod.hidden ? 'Tampilkan' : 'Sembunyikan'}
							class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line text-ink-muted hover:bg-tonal hover:text-ink"
						>
							{#if prod.hidden}<EyeOff class="h-3.5 w-3.5" aria-hidden="true" />{:else}<Eye class="h-3.5 w-3.5" aria-hidden="true" />{/if}
						</button>
						<button
							type="button"
							onclick={() => onedit(prod)}
							aria-label="Ubah {prod.name}"
							title="Ubah"
							class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line text-ink hover:bg-tonal"
						>
							<Pencil class="h-3.5 w-3.5" aria-hidden="true" />
						</button>
						<button
							type="button"
							onclick={() => ondelete(prod)}
							aria-label="Hapus {prod.name}"
							title="Hapus"
							class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line text-danger hover:bg-danger-bg"
						>
							<Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
						</button>
					</div>
				</li>
			{/each}
		</ul>
	{/if}
</div>
