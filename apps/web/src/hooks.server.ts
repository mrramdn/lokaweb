import type { Handle } from '@sveltejs/kit';

const API_BASE = (process.env.API_INTERNAL_URL || 'http://127.0.0.1:8080').replace(/\/$/, '');

export const handle: Handle = async ({ event, resolve }) => {
	const { pathname, search } = event.url;

	if (pathname.startsWith('/api/') || pathname.startsWith('/uploads/')) {
		const target = `${API_BASE}${pathname}${search}`;
		const headers = new Headers(event.request.headers);
		headers.delete('host');
		headers.delete('connection');

		const hasBody = event.request.method !== 'GET' && event.request.method !== 'HEAD';
		const upstream = await fetch(target, {
			method: event.request.method,
			headers,
			body: hasBody ? await event.request.arrayBuffer() : undefined,
			redirect: 'manual'
		});

		const resHeaders = new Headers(upstream.headers);
		resHeaders.delete('content-encoding');
		resHeaders.delete('content-length');

		return new Response(upstream.body, {
			status: upstream.status,
			statusText: upstream.statusText,
			headers: resHeaders
		});
	}

	return resolve(event);
};
