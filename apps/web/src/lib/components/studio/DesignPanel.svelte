<script lang="ts">
	import { Check, ChevronDown, ChevronUp, Globe } from 'lucide-svelte';
	import {
		MODE_LABELS,
		SITE_PALETTES,
		type BusinessMode,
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

	const LAYOUT_CARDS: Array<{ id: LayoutId; name: string; hint: string }> = [
		{ id: 'editorial', name: 'Klasik Rapi', hint: 'Teks kiri, foto kanan' },
		{ id: 'culinary', name: 'Foto Besar', hint: 'Cocok untuk makanan' },
		{ id: 'artisan', name: 'Cerita & Kriya', hint: 'Bingkai foto hangat' },
		{ id: 'service', name: 'Bersih & Jelas', hint: 'Cocok untuk jasa' },
		{ id: 'boutique', name: 'Elegan Tengah', hint: 'Cocok untuk butik' },
		{ id: 'export', name: 'Profil Ekspor', hint: 'Lengkap info MOQ' }
	];

	const FONT_CARDS: Array<{ id: FontPairing; name: string; hint: string; family: string }> = [
		{ id: 'editorial', name: 'Klasik', hint: 'Tegas & rapi', family: 'var(--font-serif)' },
		{ id: 'modern', name: 'Modern', hint: 'Simpel & bersih', family: 'var(--font-dm)' },
		{ id: 'warm', name: 'Hangat', hint: 'Ramah & santai', family: 'var(--font-fraunces)' }
	];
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
					class="relative overflow-hidden rounded-xl border p-2 text-left transition-all {selected ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-surface hover:border-control'}"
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
			<p class="mt-0.5 text-xs text-ink-muted">Coba ganti kapan saja tanpa menghapus tulisan.</p>
		</div>
		<div class="grid grid-cols-2 gap-2.5">
			{#each LAYOUT_CARDS as lay (lay.id)}
				{@const selected = spec.design.layoutId === lay.id}
				<button
					type="button"
					onclick={() => onmutate((d) => (d.design.layoutId = lay.id), `Tata letak diubah ke ${lay.name}`, true)}
					aria-pressed={selected}
					class="overflow-hidden rounded-xl border p-2.5 text-left transition-all {selected ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-surface hover:border-control'}"
				>
					<!-- Mini Wireframe Preview -->
					<div class="mb-2 flex h-12 w-full flex-col justify-center gap-1 rounded-lg border border-line bg-canvas p-1.5">
						{#if lay.id === 'culinary'}
							<div class="h-5 w-full rounded bg-accent/25"></div>
							<div class="h-1.5 w-2/3 rounded bg-ink/25"></div>
							<div class="h-1.5 w-1/3 rounded bg-accent/60"></div>
						{:else if lay.id === 'boutique'}
							<div class="mx-auto h-1.5 w-1/2 rounded bg-ink/25"></div>
							<div class="mx-auto h-1.5 w-1/3 rounded bg-accent/60"></div>
							<div class="h-4 w-full rounded bg-accent/25"></div>
						{:else if lay.id === 'export'}
							<div class="flex flex-1 gap-1.5">
								<div class="flex flex-1 flex-col justify-center gap-1">
									<div class="h-1.5 w-full rounded bg-ink/25"></div>
									<div class="h-1.5 w-2/3 rounded bg-accent/60"></div>
								</div>
								<div class="w-9 rounded bg-accent/25"></div>
							</div>
							<div class="grid grid-cols-4 gap-1">
								<div class="h-2 rounded bg-ink/15"></div>
								<div class="h-2 rounded bg-ink/15"></div>
								<div class="h-2 rounded bg-ink/15"></div>
								<div class="h-2 rounded bg-ink/15"></div>
							</div>
						{:else if lay.id === 'artisan'}
							<div class="flex flex-1 items-center gap-1.5">
								<div class="flex flex-1 flex-col gap-1">
									<div class="h-1.5 w-full rounded bg-ink/25"></div>
									<div class="h-1 w-4/5 rounded bg-ink/15"></div>
									<div class="h-1.5 w-1/2 rounded bg-accent/60"></div>
								</div>
								<div class="flex h-8 w-10 items-center justify-center rounded border border-accent/30 bg-surface p-0.5">
									<div class="h-full w-full rounded-sm bg-accent/25"></div>
								</div>
							</div>
						{:else}
							<div class="flex flex-1 items-center gap-1.5">
								<div class="flex flex-1 flex-col gap-1">
									<div class="h-1.5 w-full rounded bg-ink/25"></div>
									<div class="h-1 w-3/4 rounded bg-ink/15"></div>
									<div class="h-1.5 w-1/2 rounded bg-accent/60"></div>
								</div>
								<div class="h-8 w-10 rounded bg-accent/25"></div>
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

	<!-- 3. Gaya Huruf -->
	<section class="space-y-2.5 border-t border-line pt-5">
		<div>
			<h2 class="text-sm font-semibold text-ink">3. Gaya Huruf</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Menentukan kesan tulisan judul di halamanmu.</p>
		</div>
		<div class="grid grid-cols-3 gap-2">
			{#each FONT_CARDS as fc (fc.id)}
				{@const selected = spec.design.fontPairing === fc.id}
				<button
					type="button"
					onclick={() => onmutate((d) => (d.design.fontPairing = fc.id), `Gaya huruf ${fc.name}`, true)}
					aria-pressed={selected}
					class="flex flex-col items-center rounded-xl border px-2 py-3 text-center transition-all {selected ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-surface hover:border-control'}"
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
