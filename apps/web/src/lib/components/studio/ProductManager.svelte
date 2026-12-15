<script lang="ts">
	import { ArrowLeft, Trash2 } from 'lucide-svelte';
	import type { SiteProduct, SiteSpec } from '$lib/types/site';
	import { parseIndonesianPrice } from '$lib/utils/format';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
	import MediaPicker from './MediaPicker.svelte';
	import ProductListContent from './ProductListContent.svelte';

	interface Props {
		open: boolean;
		initialMode: 'list' | 'add' | 'edit';
		initialProductId: string | null;
		siteId: string;
		spec: SiteSpec;
		onclose: () => void;
		onmutate: (fn: (draft: SiteSpec) => void, label?: string, saveVersion?: boolean) => void;
	}

	let { open, initialMode, initialProductId, siteId, spec, onclose, onmutate }: Props = $props();
	const clone = <T>(v: T): T => JSON.parse(JSON.stringify($state.snapshot(v)));

	let view = $state<'list' | 'form'>('list');
	let openedDirectly = $state(false);
	let wasOpen = $state(false);
	let draft = $state<SiteProduct | null>(null);
	let priceText = $state('');
	let deleteTarget = $state<SiteProduct | null>(null);

	let isEditingExisting = $derived(
		Boolean(draft && spec.products.some((p) => p.id === draft?.id))
	);

	function makeBlankProduct(): SiteProduct {
		return {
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
	}

	$effect(() => {
		if (open && !wasOpen) {
			wasOpen = true;
			if (initialMode === 'edit' && initialProductId) {
				const found = spec.products.find((p) => p.id === initialProductId);
				if (found) {
					draft = clone(found);
					priceText = found.price > 0 ? String(found.price) : '';
					view = 'form';
					openedDirectly = true;
					return;
				}
			} else if (initialMode === 'add') {
				draft = makeBlankProduct();
				priceText = '';
				view = 'form';
				openedDirectly = true;
				return;
			}
			draft = null;
			priceText = '';
			view = 'list';
			openedDirectly = false;
		} else if (!open && wasOpen) {
			wasOpen = false;
			draft = null;
			priceText = '';
			view = 'list';
			openedDirectly = false;
		}
	});

	function openForm(prod: SiteProduct | null) {
		if (prod) {
			draft = clone(prod);
			priceText = prod.price > 0 ? String(prod.price) : '';
		} else {
			draft = makeBlankProduct();
			priceText = '';
		}
		openedDirectly = false;
		view = 'form';
	}

	function handleCancelForm() {
		if (openedDirectly) {
			onclose();
		} else {
			draft = null;
			priceText = '';
			view = 'list';
		}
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

		if (openedDirectly) {
			onclose();
		} else {
			draft = null;
			priceText = '';
			view = 'list';
		}
	}

	function toggleHidden(prod: SiteProduct) {
		onmutate(
			(d) => {
				const i = d.products.findIndex((p) => p.id === prod.id);
				if (i >= 0) d.products[i].hidden = !d.products[i].hidden;
			},
			prod.hidden ? `Produk "${prod.name}" ditampilkan` : `Produk "${prod.name}" disembunyikan`
		);
	}
</script>

<ModalDialog
	{open}
	title={view === 'list'
		? 'Atur Produk & Jasa'
		: isEditingExisting
			? 'Ubah Produk / Jasa'
			: 'Tambah Produk / Jasa'}
	subtitle={view === 'list'
		? 'Ketuk produk untuk mengubah, atau pakai ikon mata untuk sembunyikan.'
		: 'Isi nama, harga, dan foto yang jelas supaya pelanggan mudah memesan.'}
	size="lg"
	{onclose}
>
	{#if view === 'list'}
		<ProductListContent
			{spec}
			onadd={() => openForm(null)}
			onedit={(prod) => openForm(prod)}
			ontogglehidden={toggleHidden}
			ondelete={(prod) => (deleteTarget = prod)}
		/>
	{:else if draft}
		<div class="space-y-4">
			{#if !openedDirectly}
				<button
					type="button"
					onclick={handleCancelForm}
					class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg px-2 text-xs font-medium text-ink-secondary hover:bg-tonal hover:text-ink"
				>
					<ArrowLeft class="h-3.5 w-3.5" aria-hidden="true" />Kembali ke daftar produk
				</button>
			{/if}

			<div class="grid grid-cols-1 gap-5 md:grid-cols-2">
				<div>
					<p class="mb-2 text-xs font-medium text-ink">Foto Produk / Jasa</p>
					<MediaPicker
						{siteId}
						target="product"
						currentUrl={draft.imageUrl}
						defaultPrompt={draft.name || spec.business.name}
						layoutStyle={spec.design.layoutId}
						onchange={(url) => {
							if (draft) draft.imageUrl = url;
						}}
					/>
				</div>

				<div class="space-y-3.5">
					<label for="product-name" class="block text-xs font-medium text-ink">
						Nama Produk *
						<input
							id="product-name"
							name="productName"
							type="text"
							bind:value={draft.name}
							placeholder="Mis. Kopi Arabika Gayo 200g"
							class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
						/>
					</label>

					<div class="grid grid-cols-2 gap-3">
						<label for="product-price" class="block text-xs font-medium text-ink">
							Harga (mis. 25rb)
							<input
								id="product-price"
								name="productPrice"
								type="text"
								bind:value={priceText}
								placeholder="25000"
								class="tabular-nums mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
							/>
						</label>
						<label for="product-unit" class="block text-xs font-medium text-ink">
							Satuan
							<input
								id="product-unit"
								name="productUnit"
								type="text"
								bind:value={draft.unit}
								placeholder="per pcs"
								class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
							/>
						</label>
					</div>

					<label for="product-category" class="block text-xs font-medium text-ink">
						Kategori
						<input
							id="product-category"
							name="productCategory"
							type="text"
							bind:value={draft.category}
							placeholder="Mis. Produk Utama"
							class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
						/>
					</label>

					{#if spec.business.mode === 'export_b2b'}
						<div class="grid grid-cols-2 gap-3">
							<label for="product-moq" class="block text-xs font-medium text-ink">
								MOQ
								<input
									id="product-moq"
									name="productMoq"
									type="text"
									bind:value={draft.moq}
									class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
								/>
							</label>
							<label for="product-hs" class="block text-xs font-medium text-ink">
								HS Code
								<input
									id="product-hs"
									name="productHsCode"
									type="text"
									bind:value={draft.hsCode}
									class="tabular-nums mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
								/>
							</label>
						</div>
					{/if}

					<label for="product-desc" class="block text-xs font-medium text-ink">
						Deskripsi Singkat
						<textarea
							id="product-desc"
							name="productDescription"
							rows={3}
							bind:value={draft.description}
							placeholder="Jelaskan rasa, ukuran, atau manfaat singkat produk."
							class="mt-1 w-full resize-none rounded-xl border border-control bg-canvas p-3 text-sm text-ink"
						></textarea>
					</label>

					<label for="product-visible" class="flex cursor-pointer items-center gap-2.5 rounded-xl border border-line bg-canvas p-3 text-xs font-medium text-ink">
						<input
							id="product-visible"
							name="productVisible"
							type="checkbox"
							checked={!draft.hidden}
							onchange={(e) => {
								if (draft) draft.hidden = !e.currentTarget.checked;
							}}
							class="h-4 w-4 accent-[var(--accent)]"
						/>
						Tampilkan produk ini di katalog
					</label>
				</div>
			</div>
		</div>
	{/if}

	{#snippet footer()}
		{#if view === 'list'}
			<button
				type="button"
				onclick={onclose}
				class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white hover:bg-accent-hover"
			>
				Selesai
			</button>
		{:else}
			<div class="flex w-full items-center justify-between gap-3">
				<div>
					{#if isEditingExisting && draft}
						<button
							type="button"
							onclick={() => {
								if (draft) deleteTarget = clone(draft);
							}}
							class="inline-flex min-h-[42px] items-center gap-1.5 rounded-xl px-3 text-sm font-medium text-danger hover:bg-danger-bg"
						>
							<Trash2 class="h-4 w-4" aria-hidden="true" />Hapus
						</button>
					{/if}
				</div>
				<div class="flex items-center gap-2.5">
					<button
						type="button"
						onclick={handleCancelForm}
						class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink hover:bg-tonal"
					>
						Batal
					</button>
					<button
						type="button"
						disabled={!draft?.name.trim()}
						onclick={saveProduct}
						class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white hover:bg-accent-hover disabled:opacity-50"
					>
						Simpan
					</button>
				</div>
			</div>
		{/if}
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
			onmutate(
				(d) => (d.products = d.products.filter((p) => p.id !== id)),
				`Produk "${nm}" dihapus`,
				true
			);
			deleteTarget = null;
			if (view === 'form') {
				if (openedDirectly) onclose();
				else {
					draft = null;
					priceText = '';
					view = 'list';
				}
			}
		}
	}}
	onclose={() => (deleteTarget = null)}
/>
