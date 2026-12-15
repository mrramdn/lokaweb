<script lang="ts">
	import { ArrowRight, CheckCircle2, Clock, Globe, MapPin, Package, ShieldCheck, Timer } from 'lucide-svelte';
	import type { SiteSpec } from '$lib/types/site';
	import { isOpenNow, stageTiltTransform } from '$lib/utils/format';

	interface Props {
		spec: SiteSpec;
		lang: 'id' | 'en';
		onprimary: () => void;
		onsecondary: () => void;
	}

	let { spec, lang, onprimary, onsecondary }: Props = $props();
	let exportTilt = $state('');

	let isEn = $derived(lang === 'en');
	let headline = $derived((isEn && spec.hero.headlineEn) || spec.hero.headline || spec.business.name);
	let subheadline = $derived((isEn && spec.hero.subheadlineEn) || spec.hero.subheadline || spec.business.tagline);
	let ctaLabel = $derived((isEn && spec.hero.ctaLabelEn) || spec.hero.ctaLabel || (isEn ? 'Browse Catalog' : 'Lihat Katalog'));
	let badgeText = $derived((isEn && spec.hero.badgeTextEn) || spec.hero.badgeText);
	let layout = $derived(spec.design.layoutId);
	let openStatus = $derived(isOpenNow(spec.business.hours, spec.business.timezone, lang));
	let locationLabel = $derived([spec.business.location.city, spec.business.location.province].filter(Boolean).join(', '));
	let secondaryLabel = $derived(
		spec.business.mode === 'export_b2b'
			? isEn ? 'Browse Catalog' : 'Lihat Katalog'
			: isEn ? 'Location & Hours' : 'Lokasi & Jam Buka'
	);
	let hasExportSpecs = $derived(
		Boolean(
			spec.business.exportMeta.moqDefault ||
				spec.business.exportMeta.productionCapacity ||
				spec.business.exportMeta.shippingPorts ||
				spec.business.exportMeta.leadTime
		)
	);
</script>

