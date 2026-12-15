<script lang="ts">
	import { Check, ChevronDown, ChevronUp, Globe } from 'lucide-svelte';
	import {
		CATALOG_STYLE_META,
		MODE_LABELS,
		resolveCatalogStyle,
		SITE_PALETTES,
		type BusinessMode,
		type CatalogStyle,
		type FontPairing,
		type LayoutId,
		type SiteSpec
	} from '$lib/types/site';

	interface Props {
		spec: SiteSpec;
		onmutate: (fn: (draft: SiteSpec) => void, label?: string, saveVersion?: boolean) => void;
	}

	let { spec, onmutate }: Props = $props();

	let showAdvanced = $state(false);

	$effect(() => {
		if (spec.business.mode === 'export_b2b') {
			showAdvanced = true;
		}
	});

	let activeResolvedCatalog = $derived(resolveCatalogStyle(spec.design));
	let isCustomCatalog = $derived(Boolean(spec.design.catalogStyle && spec.design.catalogStyle !== 'auto'));

	const LAYOUT_CARDS: Array<{ id: LayoutId; name: string; hint: string }> = [
		{ id: 'boutique', name: 'Lookbook Butik', hint: 'Header tengah, katalog 2 kolom' },
		{ id: 'gallery', name: 'Galeri Gelap', hint: 'Kanvas obsidian + bingkai studio' },
		{ id: 'pantry', name: 'Pantry Cerah', hint: 'Poster penuh + kartu tag harga' },
		{ id: 'minimal', name: 'Minimalis Kyoto', hint: 'Panel shoji + garis tipis 1px' },
		{ id: 'export', name: 'Etalase Ekspor', hint: 'Hero tegas, tab & tabel spek' },
		{ id: 'artisan', name: 'Galeri Kriya', hint: 'Foto kiri, kartu geser samping' },
		{ id: 'culinary', name: 'Kuliner Hangat', hint: 'Foto besar & menu ringkas' },
		{ id: 'service', name: 'Studio Jasa', hint: 'Bersih + tabel tarif layanan' },
		{ id: 'editorial', name: 'Editorial Bento', hint: '1 produk besar + kartu rapi' }
	];

	const FONT_CARDS: Array<{ id: FontPairing; name: string; hint: string; family: string }> = [
		{ id: 'editorial', name: 'Klasik', hint: 'Tegas & rapi', family: 'var(--font-serif)' },
		{ id: 'modern', name: 'Modern', hint: 'Simpel & bersih', family: 'var(--font-dm)' },
		{ id: 'warm', name: 'Hangat', hint: 'Ramah & santai', family: 'var(--font-fraunces)' }
	];

	function setCatalogStyle(style: CatalogStyle, label: string) {
		onmutate((d) => {
			d.design.catalogStyle = style;
		}, label, true);
	}
</script>

