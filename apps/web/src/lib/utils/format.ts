import type { SiteHourRow, SiteProduct, SiteSpec, Timezone } from '$lib/types/site';

export function formatRupiah(amount: number): string {
	if (!amount || amount <= 0) return 'Tanya harga';
	return new Intl.NumberFormat('id-ID', {
		style: 'currency',
		currency: 'IDR',
		maximumFractionDigits: 0
	}).format(amount);
}

export function parseIndonesianPrice(text: string): number {
	const cleaned = text.trim().toLowerCase();
	if (!cleaned) return 0;
	if (/^\d+(?:[.,]\d+)?\s*(?:gr|g|gram|kg|ml|l|liter|cm|mm|m)\b/.test(cleaned)) return 0;
	const jt = cleaned.match(/(\d+(?:[.,]\d+)?)\s*(?:juta|jt)\b/);
	if (jt) return Math.round(parseFloat(jt[1].replace(',', '.')) * 1_000_000);
	const rb = cleaned.match(/(\d+(?:[.,]\d+)?)\s*(?:ribu|rb|k)\b/);
	if (rb) return Math.round(parseFloat(rb[1].replace(',', '.')) * 1_000);
	const rp = cleaned.match(/(?:rp\.?\s*)?(\d{1,3}(?:\.\d{3})+|\d{4,9})\b/);
	if (rp) {
		const n = parseInt(rp[1].replace(/\./g, ''), 10);
		return n >= 500 ? n : 0;
	}
	return 0;
}

export function slugify(input: string): string {
	return input
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')
		.slice(0, 48);
}

export function normalizeWhatsapp(raw: string): string {
	let digits = raw.replace(/\D/g, '');
	if (!digits) return '';
	if (digits.startsWith('0')) digits = '62' + digits.slice(1);
	else if (digits.startsWith('8')) digits = '62' + digits;
	return digits.slice(0, 15);
}

export function buildWhatsAppUrl(rawPhone: string, message: string): string {
	const phone = normalizeWhatsapp(rawPhone);
	if (!phone) return '';
	return `https://wa.me/${phone}?text=${encodeURIComponent(message)}`;
}

export function isOpenNow(
	hours: SiteHourRow[],
	timezone: Timezone,
	lang: 'id' | 'en' = 'id'
): { isOpen: boolean; label: string } {
	const tzMap: Record<Timezone, string> = {
		WIB: 'Asia/Jakarta',
		WITA: 'Asia/Makassar',
		WIT: 'Asia/Jayapura'
	};
	try {
		const parts = new Intl.DateTimeFormat('en-GB', {
			timeZone: tzMap[timezone],
			hour: '2-digit',
			minute: '2-digit',
			hour12: false
		}).formatToParts(new Date());
		const hh = parseInt(parts.find((p) => p.type === 'hour')?.value ?? '0', 10);
		const mm = parseInt(parts.find((p) => p.type === 'minute')?.value ?? '0', 10);
		const cur = hh * 60 + mm;
		if (!hours.length) {
			return {
				isOpen: true,
				label: lang === 'en' ? 'Contact for hours' : 'Hubungi untuk jam buka'
			};
		}
		const row = hours[0];
		const [oh, om] = row.open.replace(':', '.').split('.').map((x) => parseInt(x, 10) || 0);
		const [ch, cm] = row.close.replace(':', '.').split('.').map((x) => parseInt(x, 10) || 0);
		const openMin = oh * 60 + om;
		const closeMin = ch * 60 + cm;
		const open = closeMin >= openMin ? cur >= openMin && cur <= closeMin : cur >= openMin || cur <= closeMin;
		return {
			isOpen: open,
			label:
				lang === 'en'
					? open
						? `Open now (${row.open} - ${row.close} ${timezone})`
						: `Closed now (opens ${row.open} ${timezone})`
					: open
						? `Sedang buka (${row.open} - ${row.close} ${timezone})`
						: `Tutup saat ini (buka ${row.open} ${timezone})`
		};
	} catch {
		return {
			isOpen: true,
			label: lang === 'en' ? `Hours (${timezone})` : `Jam buka (${timezone})`
		};
	}
}

