<script lang="ts">
	import { AlertTriangle, Eye, EyeOff, Pencil, Plus, Trash2 } from 'lucide-svelte';
	import type { SiteProduct, SiteSpec } from '$lib/types/site';
	import { formatRupiah, parseIndonesianPrice } from '$lib/utils/format';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
	import MediaPicker from './MediaPicker.svelte';

	interface Props {
		siteId: string;
		spec: SiteSpec;
		editingProductId: string | null;
		onclearid: () => void;
		onmutate: (fn: (draft: SiteSpec) => void, label?: string, saveVersion?: boolean) => void;
	}

	let { siteId, spec, editingProductId, onclearid, onmutate }: Props = $props();
	const clone = <T>(v: T): T => JSON.parse(JSON.stringify($state.snapshot(v)));
	let draft = $state<SiteProduct | null>(null);
	let priceText = $state('');
	let deleteTarget = $state<SiteProduct | null>(null);

	let unpricedVisibleCount = $derived(
		spec.business.mode === 'export_b2b'
			? 0
			: spec.products.filter((p) => !p.hidden && p.price <= 0).length
	);

	$effect(() => {
		if (editingProductId && !draft) {
			const found = spec.products.find((p) => p.id === editingProductId);
			if (found) {
				draft = clone(found);
				priceText = found.price > 0 ? String(found.price) : '';
			}
		}
	});

	function openEditor(prod: SiteProduct | null) {
		if (prod) {
			draft = clone(prod);
			priceText = prod.price > 0 ? String(prod.price) : '';
		} else {
			draft = {
				id: `p-${Date.now()}`,
				name: '',
				nameEn: '',
				price: 0,
				priceNote: '',
				unit: spec.business.mode === 'service_local' ? 'per layanan' : 'per pcs',
				moq: '',
				hsCode: '',
				category: spec.business.mode === 'service_local' ? 'Layanan' : 'Produk Utama',
				description: '',
				descriptionEn: '',
				imageUrl: spec.hero.imageUrl || '/images/showcase/coffee-roastery.webp',
				available: true,
				featured: false,
				hidden: false
			};
			priceText = '';
		}
	}

	function closeEditor() {
		draft = null;
		priceText = '';
		onclearid();
	}

	function saveProduct() {
		if (!draft || !draft.name.trim()) return;
		const parsed = parseIndonesianPrice(priceText);
		const item: SiteProduct = {
			...draft,
			name: draft.name.trim(),
			nameEn: draft.nameEn.trim() || draft.name.trim(),
			price: parsed > 0 ? parsed : Number(priceText.replace(/\D/g, '')) || 0
		};
		onmutate((d) => {
			const i = d.products.findIndex((p) => p.id === item.id);
			if (i >= 0) d.products[i] = item;
			else d.products.push(item);
			d.meta.sources[`product:${item.id}`] = 'pemilik';
		}, `Produk "${item.name}" disimpan`, true);
		closeEditor();
	}

	function toggleHidden(prod: SiteProduct) {
		onmutate((d) => {
			const i = d.products.findIndex((p) => p.id === prod.id);
			if (i >= 0) d.products[i].hidden = !d.products[i].hidden;
		}, prod.hidden ? `Produk "${prod.name}" ditampilkan` : `Produk "${prod.name}" disembunyikan`);
	}
</script>