{#if layout === 'export'}
	<!-- Deep solid brand stage inspired by Vanilla Vieny-Su & Indcocopro -->
	<section class="relative overflow-hidden" style="background: var(--site-primary); color: var(--site-primary-ink);">
		<div
			aria-hidden="true"
			class="site-heading-font pointer-events-none absolute -top-6 right-4 select-none text-[5.5rem] font-semibold uppercase leading-none opacity-[0.06] sm:text-[9rem]"
		>
			{spec.business.name.split(' ')[0]}
		</div>
		<div class="site-pad-x relative mx-auto max-w-6xl py-12 sm:py-14">
			<div class="site-hero-split">
				<div class="space-y-5">
					{#if badgeText}
						<span
							class="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-semibold"
							style="background: color-mix(in srgb, var(--site-primary-ink) 12%, transparent); border-color: color-mix(in srgb, var(--site-primary-ink) 28%, transparent); color: var(--site-primary-ink);"
						>
							<ShieldCheck class="h-3.5 w-3.5" aria-hidden="true" />
							{badgeText}
						</span>
					{/if}
					<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-primary-ink);">{headline}</h1>
					<p class="max-w-xl text-base leading-relaxed opacity-85" style="color: var(--site-primary-ink);">{subheadline}</p>
					<div class="flex flex-wrap gap-3 pt-1">
						<button
							type="button"
							onclick={onprimary}
							class="inline-flex min-h-[48px] items-center gap-2 rounded-full px-6 text-sm font-semibold transition-transform hover:scale-[1.02]"
							style="background: var(--site-primary-ink); color: var(--site-primary);"
						>
							{ctaLabel}
							<ArrowRight class="h-4 w-4" aria-hidden="true" />
						</button>
						<button
							type="button"
							onclick={onsecondary}
							class="inline-flex min-h-[48px] items-center rounded-full border px-5 text-sm font-medium transition-colors"
							style="border-color: color-mix(in srgb, var(--site-primary-ink) 38%, transparent); color: var(--site-primary-ink); background: transparent;"
						>
							{secondaryLabel}
						</button>
					</div>
				</div>

				{#if spec.hero.imageUrl}
					<!-- svelte-ignore a11y_no_static_element_interactions -->
					<div
						class="product-stage-3d overflow-hidden rounded-3xl border p-2 shadow-[var(--shadow-lg)]"
						style="border-color: color-mix(in srgb, var(--site-primary-ink) 24%, transparent); background: color-mix(in srgb, var(--site-primary-ink) 10%, transparent); transform: {exportTilt || 'none'};"
						onpointermove={(e) => (exportTilt = stageTiltTransform(e, 4.5))}
						onpointerleave={() => (exportTilt = '')}
					>
						<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[3/2] w-full rounded-2xl object-cover" />
					</div>
				{/if}
			</div>

			{#if hasExportSpecs || spec.business.mode === 'export_b2b'}
				<div class="mt-10 grid grid-cols-2 gap-4 rounded-2xl border p-5 sm:grid-cols-4" style="background: var(--site-bg); border-color: var(--site-border); color: var(--site-ink);">
					<div class="space-y-1">
						<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><Package class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Min Order (MOQ)' : 'Minimal Order'}</div>
						<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.moqDefault || 'Fleksibel'}</p>
					</div>
					<div class="space-y-1">
						<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><ShieldCheck class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Capacity' : 'Kapasitas'}</div>
						<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.productionCapacity || 'Sesuai pesanan'}</p>
					</div>
					<div class="space-y-1">
						<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><Globe class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Shipping Ports' : 'Pelabuhan'}</div>
						<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.shippingPorts || 'Seluruh Indonesia'}</p>
					</div>
					<div class="space-y-1">
						<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><Timer class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Lead Time' : 'Waktu Siap'}</div>
						<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.leadTime || 'Terjadwal'}</p>
					</div>
				</div>
			{/if}
		</div>
	</section>
{:else if layout === 'culinary'}
	<section class="site-pad-x mx-auto max-w-6xl py-10">
		<div class="overflow-hidden rounded-3xl border" style="border-color: var(--site-border); background: var(--site-surface);">
			{#if spec.hero.imageUrl}
				<div class="relative">
					<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[16/9] max-h-[420px] w-full object-cover" />
					<div class="absolute inset-x-0 bottom-0 h-28" style="background: linear-gradient(to top, rgba(15,23,42,0.72), transparent);" aria-hidden="true"></div>
					<div class="absolute right-4 bottom-4 left-4 flex flex-wrap items-center justify-between gap-2 text-white">
						<span class="inline-flex items-center gap-1.5 rounded-full bg-white/95 px-3 py-1 text-xs font-semibold text-[#1f2328]">
							<span class="h-2 w-2 rounded-full" style="background: {openStatus.isOpen ? '#15803d' : '#b91c1c'};" aria-hidden="true"></span>
							{openStatus.label}
						</span>
						{#if locationLabel}
							<span class="inline-flex items-center gap-1 rounded-full bg-black/55 px-3 py-1 text-xs font-medium backdrop-blur-sm">
								<MapPin class="h-3.5 w-3.5" aria-hidden="true" />{locationLabel}
							</span>
						{/if}
					</div>
				</div>
			{/if}
			<div class="flex flex-col gap-5 p-6 sm:p-8">
				<div class="space-y-2.5">
					{#if badgeText}
						<p class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{badgeText}</p>
					{/if}
					<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-ink);">{headline}</h1>
					<p class="max-w-2xl text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
				</div>
				<div class="flex flex-wrap gap-3">
					<button type="button" onclick={onprimary} class="inline-flex min-h-[48px] items-center gap-2 rounded-xl px-6 text-sm font-semibold" style="background: var(--site-primary); color: var(--site-primary-ink);">
						{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
					<button type="button" onclick={onsecondary} class="inline-flex min-h-[48px] items-center rounded-xl border px-5 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-bg);">
						{secondaryLabel}
					</button>
				</div>
			</div>
		</div>
	</section>
{:else if layout === 'boutique'}
	<!-- Minimalist centered editorial lookbook hero inspired by SaintP & Telepati.che -->
	<section class="site-pad-x mx-auto max-w-6xl py-10 sm:py-12">
		<div class="mx-auto max-w-3xl space-y-4 text-center">
			{#if badgeText}
				<p class="text-xs font-semibold uppercase tracking-[0.2em]" style="color: var(--site-ink-muted);">{badgeText}</p>
			{/if}
			<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-ink);">{headline}</h1>
			<p class="mx-auto max-w-xl text-sm leading-relaxed sm:text-base" style="color: var(--site-ink-muted);">{subheadline}</p>
			<div class="flex flex-wrap items-center justify-center gap-3 pt-2">
				<button type="button" onclick={onprimary} class="inline-flex min-h-[46px] items-center gap-2 rounded-full px-7 text-sm font-semibold transition-opacity hover:opacity-90" style="background: var(--site-primary); color: var(--site-primary-ink);">
					{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
				</button>
				<button type="button" onclick={onsecondary} class="inline-flex min-h-[46px] items-center rounded-full border px-6 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-surface);">
					{secondaryLabel}
				</button>
			</div>
		</div>
		{#if spec.hero.imageUrl}
			<div class="relative mt-8 overflow-hidden rounded-3xl border" style="border-color: var(--site-border); background: var(--site-surface-alt);">
				<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[16/9] max-h-[460px] w-full object-cover" />
				{#if locationLabel}
					<div class="flex flex-wrap items-center justify-between gap-2 border-t px-5 py-3 text-xs" style="border-color: var(--site-border); background: var(--site-surface); color: var(--site-ink-muted);">
						<span class="inline-flex items-center gap-1.5 font-medium" style="color: var(--site-ink);">
							<MapPin class="h-3.5 w-3.5" style="color: var(--site-primary);" aria-hidden="true" />{locationLabel}
						</span>
						<span>{openStatus.label}</span>
					</div>
				{/if}
			</div>
		{/if}
	</section>
{:else if layout === 'artisan'}
	<!-- Visual-left / Story-right double-matted gallery layout -->
	<section style="background: var(--site-surface-alt); border-bottom: 1px solid var(--site-border);">
		<div class="site-pad-x mx-auto max-w-6xl py-12">
			<div class="site-hero-split-rev">
				{#if spec.hero.imageUrl}
					<div class="overflow-hidden rounded-2xl border p-2.5 shadow-[var(--shadow-sm)]" style="border-color: var(--site-border); background: var(--site-bg);">
						<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[4/3] w-full rounded-xl object-cover" />
					</div>
				{/if}
				<div class="space-y-5">
					{#if badgeText}
						<span class="inline-flex items-center rounded-full border px-3 py-1 text-xs font-semibold uppercase tracking-wider" style="color: var(--site-primary); background: var(--site-bg); border-color: var(--site-border);">
							{badgeText}
						</span>
					{/if}
					<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-ink);">{headline}</h1>
					<p class="max-w-xl text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
					<div class="flex flex-wrap items-center gap-3 border-y py-3 text-xs" style="border-color: var(--site-border); color: var(--site-ink-muted);">
						{#if locationLabel}
							<span class="inline-flex items-center gap-1.5 font-medium" style="color: var(--site-ink);"><MapPin class="h-3.5 w-3.5" style="color: var(--site-primary);" aria-hidden="true" />{locationLabel}</span>
						{/if}
						<span class="inline-flex items-center gap-1.5"><Clock class="h-3.5 w-3.5" aria-hidden="true" />{openStatus.label}</span>
					</div>
					<div class="flex flex-wrap gap-3">
						<button type="button" onclick={onprimary} class="inline-flex min-h-[48px] items-center gap-2 rounded-xl px-6 text-sm font-semibold" style="background: var(--site-primary); color: var(--site-primary-ink);">
							{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
						</button>
						<button type="button" onclick={onsecondary} class="inline-flex min-h-[48px] items-center rounded-xl border px-5 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-bg);">
							{secondaryLabel}
						</button>
					</div>
				</div>
			</div>
		</div>
	</section>
{:else if layout === 'gallery'}
	<!-- Architectural exhibition gallery hero inspired by Oaken Lab -->
	<section class="site-pad-x mx-auto max-w-6xl py-12 sm:py-16" style="background: var(--site-bg);">
		<div class="site-hero-split">
			<div class="space-y-6">
				{#if badgeText}
					<p class="text-[11px] font-semibold uppercase tracking-[0.22em]" style="color: var(--site-primary);">
						{badgeText}
					</p>
				{/if}
				<h1 class="site-heading-font site-hero-title font-normal" style="color: var(--site-ink);">{headline}</h1>
				<div class="h-px w-14" style="background: var(--site-primary);" aria-hidden="true"></div>
				<p class="max-w-lg text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
				<div class="flex flex-wrap gap-3 pt-1">
					<button
						type="button"
						onclick={onprimary}
						class="inline-flex min-h-[48px] items-center gap-2 rounded-md px-6 text-sm font-semibold transition-opacity hover:opacity-90"
						style="background: var(--site-primary); color: var(--site-primary-ink);"
					>
						{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
					<button
						type="button"
						onclick={onsecondary}
						class="inline-flex min-h-[48px] items-center rounded-md border px-5 text-sm font-medium"
						style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-surface);"
					>
						{secondaryLabel}
					</button>
				</div>
				{#if locationLabel}
					<p class="flex flex-wrap items-center gap-3 text-xs tracking-wide" style="color: var(--site-ink-muted);">
						<span class="inline-flex items-center gap-1.5"><MapPin class="h-3.5 w-3.5" style="color: var(--site-primary);" aria-hidden="true" />{locationLabel}</span>
						<span>{openStatus.label}</span>
					</p>
				{/if}
			</div>
			{#if spec.hero.imageUrl}
				<div class="mx-auto w-full max-w-[420px] rounded-md p-3 shadow-[var(--shadow-lg)]" style="background: #f4f4f1;">
					<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[4/5] w-full rounded-sm object-cover" />
					<div class="mt-2.5 flex items-center justify-between px-1 text-[11px] font-medium uppercase tracking-[0.14em] text-[#3f3f46]">
						<span class="truncate">{spec.business.name}</span>
						<span>{spec.business.timezone}</span>
					</div>
				</div>
			{/if}
		</div>
	</section>
{:else if layout === 'pantry'}
	<!-- High-energy vibrant packaging poster hero inspired by Graza -->
	<section class="site-pad-x mx-auto max-w-6xl py-8 sm:py-10" style="background: var(--site-bg);">
		<div class="overflow-hidden rounded-[28px] border shadow-[var(--shadow-sm)]" style="border-color: var(--site-border); background: var(--site-surface);">
			{#if spec.hero.imageUrl}
				<div class="relative">
					<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[16/10] max-h-[440px] w-full object-cover" />
					<div class="absolute top-4 left-4 right-4 flex flex-wrap items-center justify-between gap-2">
						{#if badgeText}
							<span class="inline-flex items-center rounded-full px-3.5 py-1 text-xs font-semibold shadow-sm" style="background: var(--site-primary); color: var(--site-primary-ink);">
								{badgeText}
							</span>
						{/if}
						<span class="inline-flex items-center gap-1.5 rounded-full bg-white/95 px-3 py-1 text-xs font-semibold text-[#1f2328] shadow-sm">
							<span class="h-2 w-2 rounded-full" style="background: {openStatus.isOpen ? '#15803d' : '#b91c1c'};" aria-hidden="true"></span>
							{openStatus.label}
						</span>
					</div>
				</div>
			{/if}
			<div class="site-pantry-bar p-6 sm:p-8">
				<div class="space-y-2.5">
					<h1 class="site-heading-font site-hero-title font-bold tracking-tight" style="color: var(--site-ink);">{headline}</h1>
					<p class="max-w-2xl text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
				</div>
				<div class="site-pantry-actions">
					<button
						type="button"
						onclick={onprimary}
						class="inline-flex min-h-[50px] items-center justify-center gap-2 rounded-full px-7 text-sm font-semibold shadow-sm transition-transform hover:scale-[1.01]"
						style="background: var(--site-primary); color: var(--site-primary-ink);"
					>
						{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
					<button
						type="button"
						onclick={onsecondary}
						class="inline-flex min-h-[50px] items-center justify-center rounded-full border px-5 text-sm font-semibold"
						style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-bg);"
					>
						{secondaryLabel}
					</button>
				</div>
			</div>
		</div>
	</section>
{:else if layout === 'minimal'}
	<!-- Serene frosted shoji card hero inspired by Kurasu Kyoto & SukkhaCitta -->
	<section class="site-pad-x mx-auto max-w-6xl py-6 sm:py-10" style="background: var(--site-bg);">
		<div class="site-shoji-hero overflow-hidden rounded-sm border" style="border-color: var(--site-border); background: var(--site-surface);">
			{#if spec.hero.imageUrl}
				<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[16/10] max-h-[470px] min-h-[240px] w-full object-cover" />
			{/if}
			<div
				class="{spec.hero.imageUrl ? 'site-shoji-card' : ''} space-y-4 rounded-sm p-6 sm:p-7"
				style="background: color-mix(in srgb, var(--site-bg) 90%, transparent);"
			>
				{#if badgeText}
					<p class="text-[11px] font-semibold uppercase tracking-[0.2em]" style="color: var(--site-ink-muted);">{badgeText}</p>
				{/if}
				<h1 class="site-heading-font site-hero-title font-normal" style="color: var(--site-ink);">{headline}</h1>
				<p class="text-sm leading-relaxed sm:text-base" style="color: var(--site-ink-muted);">{subheadline}</p>
				<div class="flex flex-wrap items-center gap-3 border-y py-2.5 text-xs" style="border-color: var(--site-border); color: var(--site-ink-muted);">
					{#if locationLabel}
						<span class="inline-flex items-center gap-1"><MapPin class="h-3.5 w-3.5" aria-hidden="true" />{locationLabel}</span>
					{/if}
					<span>{openStatus.label}</span>
				</div>
				<div class="flex flex-wrap gap-2.5 pt-1">
					<button
						type="button"
						onclick={onprimary}
						class="inline-flex min-h-[44px] items-center gap-2 rounded-sm px-5 text-xs font-semibold uppercase tracking-wider"
						style="background: var(--site-primary); color: var(--site-primary-ink);"
					>
						{ctaLabel}<ArrowRight class="h-3.5 w-3.5" aria-hidden="true" />
					</button>
					<button
						type="button"
						onclick={onsecondary}
						class="inline-flex min-h-[44px] items-center rounded-sm border px-4 text-xs font-semibold uppercase tracking-wider"
						style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-bg);"
					>
						{secondaryLabel}
					</button>
				</div>
			</div>
		</div>
	</section>
{:else if layout === 'service'}
	<!-- Structured service studio hero with inline guarantee strip -->
	<section class="site-pad-x mx-auto max-w-6xl py-12" style="background: var(--site-bg);">
		<div class="site-hero-split">
			<div class="space-y-5">
				<div class="flex flex-wrap items-center gap-2">
					<span class="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-semibold" style="color: var(--site-ink); background: var(--site-surface); border-color: var(--site-border);">
						<span class="h-2 w-2 rounded-full" style="background: {openStatus.isOpen ? '#15803d' : '#b91c1c'};" aria-hidden="true"></span>
						{openStatus.label}
					</span>
					{#if badgeText}
						<span class="rounded-full px-3 py-1 text-xs font-semibold" style="background: var(--site-surface-alt); color: var(--site-primary);">{badgeText}</span>
					{/if}
				</div>
				<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-ink);">{headline}</h1>
				<p class="max-w-xl text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
				<div class="flex flex-wrap gap-3 pt-1">
					<button type="button" onclick={onprimary} class="inline-flex min-h-[48px] items-center gap-2 rounded-xl px-6 text-sm font-semibold" style="background: var(--site-primary); color: var(--site-primary-ink);">
						{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
					<button type="button" onclick={onsecondary} class="inline-flex min-h-[48px] items-center rounded-xl border px-5 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-surface);">
						{secondaryLabel}
					</button>
				</div>
				{#if spec.highlights.length > 0}
					<div class="flex flex-wrap gap-x-5 gap-y-2 pt-2 text-xs font-medium" style="color: var(--site-ink);">
						{#each spec.highlights.slice(0, 3) as hl (hl.id)}
							<span class="inline-flex items-center gap-1.5">
								<CheckCircle2 class="h-3.5 w-3.5 shrink-0" style="color: var(--site-primary);" aria-hidden="true" />
								{(isEn && hl.titleEn) || hl.title}
							</span>
						{/each}
					</div>
				{/if}
			</div>
			{#if spec.hero.imageUrl}
				<div class="overflow-hidden rounded-2xl border shadow-[var(--shadow-sm)]" style="border-color: var(--site-border); background: var(--site-surface);">
					<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[3/2] w-full object-cover" />
				</div>
			{/if}
		</div>
	</section>
{:else}
	<section class="site-pad-x mx-auto max-w-6xl py-12">
		<div class="site-hero-split">
			<div class="space-y-5">
				{#if badgeText}
					<span class="inline-flex items-center rounded-full border px-3 py-1 text-xs font-semibold" style="color: var(--site-primary); background: var(--site-surface-alt); border-color: var(--site-border);">
						{badgeText}
					</span>
				{/if}
				<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-ink);">{headline}</h1>
				<p class="max-w-xl text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
				<div class="flex flex-wrap items-center gap-3 text-xs" style="color: var(--site-ink-muted);">
					<span class="inline-flex items-center gap-1.5 font-medium" style="color: var(--site-ink);">
						<Clock class="h-3.5 w-3.5" style="color: var(--site-primary);" aria-hidden="true" />{openStatus.label}
					</span>
					{#if locationLabel}
						<span class="inline-flex items-center gap-1"><MapPin class="h-3.5 w-3.5" aria-hidden="true" />{locationLabel}</span>
					{/if}
				</div>
				<div class="flex flex-wrap gap-3 pt-1">
					<button type="button" onclick={onprimary} class="inline-flex min-h-[48px] items-center gap-2 rounded-xl px-6 text-sm font-semibold" style="background: var(--site-primary); color: var(--site-primary-ink);">
						{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
					<button type="button" onclick={onsecondary} class="inline-flex min-h-[48px] items-center rounded-xl border px-5 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-surface);">
						{secondaryLabel}
					</button>
				</div>
			</div>
			{#if spec.hero.imageUrl}
				<div class="overflow-hidden rounded-2xl border shadow-[var(--shadow-sm)]" style="border-color: var(--site-border); background: var(--site-bg);">
					<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[3/2] w-full object-cover" />
				</div>
			{/if}
		</div>
	</section>
{/if}
