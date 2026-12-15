<script lang="ts">
	import type { PageData } from './$types';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';

	let { data }: { data: PageData } = $props();
	let site = $derived(data.site);
	let slug = $derived(site.slug ?? '');

	$effect(() => {
		const s = slug;
		if (!s) return;
		fetch(`/api/public/${encodeURIComponent(s)}/track`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ metric: 'view' })
		}).catch(() => {});
	});

	function trackWa() {
		if (!slug) return;
		fetch(`/api/public/${encodeURIComponent(slug)}/track`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ metric: 'wa_click' })
		}).catch(() => {});
	}

	let jsonLd = $derived(
		JSON.stringify({
			'@context': 'https://schema.org',
			'@type': 'LocalBusiness',
			name: site.spec.business.name,
			description: site.spec.business.tagline,
			address: {
				'@type': 'PostalAddress',
				addressLocality: site.spec.business.location.city,
				addressRegion: site.spec.business.location.province,
				streetAddress: site.spec.business.location.address,
				addressCountry: 'ID'
			}
		}).replace(/</g, '\\u003c')
	);
</script>

<svelte:head>
	<title>{site.spec.business.name} - {site.spec.business.tagline}</title>
	<meta name="description" content={site.spec.business.tagline} />
	<meta property="og:title" content={site.spec.business.name} />
	<meta property="og:description" content={site.spec.business.tagline} />
	{#if site.spec.hero.imageUrl}
		<meta property="og:image" content={site.spec.hero.imageUrl} />
	{/if}
	{@html `<script type="application/ld+json">${jsonLd}</script>`}
</svelte:head>

<SiteRenderer spec={site.spec} mode="live" {slug} ontrackwa={trackWa} />