<div class="space-y-6">
	<!-- 1. Nuansa Warna -->
	<section class="space-y-2.5">
		<div>
			<h2 class="text-sm font-semibold text-ink">1. Nuansa Warna</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Pilih warna yang paling cocok dengan usahamu.</p>
		</div>
		<div class="grid grid-cols-2 gap-2.5">
			{#each SITE_PALETTES as pal (pal.id)}
				{@const selected = spec.design.paletteId === pal.id}
				<button
					type="button"
					onclick={() => onmutate((d) => (d.design.paletteId = pal.id), `Palet warna ${pal.name}`, true)}
					aria-pressed={selected}
					class="relative overflow-hidden rounded-xl border p-2 text-left transition-colors {selected ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-surface hover:border-control'}"
				>
					<div class="flex h-8 w-full overflow-hidden rounded-lg border border-black/10">
						<span class="flex-[2]" style="background: {pal.primary};"></span>
						<span class="flex-1" style="background: {pal.accent};"></span>
						<span class="flex-1" style="background: {pal.surfaceAlt};"></span>
					</div>
					<div class="mt-2 flex items-center justify-between gap-1">
						<p class="truncate text-xs font-semibold text-ink">{pal.name}</p>
						{#if selected}
							<span class="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-accent text-white">
								<Check class="h-2.5 w-2.5" aria-hidden="true" />
							</span>
						{/if}
					</div>
				</button>
			{/each}
		</div>
	</section>

	<!-- 2. Gaya Tata Letak -->
	<section class="space-y-2.5 border-t border-line pt-5">
		<div>
			<h2 class="text-sm font-semibold text-ink">2. Gaya Tata Letak</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Mengatur bentuk header, bagian atas halaman, dan penutup.</p>
		</div>
		<div class="grid grid-cols-2 gap-2.5">
			{#each LAYOUT_CARDS as lay (lay.id)}
				{@const selected = spec.design.layoutId === lay.id}
				<button
					type="button"
					onclick={() => onmutate((d) => (d.design.layoutId = lay.id), `Tata letak diubah ke ${lay.name}`, true)}
					aria-pressed={selected}
					class="overflow-hidden rounded-xl border p-2.5 text-left transition-colors {selected ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-surface hover:border-control'}"
				>
					<!-- Mini Wireframe Preview -->
					<div class="mb-2 flex h-12 w-full flex-col justify-center gap-1 rounded-lg border border-line bg-canvas p-1.5">
						{#if lay.id === 'culinary'}
							<div class="h-5 w-full rounded bg-accent/25"></div>
							<div class="grid grid-cols-2 gap-1">
								<div class="h-2 rounded bg-ink/20"></div>
								<div class="h-2 rounded bg-accent/50"></div>
							</div>
						{:else if lay.id === 'gallery'}
							<div class="flex flex-1 items-center gap-1.5 rounded bg-ink/85 p-1">
								<div class="flex flex-1 flex-col gap-1">
									<div class="h-1.5 w-full rounded bg-surface/85"></div>
									<div class="h-1 w-2/3 rounded bg-accent"></div>
								</div>
								<div class="h-7 w-7 rounded-sm bg-surface p-0.5">
									<div class="h-full w-full bg-ink/25"></div>
								</div>
							</div>
						{:else if lay.id === 'pantry'}
							<div class="flex flex-1 flex-col gap-1">
								<div class="flex h-5 w-full items-start justify-between rounded bg-accent/30 p-0.5">
									<span class="h-1.5 w-5 rounded-full bg-accent"></span>
									<span class="h-1.5 w-4 rounded-full bg-surface"></span>
								</div>
								<div class="h-2.5 w-3/4 rounded-full bg-accent/55"></div>
							</div>
						{:else if lay.id === 'minimal'}
							<div class="relative flex flex-1 items-center rounded border border-ink/20 bg-ink/10 p-1">
								<div class="h-6 w-2/3 rounded-sm border border-ink/25 bg-surface/95 p-0.5">
									<div class="h-1 w-full bg-ink/35"></div>
									<div class="mt-0.5 h-1 w-1/2 bg-accent/70"></div>
								</div>
							</div>
						{:else if lay.id === 'boutique'}
							<div class="mx-auto h-1.5 w-1/2 rounded bg-ink/25"></div>
							<div class="h-3 w-full rounded bg-accent/25"></div>
							<div class="grid grid-cols-2 gap-1">
								<div class="h-3 rounded bg-ink/20"></div>
								<div class="h-3 rounded bg-ink/20"></div>
							</div>
						{:else if lay.id === 'export'}
							<div class="flex flex-1 gap-1 rounded bg-accent/20 p-1">
								<div class="flex flex-1 flex-col justify-center gap-0.5">
									<div class="h-1.5 w-full rounded bg-accent/70"></div>
									<div class="h-1 w-2/3 rounded bg-ink/30"></div>
								</div>
								<div class="w-8 rounded bg-surface"></div>
							</div>
							<div class="grid grid-cols-4 gap-1">
								<div class="h-1.5 rounded bg-ink/20"></div>
								<div class="h-1.5 rounded bg-ink/20"></div>
								<div class="h-1.5 rounded bg-ink/20"></div>
								<div class="h-1.5 rounded bg-ink/20"></div>
							</div>
						{:else if lay.id === 'artisan'}
							<div class="flex flex-1 items-center gap-1.5">
								<div class="flex h-7 w-9 items-center justify-center rounded border border-accent/30 bg-surface p-0.5">
									<div class="h-full w-full rounded-sm bg-accent/25"></div>
								</div>
								<div class="flex flex-1 flex-col gap-1">
									<div class="h-1.5 w-full rounded bg-ink/25"></div>
									<div class="h-1 w-4/5 rounded bg-ink/15"></div>
								</div>
							</div>
						{:else if lay.id === 'service'}
							<div class="flex flex-1 items-center gap-1.5">
								<div class="flex flex-1 flex-col gap-1">
									<div class="h-1.5 w-3/4 rounded bg-ink/25"></div>
									<div class="h-1 w-full rounded bg-ink/15"></div>
									<div class="h-1 w-full rounded bg-ink/15"></div>
								</div>
								<div class="h-7 w-8 rounded bg-accent/25"></div>
							</div>
						{:else}
							<div class="flex flex-1 items-center gap-1.5">
								<div class="flex flex-1 flex-col gap-1">
									<div class="h-1.5 w-full rounded bg-ink/25"></div>
									<div class="h-1.5 w-1/2 rounded bg-accent/60"></div>
								</div>
								<div class="h-7 w-9 rounded bg-accent/25"></div>
							</div>
						{/if}
					</div>

					<div class="flex items-start justify-between gap-1">
						<div class="min-w-0">
							<p class="truncate text-xs font-semibold text-ink">{lay.name}</p>
							<p class="truncate text-[11px] text-ink-muted">{lay.hint}</p>
						</div>
						{#if selected}
							<span class="mt-0.5 inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-accent text-white">
								<Check class="h-2.5 w-2.5" aria-hidden="true" />
							</span>
						{/if}
					</div>
				</button>
			{/each}
		</div>
	</section>

	<!-- 3. Gaya Katalog Produk -->
	<section class="space-y-2.5 border-t border-line pt-5">
		<div class="flex items-start justify-between gap-2">
			<div>
				<h2 class="text-sm font-semibold text-ink">3. Gaya Katalog Produk</h2>
				<p class="mt-0.5 text-xs text-ink-muted">Pilih cara menampilkan produk di laptop maupun HP.</p>
			</div>
			{#if isCustomCatalog}
				<button
					type="button"
					onclick={() => setCatalogStyle('auto', 'Gaya katalog kembali otomatis')}
					class="shrink-0 rounded-full border border-line bg-tonal px-2.5 py-1 text-[11px] font-medium text-ink-secondary hover:text-ink"
				>
					Ikuti Tata Letak
				</button>
			{/if}
		</div>

		<div class="grid grid-cols-2 gap-2.5">
			{#each CATALOG_STYLE_META as item (item.id)}
				{@const selected = activeResolvedCatalog === item.id}
				<button
					type="button"
					onclick={() => setCatalogStyle(item.id, `Gaya katalog ${item.name}`)}
					aria-pressed={selected}
					class="overflow-hidden rounded-xl border p-2.5 text-left transition-colors {selected ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-surface hover:border-control'}"
				>
					<div class="mb-2 flex h-11 w-full flex-col justify-center gap-1 rounded-lg border border-line bg-canvas p-1.5">
						{#if item.id === 'lookbook'}
							<div class="grid h-full grid-cols-2 gap-1.5">
								<div class="rounded bg-accent/30"></div>
								<div class="rounded bg-accent/20"></div>
							</div>
						{:else if item.id === 'spotlight'}
							<div class="grid grid-cols-4 gap-1">
								<div class="h-1.5 rounded bg-accent/70"></div>
								<div class="h-1.5 rounded bg-ink/15"></div>
								<div class="h-1.5 rounded bg-ink/15"></div>
								<div class="h-1.5 rounded bg-ink/15"></div>
							</div>
							<div class="grid flex-1 grid-cols-2 gap-1.5">
								<div class="rounded bg-accent/25"></div>
								<div class="flex flex-col justify-center gap-0.5">
									<div class="h-1 w-full rounded bg-ink/25"></div>
									<div class="h-1 w-full rounded bg-ink/15"></div>
								</div>
							</div>
						{:else if item.id === 'carousel'}
							<div class="flex h-full gap-1 overflow-hidden">
								<div class="w-1/3 shrink-0 rounded bg-accent/30"></div>
								<div class="w-1/3 shrink-0 rounded bg-accent/20"></div>
								<div class="w-1/3 shrink-0 rounded bg-accent/15"></div>
							</div>
						{:else if item.id === 'menu'}
							<div class="grid h-full grid-cols-2 gap-1">
								<div class="flex items-center gap-1 rounded bg-surface p-0.5">
									<div class="h-3 w-3 shrink-0 rounded-sm bg-accent/35"></div>
									<div class="h-1.5 flex-1 rounded bg-ink/20"></div>
								</div>
								<div class="flex items-center gap-1 rounded bg-surface p-0.5">
									<div class="h-3 w-3 shrink-0 rounded-sm bg-accent/35"></div>
									<div class="h-1.5 flex-1 rounded bg-ink/20"></div>
								</div>
							</div>
						{:else if item.id === 'list'}
							<div class="flex flex-col gap-1">
								<div class="h-2 w-full rounded bg-ink/20"></div>
								<div class="h-2 w-full rounded bg-ink/15"></div>
								<div class="h-2 w-full rounded bg-ink/15"></div>
							</div>
						{:else if item.id === 'atelier'}
							<div class="grid h-full grid-cols-3 gap-1">
								<div class="flex items-center justify-center rounded-sm border border-ink/20 bg-surface p-0.5">
									<div class="h-full w-full bg-accent/25"></div>
								</div>
								<div class="flex translate-y-0.5 items-center justify-center rounded-sm border border-ink/20 bg-surface p-0.5">
									<div class="h-full w-full bg-accent/25"></div>
								</div>
								<div class="flex items-center justify-center rounded-sm border border-ink/20 bg-surface p-0.5">
									<div class="h-full w-full bg-accent/25"></div>
								</div>
							</div>
						{:else if item.id === 'hud'}
							<div class="grid h-full grid-cols-2 gap-1.5">
								<div class="relative rounded-md bg-accent/25 p-0.5">
									<span class="block h-1.5 w-4 rounded-full bg-surface"></span>
								</div>
								<div class="relative rounded-md bg-accent/20 p-0.5">
									<span class="ml-auto block h-1.5 w-4 rounded-full bg-accent"></span>
								</div>
							</div>
						{:else}
							<div class="grid h-full grid-cols-3 gap-1">
								<div class="col-span-2 rounded bg-accent/30"></div>
								<div class="rounded bg-accent/15"></div>
							</div>
						{/if}
					</div>

					<div class="flex items-start justify-between gap-1">
						<div class="min-w-0">
							<p class="truncate text-xs font-semibold text-ink">{item.name}</p>
							<p class="truncate text-[10px] text-ink-muted">{item.hint}</p>
						</div>
						{#if selected}
							<span class="mt-0.5 inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-accent text-white">
								<Check class="h-2.5 w-2.5" aria-hidden="true" />
							</span>
						{/if}
					</div>
				</button>
			{/each}
		</div>
	</section>

	<!-- 4. Gaya Huruf -->
	<section class="space-y-2.5 border-t border-line pt-5">
		<div>
			<h2 class="text-sm font-semibold text-ink">4. Gaya Huruf</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Menentukan kesan tulisan judul di halamanmu.</p>
		</div>
		<div class="grid grid-cols-3 gap-2">
			{#each FONT_CARDS as fc (fc.id)}
				{@const selected = spec.design.fontPairing === fc.id}
				<button
					type="button"
					onclick={() => onmutate((d) => (d.design.fontPairing = fc.id), `Gaya huruf ${fc.name}`, true)}
					aria-pressed={selected}
					class="flex flex-col items-center rounded-xl border px-2 py-3 text-center transition-colors {selected ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-surface hover:border-control'}"
				>
					<span class="text-2xl font-medium leading-none text-ink" style="font-family: {fc.family};">Aa</span>
					<span class="mt-2 text-xs font-semibold text-ink">{fc.name}</span>
					<span class="text-[10px] text-ink-muted">{fc.hint}</span>
				</button>
			{/each}
		</div>
	</section>

	<!-- Progressive Disclosure: Bahasa Inggris & Mode Ekspor -->
	<section class="overflow-hidden rounded-2xl border border-line bg-surface">
		<button
			type="button"
			onclick={() => (showAdvanced = !showAdvanced)}
			aria-expanded={showAdvanced}
			class="flex min-h-[50px] w-full items-center justify-between gap-2 px-4 py-2.5 text-left hover:bg-tonal/60"
		>
			<div class="flex min-w-0 items-center gap-2">
				<Globe class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
				<div class="min-w-0">
					<p class="text-xs font-semibold text-ink">Pengaturan Tambahan</p>
					<p class="truncate text-[11px] text-ink-muted">Bahasa Inggris &amp; jenis website</p>
				</div>
			</div>
			{#if showAdvanced}
				<ChevronUp class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
			{:else}
				<ChevronDown class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
			{/if}
		</button>

		{#if showAdvanced}
			<div class="space-y-3 border-t border-line bg-canvas p-3.5">
				<label class="flex cursor-pointer items-center gap-2.5 rounded-xl border border-line bg-surface p-3 text-xs font-medium text-ink">
					<input
						type="checkbox"
						checked={spec.business.bilingual}
						onchange={(e) => onmutate((d) => (d.business.bilingual = e.currentTarget.checked))}
						class="h-4 w-4 accent-[var(--accent)]"
					/>
					Aktifkan Bahasa Inggris (ID / EN)
				</label>

				<label class="block text-xs font-medium text-ink">
					Jenis Website
					<select
						value={spec.business.mode}
						onchange={(e) => onmutate((d) => {
							const m = e.currentTarget.value as BusinessMode;
							d.business.mode = m;
							if (m === 'export_b2b') {
								d.business.bilingual = true;
								const r = d.sections.find((s) => s.type === 'rfq');
								if (r) r.visible = true;
							}
						})}
						class="mt-1.5 min-h-[42px] w-full rounded-xl border border-control bg-surface px-3 text-xs text-ink"
					>
						{#each Object.entries(MODE_LABELS) as [k, lbl]}
							<option value={k}>{lbl}</option>
						{/each}
					</select>
				</label>
			</div>
		{/if}
	</section>
</div>
