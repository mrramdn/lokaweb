<script lang="ts">
	import {
		Award,
		CheckCircle2,
		ExternalLink,
		Mail,
		MapPin,
		MessageCircle,
		Send,
		ShieldCheck
	} from 'lucide-svelte';
	import {
		BADGE_LABELS,
		FULFILLMENT_LABELS,
		PAYMENT_LABELS,
		type SectionType,
		type SiteProduct,
		type SiteSpec
	} from '$lib/types/site';
	import { buildWhatsAppUrl, isOpenNow } from '$lib/utils/format';

	interface Props {
		type: SectionType;
		spec: SiteSpec;
		lang: 'id' | 'en';
		mode: 'preview' | 'showcase' | 'live';
		slug?: string | null;
		preselectedProduct?: SiteProduct | null;
		ontrackwa?: () => void;
	}

	let { type, spec, lang, mode, slug = null, preselectedProduct = null, ontrackwa }: Props = $props();
	let isEn = $derived(lang === 'en');
	let openStatus = $derived(isOpenNow(spec.business.hours, spec.business.timezone, lang));

	// RFQ Form State
	let buyerName = $state('');
	let companyName = $state('');
	let buyerContact = $state('');
	let country = $state('');
	let productName = $state('');
	let quantity = $state('');
	let notes = $state('');
	let sending = $state(false);
	let sent = $state(false);
	let errMsg = $state('');

	$effect(() => {
		productName = preselectedProduct?.name || spec.products[0]?.name || '';
	});

	async function submitRfq(e: Event) {
		e.preventDefault();
		errMsg = '';
		if (buyerName.trim().length < 2 || buyerContact.trim().length < 5) {
			errMsg = isEn ? 'Please enter your name and email/WhatsApp.' : 'Mohon isi nama dan email/WhatsApp.';
			return;
		}
		if (mode !== 'live' || !slug) {
			sent = true;
			return;
		}
		sending = true;
		try {
			const res = await fetch(`/api/public/${encodeURIComponent(slug)}/inquiries`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					type: 'rfq',
					buyerName: buyerName.trim(),
					buyerContact: buyerContact.trim(),
					companyName: companyName.trim(),
					country: country.trim() || 'Indonesia',
					summary: `RFQ: ${productName || spec.business.name}${quantity ? ` (${quantity})` : ''}`,
					totalAmount: 0,
					details: { product: productName, quantity, notes }
				})
			});
			if (!res.ok) {
				const d = await res.json().catch(() => null);
				errMsg = d?.error || 'Gagal mengirim permintaan.';
			} else {
				sent = true;
			}
		} catch {
			errMsg = 'Koneksi terputus. Coba lagi.';
		} finally {
			sending = false;
		}
	}
</script>

