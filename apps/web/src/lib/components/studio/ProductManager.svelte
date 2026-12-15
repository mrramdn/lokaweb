<script lang="ts">
	import { Pencil, Plus, Trash2 } from 'lucide-svelte';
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
</script>

<div class="space-y-4">
	<div class="flex items-center justify-between">
		<p class="text-xs text-ink-muted">Total <strong class="tabular-nums text-ink">{spec.products.length}</strong> item</p>
		<button type="button" onclick={() => openEditor(null)} class="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl bg-accent px-3.5 text-xs font-semibold text-white">
			<Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah Produk
		</button>
	</div>

	<ul class="space-y-2.5">
		{#each spec.products as prod (prod.id)}
			<li class="flex items-center gap-3 rounded-xl border border-line bg-surface p-2.5">
				<img src={prod.imageUrl || '/images/showcase/coffee-roastery.webp'} alt={prod.name} class="h-12 w-12 shrink-0 rounded-lg object-cover" />
				<div class="min-w-0 flex-1">
					<p class="truncate text-sm font-medium text-ink">{prod.name}</p>
					<p class="tabular-nums text-xs text-ink-muted">{prod.price > 0 ? formatRupiah(prod.price) : 'Harga belum diisi'}</p>
				</div>
				<button type="button" onclick={() => openEditor(prod)} aria-label="Ubah {prod.name}" class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line text-ink hover:bg-tonal"><Pencil class="h-3.5 w-3.5" aria-hidden="true" /></button>
				<button type="button" onclick={() => (deleteTarget = prod)} aria-label="Hapus {prod.name}" class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line text-danger hover:bg-danger-bg"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button>
			</li>
		{/each}
	</ul>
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
				<input type="text" bind:value={draft.name} class="mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
			</label>
			<div class="grid grid-cols-2 gap-3">
				<label class="block text-xs font-medium text-ink">Harga (mis. 25rb / 25000)
					<input type="text" bind:value={priceText} class="tabular-nums mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
				</label>
				<label class="block text-xs font-medium text-ink">Satuan
					<input type="text" bind:value={draft.unit} class="mt-1 min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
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
				<textarea rows={3} bind:value={draft.description} class="mt-1 w-full rounded-xl border border-control bg-canvas p-3 text-sm text-ink"></textarea>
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
