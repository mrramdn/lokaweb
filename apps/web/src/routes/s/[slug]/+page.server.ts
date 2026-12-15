import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import type { SiteRecord } from '$lib/types/site';

export const load: PageServerLoad = async ({ params, fetch }) => {
	const res = await fetch(`/api/public/sites/${encodeURIComponent(params.slug)}`);
	if (!res.ok) {
		throw error(404, 'Website yang kamu cari tidak ditemukan atau belum ditayangkan.');
	}
	const data = await res.json();
	const site: SiteRecord | undefined = data?.site;
	if (!site) {
		throw error(404, 'Website tidak ditemukan.');
	}
	return { site };
};