{#if type === 'highlights' && spec.highlights.length > 0}
	<section class="site-pad-x mx-auto max-w-6xl border-t py-12" style="border-color: var(--site-border);">
		<div class="site-grid-3">
			{#each spec.highlights as item (item.id)}
				<div class="rounded-2xl border p-5" style="background: var(--site-surface); border-color: var(--site-border);">
					<div class="inline-flex h-10 w-10 items-center justify-center rounded-xl" style="background: var(--site-surface-alt); color: var(--site-primary);">
						<ShieldCheck class="h-5 w-5" aria-hidden="true" />
					</div>
					<h3 class="mt-4 text-base font-semibold" style="color: var(--site-ink);">{(isEn && item.titleEn) || item.title}</h3>
					<p class="mt-1.5 text-sm leading-relaxed" style="color: var(--site-ink-muted);">{(isEn && item.descriptionEn) || item.description}</p>
				</div>
			{/each}
		</div>
	</section>
{:else if type === 'about' && spec.business.story}
	<section id="tentang" class="site-pad-x mx-auto max-w-6xl border-t py-12" style="border-color: var(--site-border);">
		<div class="site-grid-2 items-start">
			<div>
				<p class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{isEn ? 'Our Story' : 'Cerita Usaha'}</p>
				<h2 class="site-heading-font mt-2 text-2xl font-semibold sm:text-3xl" style="color: var(--site-ink);">{spec.business.name}</h2>
				{#if spec.business.location.city}
					<p class="mt-2 inline-flex items-center gap-1.5 text-sm" style="color: var(--site-ink-muted);">
						<MapPin class="h-4 w-4" aria-hidden="true" />{[spec.business.location.city, spec.business.location.province].filter(Boolean).join(', ')}
					</p>
				{/if}
			</div>
			<p class="text-base leading-relaxed" style="color: var(--site-ink);">{(isEn && spec.business.storyEn) || spec.business.story}</p>
		</div>
	</section>
{:else if type === 'trust' && spec.business.badges.filter((b) => b.number.trim()).length > 0}
	<section class="site-pad-x mx-auto max-w-6xl border-t py-10" style="border-color: var(--site-border);">
		<h2 class="site-heading-font text-xl font-semibold sm:text-2xl" style="color: var(--site-ink);">
			{isEn ? 'Credentials & Registrations' : 'Legalitas & Sertifikasi'}
		</h2>
		<div class="site-grid-3 mt-5">
			{#each spec.business.badges.filter((b) => b.number.trim()) as b, i (`${b.type}-${i}`)}
				<div class="flex items-start gap-3 rounded-xl border p-4" style="background: var(--site-surface-alt); border-color: var(--site-border);">
					<Award class="mt-0.5 h-5 w-5 shrink-0" style="color: var(--site-primary);" aria-hidden="true" />
					<div>
						<p class="text-sm font-semibold" style="color: var(--site-ink);">{BADGE_LABELS[b.type]}</p>
						<p class="tabular-nums mt-0.5 text-xs" style="color: var(--site-ink-muted);">{b.number}</p>
					</div>
				</div>
			{/each}
		</div>
	</section>
{:else if type === 'testimonials' && spec.testimonials.length > 0}
	<section class="site-pad-x mx-auto max-w-6xl border-t py-12" style="border-color: var(--site-border);">
		<h2 class="site-heading-font text-2xl font-semibold sm:text-3xl" style="color: var(--site-ink);">{isEn ? 'Customer Reviews' : 'Cerita Pelanggan'}</h2>
		<div class="site-grid-2 mt-6">
			{#each spec.testimonials as t (t.id)}
				<blockquote class="rounded-2xl border p-6" style="background: var(--site-surface); border-color: var(--site-border);">
					<p class="text-sm leading-relaxed" style="color: var(--site-ink);">&ldquo;{(isEn && t.quoteEn) || t.quote}&rdquo;</p>
					<footer class="mt-4 border-t pt-3" style="border-color: var(--site-border);">
						<p class="text-sm font-semibold" style="color: var(--site-ink);">{t.author}</p>
						<p class="text-xs" style="color: var(--site-ink-muted);">{t.role}</p>
					</footer>
				</blockquote>
			{/each}
		</div>
	</section>
{:else if type === 'faq' && spec.faqs.length > 0}
	<section id="faq" class="site-pad-x mx-auto max-w-6xl border-t py-12" style="border-color: var(--site-border);">
		<div class="max-w-3xl">
			<h2 class="site-heading-font text-2xl font-semibold sm:text-3xl" style="color: var(--site-ink);">{isEn ? 'Frequently Asked Questions' : 'Pertanyaan Umum'}</h2>
			<div class="mt-6 space-y-3">
				{#each spec.faqs as f (f.id)}
					<details class="group rounded-xl border px-5 py-4" style="background: var(--site-surface); border-color: var(--site-border);">
						<summary class="flex cursor-pointer list-none items-center justify-between gap-4 text-sm font-semibold" style="color: var(--site-ink);">
							<span>{(isEn && f.questionEn) || f.question}</span>
							<span class="text-base transition-transform group-open:rotate-45" aria-hidden="true">+</span>
						</summary>
						<p class="mt-3 text-sm leading-relaxed" style="color: var(--site-ink-muted);">{(isEn && f.answerEn) || f.answer}</p>
					</details>
				{/each}
			</div>
		</div>
	</section>
{:else if type === 'rfq'}
	<section id="rfq" class="site-pad-x mx-auto max-w-6xl border-t py-12" style="border-color: var(--site-border); background: var(--site-surface-alt);">
		<div class="site-grid-2 items-start">
			<div class="space-y-3">
				<p class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-primary);">{isEn ? 'Wholesale & Export Inquiry' : 'Permintaan Penawaran (RFQ)'}</p>
				<h2 class="site-heading-font text-2xl font-semibold sm:text-3xl" style="color: var(--site-ink);">{isEn ? 'Request a Custom Quotation' : 'Minta Penawaran Harga Grosir'}</h2>
				<p class="text-sm leading-relaxed" style="color: var(--site-ink-muted);">
					{isEn ? 'Share your specs, target volume, and destination port.' : 'Tulis kebutuhan produk, jumlah pesanan, dan tujuan pengiriman.'}
				</p>
			</div>
			<div class="rounded-2xl border p-6" style="background: var(--site-bg); border-color: var(--site-border);">
				{#if sent}
					<div class="space-y-3 py-4 text-center">
						<CheckCircle2 class="mx-auto h-10 w-10 text-[#15803d]" aria-hidden="true" />
						<h3 class="text-lg font-semibold" style="color: var(--site-ink);">{isEn ? 'Quotation Request Sent' : 'Permintaan Terkirim'}</h3>
						<p class="text-sm" style="color: var(--site-ink-muted);">
							{mode === 'live' ? (isEn ? 'Received in the owner inbox.' : 'Sudah masuk ke kotak masuk pemilik usaha.') : (isEn ? 'Preview mode: live submissions go straight to your Dashboard.' : 'Mode pratinjau: saat tayang langsung masuk ke Dasbor.')}
						</p>
						<button type="button" onclick={() => (sent = false)} class="min-h-[42px] rounded-xl border px-4 text-sm font-medium" style="border-color: var(--site-border); color: var(--site-ink);">
							{isEn ? 'Send another' : 'Kirim lagi'}
						</button>
					</div>
				{:else}
					<form onsubmit={submitRfq} class="space-y-3.5">
						<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
							<input type="text" required bind:value={buyerName} placeholder={isEn ? 'Full Name *' : 'Nama Lengkap *'} class="min-h-[44px] w-full rounded-xl border border-control px-3 text-sm" style="background: var(--site-bg); color: var(--site-ink);" />
							<input type="text" bind:value={companyName} placeholder={isEn ? 'Company' : 'Perusahaan'} class="min-h-[44px] w-full rounded-xl border border-control px-3 text-sm" style="background: var(--site-bg); color: var(--site-ink);" />
						</div>
						<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
							<input type="text" required bind:value={buyerContact} placeholder={isEn ? 'Email / WhatsApp *' : 'Email / WhatsApp *'} class="min-h-[44px] w-full rounded-xl border border-control px-3 text-sm" style="background: var(--site-bg); color: var(--site-ink);" />
							<input type="text" bind:value={country} placeholder={isEn ? 'Destination Country' : 'Kota / Negara Tujuan'} class="min-h-[44px] w-full rounded-xl border border-control px-3 text-sm" style="background: var(--site-bg); color: var(--site-ink);" />
						</div>
						<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
							<select bind:value={productName} aria-label={isEn ? 'Select product' : 'Pilih produk'} class="min-h-[44px] w-full rounded-xl border border-control px-3 text-sm" style="background: var(--site-bg); color: var(--site-ink);">
								{#each spec.products.filter((p) => !p.hidden) as p (p.id)}
									<option value={p.name}>{(isEn && p.nameEn) || p.name}</option>
								{/each}
								<option value="Custom">{isEn ? 'Custom Mix' : 'Proyek Khusus'}</option>
							</select>
							<input type="text" bind:value={quantity} placeholder={isEn ? 'Volume (e.g. 500 kg)' : 'Jumlah (mis. 500 kg)'} class="min-h-[44px] w-full rounded-xl border border-control px-3 text-sm" style="background: var(--site-bg); color: var(--site-ink);" />
						</div>
						<textarea rows={2} bind:value={notes} placeholder={isEn ? 'Specifications or notes' : 'Catatan spesifikasi'} class="w-full rounded-xl border border-control p-3 text-sm" style="background: var(--site-bg); color: var(--site-ink);"></textarea>
						{#if errMsg}<p role="alert" class="text-xs font-medium text-[#b91c1c]">{errMsg}</p>{/if}
						<button type="submit" disabled={sending} class="inline-flex min-h-[46px] w-full items-center justify-center gap-2 rounded-xl text-sm font-semibold disabled:opacity-60" style="background: var(--site-primary); color: var(--site-primary-ink);">
							<Send class="h-4 w-4" aria-hidden="true" />{sending ? 'Mengirim...' : isEn ? 'Send Inquiry' : 'Kirim Permintaan'}
						</button>
					</form>
				{/if}
			</div>
		</div>
	</section>
{:else if type === 'contact'}
	{@const fullAddr = spec.business.location.address || [spec.business.location.city, spec.business.location.province].filter(Boolean).join(', ')}
	{@const waUrl = spec.business.whatsapp ? buildWhatsAppUrl(spec.business.whatsapp, `Halo ${spec.business.name}, saya ingin bertanya mengenai produk Anda.`) : ''}
	<section id="kontak" class="site-pad-x mx-auto max-w-6xl border-t py-12" style="border-color: var(--site-border);">
		<div class="site-grid-2">
			<div class="space-y-4">
				<h2 class="site-heading-font text-2xl font-semibold sm:text-3xl" style="color: var(--site-ink);">{isEn ? 'Location & Hours' : 'Lokasi & Jam Buka'}</h2>
				{#if fullAddr}
					<div class="flex items-start gap-2.5 text-sm" style="color: var(--site-ink);">
						<MapPin class="mt-0.5 h-4 w-4 shrink-0" style="color: var(--site-primary);" aria-hidden="true" />
						<div>
							<p>{fullAddr}</p>
							{#if spec.business.location.mapsUrl}
								<a href={spec.business.location.mapsUrl} target="_blank" rel="noopener noreferrer" class="mt-1 inline-flex items-center gap-1 text-xs font-semibold hover:underline" style="color: var(--site-primary);">
									Google Maps<ExternalLink class="h-3 w-3" aria-hidden="true" />
								</a>
							{/if}
						</div>
					</div>
				{/if}
				<div class="rounded-xl border p-4 text-sm" style="background: var(--site-surface); border-color: var(--site-border);">
					<div class="mb-2 flex items-center gap-2 font-semibold" style="color: var(--site-ink);">
						<span class="h-2.5 w-2.5 rounded-full" style="background: {openStatus.isOpen ? '#15803d' : '#b91c1c'};" aria-hidden="true"></span>
						{openStatus.label}
					</div>
					<ul class="space-y-1.5 text-xs" style="color: var(--site-ink-muted);">
						{#each spec.business.hours as row}
							<li class="flex justify-between gap-4"><span>{row.days}</span><span class="tabular-nums font-medium" style="color: var(--site-ink);">{row.open} - {row.close} {spec.business.timezone}</span></li>
						{/each}
					</ul>
				</div>
			</div>

			<div class="flex flex-col justify-between gap-5 rounded-2xl border p-6" style="background: var(--site-surface-alt); border-color: var(--site-border);">
				<div class="space-y-3 text-sm">
					<div>
						<p class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-ink-muted);">{isEn ? 'Payment' : 'Pembayaran'}</p>
						<p class="mt-1 font-medium" style="color: var(--site-ink);">{spec.business.payment.map((m) => PAYMENT_LABELS[m]).join(' · ')}</p>
					</div>
					<div>
						<p class="text-xs font-semibold uppercase tracking-wider" style="color: var(--site-ink-muted);">{isEn ? 'Fulfillment' : 'Pengiriman'}</p>
						<p class="mt-1 font-medium" style="color: var(--site-ink);">{spec.business.fulfillment.map((f) => FULFILLMENT_LABELS[f]).join(' · ')}</p>
						{#if spec.business.deliveryNote}
							<p class="mt-1 text-xs" style="color: var(--site-ink-muted);">{spec.business.deliveryNote}</p>
						{/if}
					</div>
					{#if spec.business.email}
						<p class="inline-flex items-center gap-1.5 text-xs" style="color: var(--site-ink-muted);"><Mail class="h-3.5 w-3.5" aria-hidden="true" />{spec.business.email}</p>
					{/if}
				</div>
				{#if waUrl}
					<a href={waUrl} target="_blank" rel="noopener noreferrer" onclick={ontrackwa} class="inline-flex min-h-[48px] items-center justify-center gap-2 rounded-xl bg-[#15803d] px-5 text-sm font-semibold text-white hover:bg-[#166534]">
						<MessageCircle class="h-4 w-4" aria-hidden="true" />{isEn ? 'Chat on WhatsApp' : 'Hubungi via WhatsApp'}
					</a>
				{/if}
			</div>
		</div>
	</section>
{/if}
