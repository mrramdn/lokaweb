<script lang="ts">
	import { ArrowRight, Check, Eye, Monitor, Search, Smartphone } from 'lucide-svelte';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import Footer from '$lib/components/ui/Footer.svelte';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import {
		CATALOG_STYLE_META,
		CATEGORY_LABELS,
		catalogStyleLabel,
		MODE_LABELS,
		resolveCatalogStyle,
		type CatalogStyle,
		type StarterTemplate
	} from '$lib/types/site';

	let templates = $state<StarterTemplate[]>([]);
	let loading = $state(true);
	let query = $state('');
	let sector = $state('semua');
	let previewTpl = $state<StarterTemplate | null>(null);
	let previewDevice = $state<'desktop' | 'mobile'>('desktop');
	let previewCatalog = $state<CatalogStyle>('auto');

	$effect(() => {
		fetch('/api/templates')
			.then((r) => (r.ok ? r.json() : { templates: [] }))
			.then((d) => {
				templates = Array.isArray(d?.templates) ? d.templates : [];
			})
			.catch(() => {
				templates = [];
			})
			.finally(() => {
				loading = false;
			});
	});

	const filterPills = [
		{ id: 'semua', label: 'Semua Desain' },
		{ id: 'kuliner', label: 'Kuliner & Kue' },
		{ id: 'kopi', label: 'Kopi & Minuman' },
		{ id: 'ekspor', label: 'Ekspor & B2B' },
		{ id: 'kerajinan', label: 'Kriya & Fashion' },
		{ id: 'jasa', label: 'Jasa & Studio' }
	];

	let filtered = $derived(
		templates.filter((t) => {
			if (sector !== 'semua') {
				if (sector === 'kuliner' && !['kuliner', 'kue'].includes(t.category)) return false;
				else if (sector === 'kerajinan' && !['kerajinan', 'fashion'].includes(t.category)) return false;
				else if (sector !== 'kuliner' && sector !== 'kerajinan' && t.category !== sector) return false;
			}
			const q = query.trim().toLowerCase();
			if (!q) return true;
			return (
				t.name.toLowerCase().includes(q) ||
				t.description.toLowerCase().includes(q) ||
				t.bestFor.toLowerCase().includes(q) ||
				CATEGORY_LABELS[t.category]?.toLowerCase().includes(q)
			);
		})
	);
</script>

<svelte:head>
	<title>Koleksi Desain Siap Pakai - LokaWeb</title>
	<meta name="description" content="Pilih desain website rapi untuk kuliner, kopi, ekspor B2B, kriya, dan jasa lokal." />
</svelte:head>

