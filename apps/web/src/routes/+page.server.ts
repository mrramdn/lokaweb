import type { PageServerLoad } from './$types';
import type { SiteRecord } from '$lib/types/site';

export const load: PageServerLoad = async ({ fetch }) => {
	let showcaseSites: SiteRecord[] = [];
	try {
		const res = await fetch('/api/public/showcase');
		if (res.ok) {
			const data = await res.json();
			showcaseSites = Array.isArray(data?.sites) ? data.sites : [];
		}
	} catch {
		showcaseSites = [];
	}

	return {
		showcaseSites
	};
};