<div class="space-y-4">
	<button
		type="button"
		onclick={() => openEditor(null)}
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
				<li class="flex items-center gap-3 rounded-xl border bg-surface p-2.5 transition-opacity {prod.hidden ? 'border-line opacity-65' : needsPrice ? 'border-warning/45' : 'border-line'}">
					<img src={prod.imageUrl || '/images/showcase/coffee-roastery.webp'} alt={prod.name} class="h-12 w-12 shrink-0 rounded-lg object-cover" />
					<div class="min-w-0 flex-1">
						<p class="truncate text-sm font-medium text-ink {prod.hidden ? 'line-through' : ''}">{prod.name}</p>
						<div class="mt-0.5 flex flex-wrap items-center gap-1.5">
							{#if prod.price > 0}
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
						<button type="button" onclick={() => toggleHidden(prod)} aria-label={prod.hidden ? `Tampilkan ${prod.name}` : `Sembunyikan ${prod.name}`} title={prod.hidden ? 'Tampilkan' : 'Sembunyikan'} class="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-line text-ink-muted hover:bg-tonal hover:text-ink">
							{#if prod.hidden}<EyeOff class="h-3.5 w-3.5" aria-hidden="true" />{:else}<Eye class="h-3.5 w-3.5" aria-hidden="true" />{/if}
						</button>
						<button type="button" onclick={() => openEditor(prod)} aria-label="Ubah {prod.name}" title="Ubah" class="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-line text-ink hover:bg-tonal"><Pencil class="h-3.5 w-3.5" aria-hidden="true" /></button>
						<button type="button" onclick={() => (deleteTarget = prod)} aria-label="Hapus {prod.name}" title="Hapus" class="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-line text-danger hover:bg-danger-bg"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button>
					</div>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<ModalDialog
	open={Boolean(draft)}
	title={draft && spec.products.some((p) => p.id === draft?.id) ? 'Ubah Produk / Jasa' : 'Tambah Produk / Jasa'}
	onclose={closeEditor}
>
	{#if draft}
		<div class="space-y-4">
			<MediaPicker
				{siteId}
				target="product"
				currentUrl={draft.imageUrl}
				defaultPrompt={draft.name || spec.business.name}
				layoutStyle={spec.design.layoutId}
				onchange={(url) => { if (draft) draft.imageUrl = url; }}
			/>
			<label class="block text-xs font-medium text-ink">Nama Produk *
				<input type="text" bind:value={draft.name} placeholder="Mis. Kopi Arabika Gayo 200g" class="mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
			</label>
			<div class="grid grid-cols-2 gap-3">
				<label class="block text-xs font-medium text-ink">Harga (mis. 25rb / 25000)
					<input type="text" bind:value={priceText} placeholder="25000" class="tabular-nums mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
				</label>
				<label class="block text-xs font-medium text-ink">Satuan
					<input type="text" bind:value={draft.unit} placeholder="per pcs" class="mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
				</label>
			</div>
			{#if spec.business.mode === 'export_b2b'}
				<div class="grid grid-cols-2 gap-3">
					<label class="block text-xs font-medium text-ink">MOQ
						<input type="text" bind:value={draft.moq} class="mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
					</label>
					<label class="block text-xs font-medium text-ink">HS Code
						<input type="text" bind:value={draft.hsCode} class="tabular-nums mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
					</label>
				</div>
			{/if}
			<label class="block text-xs font-medium text-ink">Deskripsi Singkat
				<textarea rows={3} bind:value={draft.description} placeholder="Jelaskan rasa, ukuran, atau manfaat singkat produk." class="mt-1 w-full rounded-xl border border-control bg-canvas p-3 text-sm text-ink"></textarea>
			</label>
		</div>
	{/if}
	{#snippet footer()}
		<button type="button" onclick={closeEditor} class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink">Batal</button>
		<button type="button" disabled={!draft?.name.trim()} onclick={saveProduct} class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white disabled:opacity-50">Simpan</button>
	{/snippet}
</ModalDialog>

<ConfirmDialog
	open={Boolean(deleteTarget)}
	title="Hapus produk ini?"
	description={`"${deleteTarget?.name ?? ''}" akan dihapus dari katalog.`}
	confirmLabel="Hapus"
	onconfirm={() => {
		if (deleteTarget) {
			const id = deleteTarget.id;
			const nm = deleteTarget.name;
			onmutate((d) => (d.products = d.products.filter((p) => p.id !== id)), `Produk "${nm}" dihapus`, true);
		}
		deleteTarget = null;
	}}
	onclose={() => (deleteTarget = null)}
/>