export function buildOrderMessage(
	spec: SiteSpec,
	items: Array<{ product: SiteProduct; qty: number }>,
	details: { customerName: string; fulfillment: string; payment: string; notes: string; siteUrl?: string }
): string {
	const lines = [`Halo ${spec.business.name}, saya ingin memesan:`];
	let total = 0;
	for (const i of items) {
		if (i.product.price > 0) {
			const sub = i.product.price * i.qty;
			total += sub;
			lines.push(`- ${i.qty}x ${i.product.name} (${formatRupiah(i.product.price)}) = ${formatRupiah(sub)}`);
		} else {
			lines.push(`- ${i.qty}x ${i.product.name} (minta info harga)`);
		}
	}
	lines.push('');
	lines.push(total > 0 ? `Total sementara: ${formatRupiah(total)}` : 'Total: mohon konfirmasi harga');
	lines.push(`Nama: ${details.customerName || '-'}`);
	lines.push(`Pengiriman: ${details.fulfillment || '-'}`);
	lines.push(`Pembayaran: ${details.payment || '-'}`);
	if (details.notes.trim()) lines.push(`Catatan: ${details.notes.trim()}`);
	if (details.siteUrl) lines.push('', `Dari ${details.siteUrl}`);
	return lines.join('\n');
}

export function detectHintFromStory(story: string): { category: string; city: string; province: string; timezone: Timezone } {
	const s = story.toLowerCase();
	let category = 'lainnya';
	if (/ekspor|export|fob|cif|moq|rfq|buyer/.test(s)) category = 'ekspor';
	else if (/kopi|coffee|roastery|arabika|robusta|teh|minuman/.test(s)) category = 'kopi';
	else if (/kue|bakery|roti|bolu|barongko|jajanan|snack/.test(s)) category = 'kue';
	else if (/warung|rumah makan|rendang|nasi|bakso|soto|katering|kuliner/.test(s)) category = 'kuliner';
	else if (/tenun|batik|kerajinan|rotan|furnitur|kriya/.test(s)) category = 'kerajinan';
	else if (/fashion|baju|hijab|butik|jaket|celana|kaos|pakaian|streetwear/.test(s)) category = 'fashion';
	else if (/jasa|laundry|cuci sepatu|bengkel|salon|studio/.test(s)) category = 'jasa';

	const map: Array<[string, string, string, Timezone]> = [
		['takengon', 'Takengon', 'Aceh', 'WIB'],
		['banda aceh', 'Banda Aceh', 'Aceh', 'WIB'],
		['padang', 'Padang', 'Sumatera Barat', 'WIB'],
		['medan', 'Medan', 'Sumatera Utara', 'WIB'],
		['jakarta', 'Jakarta', 'DKI Jakarta', 'WIB'],
		['bandung', 'Bandung', 'Jawa Barat', 'WIB'],
		['semarang', 'Semarang', 'Jawa Tengah', 'WIB'],
		['jepara', 'Jepara', 'Jawa Tengah', 'WIB'],
		['yogyakarta', 'Yogyakarta', 'DI Yogyakarta', 'WIB'],
		['surabaya', 'Surabaya', 'Jawa Timur', 'WIB'],
		['denpasar', 'Denpasar', 'Bali', 'WITA'],
		['makassar', 'Makassar', 'Sulawesi Selatan', 'WITA'],
		['kupang', 'Kupang', 'Nusa Tenggara Timur', 'WITA'],
		['ambon', 'Ambon', 'Maluku', 'WIT'],
		['jayapura', 'Jayapura', 'Papua', 'WIT']
	];
	for (const [key, city, province, timezone] of map) {
		if (s.includes(key)) return { category, city, province, timezone };
	}
	return { category, city: '', province: '', timezone: 'WIB' };
}

export function stageTiltTransform(e: PointerEvent, maxDeg = 5): string {
	if (e.pointerType !== 'mouse') return '';
	if (typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
		return '';
	}
	const el = e.currentTarget as HTMLElement | null;
	if (!el) return '';
	const rect = el.getBoundingClientRect();
	if (!rect.width || !rect.height) return '';
	const px = (e.clientX - rect.left) / rect.width - 0.5;
	const py = (e.clientY - rect.top) / rect.height - 0.5;
	const rx = (-py * maxDeg * 2).toFixed(2);
	const ry = (px * maxDeg * 2).toFixed(2);
	return `perspective(900px) rotateX(${rx}deg) rotateY(${ry}deg) scale(1.015)`;
}