<div class="min-h-screen bg-canvas text-ink">
	<Navbar />

	<main class="mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-16">
		<div class="max-w-2xl">
			<h1 class="text-3xl font-semibold tracking-tight text-ink sm:text-4xl">
				Pilih desain yang paling cocok untuk usahamu
			</h1>
			<p class="mt-3 text-[16px] leading-relaxed text-ink-secondary">
				Semua desain sudah responsif di ponsel maupun laptop, dilengkapi warna lembut, dan seluruh foto serta tulisan mudah diganti.
			</p>
		</div>

		<!-- Search & Sector filter -->
		<div class="mt-8 flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
			<div class="flex flex-wrap gap-2 lg:flex-nowrap">
				{#each filterPills as pill (pill.id)}
					<button
						type="button"
						onclick={() => (sector = pill.id)}
						aria-pressed={sector === pill.id}
						class="min-h-[40px] shrink-0 whitespace-nowrap rounded-full border px-3.5 text-[13px] font-medium transition-colors {sector === pill.id
							? 'border-accent bg-accent text-white'
							: 'border-line bg-surface text-ink-secondary hover:border-control hover:text-ink'}"
					>
						{pill.label}
					</button>
				{/each}
			</div>

			<search class="relative w-full lg:max-w-xs">
				<Search class="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-ink-muted" aria-hidden="true" />
				<input
					type="search"
					bind:value={query}
					placeholder="Cari kuliner, ekspor, jasa..."
					aria-label="Cari desain"
					class="min-h-[44px] w-full rounded-xl border border-control bg-surface pl-10 pr-4 text-sm text-ink placeholder:text-ink-muted"
				/>
			</search>
		</div>

		{#if loading}
			<div class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-2 lg:grid-cols-3">
				{#each [1, 2, 3] as n (n)}
					<div class="h-80 animate-pulse rounded-2xl border border-line bg-surface"></div>
				{/each}
			</div>
		{:else if filtered.length === 0}
			<div class="mt-10 rounded-3xl border border-line bg-surface p-10 text-center">
				<p class="text-base font-semibold text-ink">Belum ada desain yang cocok dengan pencarianmu.</p>
				<button
					type="button"
					onclick={() => { query = ''; sector = 'semua'; }}
					class="mt-4 inline-flex min-h-[42px] items-center rounded-xl border border-control px-4 text-sm font-medium text-ink hover:bg-tonal"
				>
					Tampilkan Semua Desain
				</button>
			</div>
		{:else}
			<div class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-2 lg:grid-cols-3">
				{#each filtered as tpl (tpl.id)}
					<article class="flex flex-col overflow-hidden rounded-3xl border border-line bg-surface shadow-[var(--shadow-xs)] transition-all hover:-translate-y-0.5 hover:border-accent hover:shadow-[var(--shadow-sm)]">
						<div class="relative aspect-[16/10] overflow-hidden bg-tonal">
							<img
								src={tpl.previewImage}
								alt="Pratinjau desain {tpl.name}"
								class="h-full w-full object-cover"
							/>
							<span class="absolute top-3 left-3 rounded-full bg-surface/92 px-3 py-1 text-xs font-semibold text-ink backdrop-blur-sm">
								{CATEGORY_LABELS[tpl.category]}
							</span>
							<span class="absolute top-3 right-3 rounded-full bg-accent/90 px-2.5 py-1 text-[11px] font-semibold text-white backdrop-blur-sm">
								{catalogStyleLabel(resolveCatalogStyle(tpl.spec.design))}
							</span>
						</div>

						<div class="flex flex-1 flex-col p-5">
							<h2 class="text-lg font-semibold text-ink">{tpl.name}</h2>
							<p class="mt-1 text-xs font-medium text-accent-ink">{MODE_LABELS[tpl.mode]}</p>
							<p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">{tpl.description}</p>

							<ul class="mt-4 flex-1 space-y-1.5 text-xs text-ink-secondary">
								{#each tpl.features.slice(0, 3) as feat}
									<li class="flex items-center gap-2">
										<Check class="h-3.5 w-3.5 shrink-0 text-success" aria-hidden="true" />
										<span>{feat}</span>
									</li>
								{/each}
							</ul>

							<div class="mt-5 flex items-center gap-2 pt-3 border-t border-line">
								<button
									type="button"
									onclick={() => { previewTpl = tpl; previewDevice = 'desktop'; previewCatalog = 'auto'; }}
									class="inline-flex min-h-[44px] flex-1 items-center justify-center gap-1.5 rounded-xl border border-control bg-surface px-3 text-sm font-medium text-ink hover:bg-tonal"
								>
									<Eye class="h-4 w-4" aria-hidden="true" />
									Pratinjau
								</button>
								<a
									href="/mulai?desain={tpl.id}&kategori={tpl.category}&layout={tpl.layoutId}"
									class="inline-flex min-h-[44px] flex-1 items-center justify-center gap-1.5 rounded-xl bg-accent px-3 text-sm font-semibold text-white hover:bg-accent-hover"
								>
									Pakai
									<ArrowRight class="h-4 w-4" aria-hidden="true" />
								</a>
							</div>
						</div>
					</article>
				{/each}
			</div>
		{/if}
	</main>

	<Footer />
</div>

<ModalDialog
	open={Boolean(previewTpl)}
	title={previewTpl?.name ?? 'Pratinjau Desain'}
	subtitle={previewTpl ? `${previewTpl.bestFor} · ${MODE_LABELS[previewTpl.mode]}` : ''}
	size="xl"
	onclose={() => (previewTpl = null)}
>
	{#if previewTpl}
		<div class="space-y-4">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<p class="text-xs text-ink-secondary">Tampilan interaktif penuh. Coba ubah gaya katalog atau ukuran layar langsung di bawah.</p>
				<div class="inline-flex rounded-xl border border-line bg-tonal p-1">
					<button
						type="button"
						onclick={() => (previewDevice = 'desktop')}
						aria-pressed={previewDevice === 'desktop'}
						class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium {previewDevice === 'desktop' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}"
					>
						<Monitor class="h-3.5 w-3.5" aria-hidden="true" />Desktop
					</button>
					<button
						type="button"
						onclick={() => (previewDevice = 'mobile')}
						aria-pressed={previewDevice === 'mobile'}
						class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium {previewDevice === 'mobile' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}"
					>
						<Smartphone class="h-3.5 w-3.5" aria-hidden="true" />Ponsel
					</button>
				</div>
			</div>

			<div class="flex flex-wrap items-center gap-1.5 rounded-xl border border-line bg-tonal/70 px-3 py-2">
				<span class="mr-1 text-[11px] font-semibold text-ink-muted">Gaya katalog:</span>
				<button
					type="button"
					onclick={() => (previewCatalog = 'auto')}
					aria-pressed={previewCatalog === 'auto'}
					class="min-h-[28px] rounded-full border px-2.5 text-[11px] font-medium transition-colors {previewCatalog === 'auto' ? 'border-accent bg-accent text-white' : 'border-line bg-surface text-ink-secondary hover:text-ink'}"
				>
					Bawaan ({catalogStyleLabel(resolveCatalogStyle(previewTpl.spec.design))})
				</button>
				{#each CATALOG_STYLE_META as opt (opt.id)}
					<button
						type="button"
						onclick={() => (previewCatalog = opt.id)}
						aria-pressed={previewCatalog === opt.id}
						class="min-h-[28px] rounded-full border px-2.5 text-[11px] font-medium transition-colors {previewCatalog === opt.id ? 'border-accent bg-accent text-white' : 'border-line bg-surface text-ink-secondary hover:text-ink'}"
					>
						{opt.shortLabel}
					</button>
				{/each}
			</div>

			<div class="flex justify-center rounded-2xl border border-line bg-tonal p-3">
				<div class="w-full overflow-hidden rounded-xl border border-line bg-white transition-all {previewDevice === 'mobile' ? 'max-w-[390px]' : ''}">
					<SiteRenderer
						spec={previewTpl.spec}
						mode="showcase"
						slug={previewTpl.sampleSlug}
						forcedCatalogStyle={previewCatalog}
					/>
				</div>
			</div>
		</div>
	{/if}
	{#snippet footer()}
		<button
			type="button"
			onclick={() => (previewTpl = null)}
			class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink hover:bg-tonal"
		>
			Tutup
		</button>
		{#if previewTpl}
			<a
				href="/mulai?desain={previewTpl.id}&kategori={previewTpl.category}&layout={previewTpl.layoutId}{previewCatalog !== 'auto' ? `&katalog=${previewCatalog}` : ''}"
				class="inline-flex min-h-[44px] items-center gap-1.5 rounded-xl bg-accent px-5 text-sm font-semibold text-white hover:bg-accent-hover"
			>
				Gunakan Desain Ini
				<ArrowRight class="h-4 w-4" aria-hidden="true" />
			</a>
		{/if}
	{/snippet}
</ModalDialog>
