<script lang="ts">
	import { ArrowRight, Clock, Globe, MapPin, Package, ShieldCheck, Timer } from 'lucide-svelte';
	import type { SiteSpec } from '$lib/types/site';
	import { isOpenNow } from '$lib/utils/format';

	interface Props {
		spec: SiteSpec;
		lang: 'id' | 'en';
		onprimary: () => void;
		onsecondary: () => void;
	}

	let { spec, lang, onprimary, onsecondary }: Props = $props();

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
</script>

{#if layout === 'export'}
	<section style="background: var(--site-surface-alt); border-bottom: 1px solid var(--site-border);">
		<div class="site-pad-x mx-auto max-w-6xl py-12">
			<div class="site-hero-split">
				<div class="space-y-5">
					{#if badgeText}
						<span class="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-semibold" style="color: var(--site-primary); background: var(--site-bg); border-color: var(--site-border);">
							<ShieldCheck class="h-3.5 w-3.5" aria-hidden="true" />
							{badgeText}
						</span>
					{/if}
					<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-ink);">{headline}</h1>
					<p class="max-w-xl text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
					<div class="flex flex-wrap gap-3 pt-1">
						<button type="button" onclick={onprimary} class="inline-flex min-h-[48px] items-center gap-2 rounded-xl px-6 text-sm font-semibold transition-opacity hover:opacity-90" style="background: var(--site-primary); color: var(--site-primary-ink);">
							{ctaLabel}
							<ArrowRight class="h-4 w-4" aria-hidden="true" />
						</button>
						<button type="button" onclick={onsecondary} class="inline-flex min-h-[48px] items-center rounded-xl border px-5 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-bg);">
							{secondaryLabel}
						</button>
					</div>
				</div>
				{#if spec.hero.imageUrl}
					<div class="overflow-hidden rounded-2xl border" style="border-color: var(--site-border);">
						<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[3/2] w-full object-cover" />
					</div>
				{/if}
			</div>

			<div class="mt-10 grid grid-cols-2 gap-4 rounded-2xl border p-5 sm:grid-cols-4" style="background: var(--site-bg); border-color: var(--site-border);">
				<div class="space-y-1">
					<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><Package class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Min Order (MOQ)' : 'Minimal Order'}</div>
					<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.moqDefault || '-'}</p>
				</div>
				<div class="space-y-1">
					<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><ShieldCheck class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Capacity' : 'Kapasitas'}</div>
					<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.productionCapacity || '-'}</p>
				</div>
				<div class="space-y-1">
					<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><Globe class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Shipping Ports' : 'Pelabuhan'}</div>
					<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.shippingPorts || '-'}</p>
				</div>
				<div class="space-y-1">
					<div class="flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><Timer class="h-3.5 w-3.5" aria-hidden="true" />{isEn ? 'Lead Time' : 'Waktu Siap'}</div>
					<p class="tabular-nums text-sm font-semibold" style="color: var(--site-ink);">{spec.business.exportMeta.leadTime || '-'}</p>
				</div>
			</div>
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
	<section class="site-pad-x mx-auto max-w-6xl py-12 text-center">
		<div class="mx-auto max-w-3xl space-y-4">
			{#if badgeText}
				<p class="text-xs font-semibold uppercase tracking-[0.14em]" style="color: var(--site-ink-muted);">{badgeText}</p>
			{/if}
			<h1 class="site-heading-font site-hero-title font-medium" style="color: var(--site-ink);">{headline}</h1>
			<p class="mx-auto max-w-xl text-base leading-relaxed" style="color: var(--site-ink-muted);">{subheadline}</p>
			<div class="flex flex-wrap justify-center gap-3 pt-2">
				<button type="button" onclick={onprimary} class="inline-flex min-h-[48px] items-center gap-2 rounded-xl px-7 text-sm font-semibold" style="background: var(--site-primary); color: var(--site-primary-ink);">
					{ctaLabel}<ArrowRight class="h-4 w-4" aria-hidden="true" />
				</button>
				<button type="button" onclick={onsecondary} class="inline-flex min-h-[48px] items-center rounded-xl border px-6 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink); background: var(--site-surface);">
					{secondaryLabel}
				</button>
			</div>
		</div>
		{#if spec.hero.imageUrl}
			<div class="mt-10 overflow-hidden rounded-2xl border" style="border-color: var(--site-border);">
				<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[16/9] max-h-[460px] w-full object-cover" />
			</div>
		{/if}
	</section>
{:else}
	<section class="site-pad-x mx-auto max-w-6xl py-12" style={layout === 'artisan' ? 'background: var(--site-surface-alt);' : ''}>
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
				<div class="overflow-hidden rounded-2xl border shadow-[var(--shadow-sm)]" style="border-color: var(--site-border); background: var(--site-bg); padding: {layout === 'artisan' ? '10px' : '0'};">
					<img src={spec.hero.imageUrl} alt={spec.business.name} class="aspect-[3/2] w-full object-cover {layout === 'artisan' ? 'rounded-xl' : ''}" />
				</div>
			{/if}
		</div>
	</section>
{/if}
