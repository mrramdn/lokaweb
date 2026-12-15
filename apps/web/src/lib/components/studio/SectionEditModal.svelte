<script lang="ts">
	import { Clock, Plus, ShieldCheck, Trash2 } from 'lucide-svelte';
	import {
		BADGE_LABELS,
		FULFILLMENT_LABELS,
		PAYMENT_LABELS,
		type BadgeType,
		type FulfillmentMethod,
		type PaymentMethod,
		type SectionType,
		type SiteSpec,
		type Timezone
	} from '$lib/types/site';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import MediaPicker from './MediaPicker.svelte';

	interface Props {
		open: boolean;
		siteId: string;
		spec: SiteSpec;
		section: SectionType | null;
		focusFieldId?: string | null;
		onclose: () => void;
		onsave: (nextSpec: SiteSpec, label: string) => void;
	}

	let { open, siteId, spec, section, focusFieldId = null, onclose, onsave }: Props = $props();

	const clone = <T>(v: T): T => JSON.parse(JSON.stringify($state.snapshot(v)));

	const MODAL_META: Record<
		Exclude<SectionType, 'catalog'>,
		{ title: string; subtitle: string; size: 'md' | 'lg'; saveLabel: string }
	> = {
		hero: {
			title: 'Ubah Tampilan Pembuka',
			subtitle: 'Bagian pertama yang dilihat pelanggan saat membuka link.',
			size: 'lg',
			saveLabel: 'Tampilan pembuka diperbarui'
		},
		contact: {
			title: 'Ubah Kontak, Pembayaran & Jam Buka',
			subtitle: 'Agar pelanggan tahu lokasi toko, cara bayar, dan langsung bisa pesan.',
			size: 'lg',
			saveLabel: 'Kontak dan jam buka diperbarui'
		},
		about: {
			title: 'Ubah Cerita Usaha',
			subtitle: 'Perkenalkan singkat usahamu agar pelanggan semakin percaya.',
			size: 'md',
			saveLabel: 'Cerita usaha diperbarui'
		},
		highlights: {
			title: 'Ubah Keunggulan Usaha',
			subtitle: 'Tampilkan alasan utama kenapa pelanggan cocok memilih usahamu.',
			size: 'lg',
			saveLabel: 'Keunggulan usaha diperbarui'
		},
		trust: {
			title: 'Ubah Legalitas & Sertifikasi',
			subtitle: 'Lencana legalitas hanya tampil apabila nomor sertifikat diisi.',
			size: 'md',
			saveLabel: 'Nomor izin diperbarui'
		},
		testimonials: {
			title: 'Ubah Cerita Pelanggan',
			subtitle: 'Tulis ulasan asli dari pembeli yang pernah memesan.',
			size: 'lg',
			saveLabel: 'Ulasan pelanggan diperbarui'
		},
		faq: {
			title: 'Ubah Pertanyaan Umum (FAQ)',
			subtitle: 'Jawab pertanyaan yang paling sering ditanyakan lewat WhatsApp.',
			size: 'lg',
			saveLabel: 'Tanya jawab diperbarui'
		},
		rfq: {
			title: 'Ubah Info Ekspor & Penawaran',
			subtitle: 'Bantu buyer grosir memahami MOQ, kapasitas, dan waktu kirim.',
			size: 'md',
			saveLabel: 'Info ekspor diperbarui'
		}
	};

	let draft = $state<SiteSpec | null>(null);
	let activeKey = $state<string>('');
	let heroMediaPickerRef = $state<{ applyPendingCrop: () => Promise<void> } | undefined>(undefined);

	// Reset local draft only when the dialog opens for a section
	$effect(() => {
		const key = open && section && section !== 'catalog' ? `${section}` : '';
		if (key && key !== activeKey) {
			activeKey = key;
			draft = clone(spec);
			if (focusFieldId) {
				const targetId = focusFieldId;
				setTimeout(() => {
					document.getElementById(targetId)?.focus();
				}, 60);
			}
		} else if (!key && activeKey) {
			activeKey = '';
			draft = null;
		}
	});

	let meta = $derived(
		section && section !== 'catalog' ? MODAL_META[section] : MODAL_META.hero
	);

	let availableFulfillments = $derived(
		draft && draft.business.mode === 'export_b2b'
			? (Object.entries(FULFILLMENT_LABELS) as [FulfillmentMethod, string][])
			: (Object.entries(FULFILLMENT_LABELS).filter(([k]) => k !== 'ekspor') as [FulfillmentMethod, string][])
	);

	function toTimeInput(value: string): string {
		const m = value.trim().match(/^(\d{1,2})[.:](\d{2})$/);
		if (!m) return '';
		return `${m[1].padStart(2, '0')}:${m[2]}`;
	}

	function togglePay(m: PaymentMethod) {
		if (!draft) return;
		if (draft.business.payment.includes(m) && draft.business.payment.length > 1) {
			draft.business.payment = draft.business.payment.filter((x) => x !== m);
		} else if (!draft.business.payment.includes(m)) {
			draft.business.payment = [...draft.business.payment, m];
		}
	}

	function toggleFulfill(f: FulfillmentMethod) {
		if (!draft) return;
		if (draft.business.fulfillment.includes(f) && draft.business.fulfillment.length > 1) {
			draft.business.fulfillment = draft.business.fulfillment.filter((x) => x !== f);
		} else if (!draft.business.fulfillment.includes(f)) {
			draft.business.fulfillment = [...draft.business.fulfillment, f];
		}
	}

	async function handleSave() {
		if (!draft || !section || section === 'catalog') return;
		if (section === 'hero') {
			await heroMediaPickerRef?.applyPendingCrop();
		}
		const next = clone(draft);
		if (section === 'hero') next.meta.sources.hero = 'pemilik';
		if (section === 'contact') {
			next.meta.sources.whatsapp = 'pemilik';
			next.meta.sources.location = 'pemilik';
		}
		if (section === 'about') {
			next.meta.sources.name = 'pemilik';
			next.meta.sources.tagline = 'pemilik';
			next.meta.sources.story = 'pemilik';
		}
		onsave(next, meta.saveLabel);
		onclose();
	}
</script>

<ModalDialog
	open={Boolean(open && section && section !== 'catalog' && draft)}
	title={meta.title}
	subtitle={meta.subtitle}
	size={meta.size}
	{onclose}
>
	{#if draft && section && section !== 'catalog'}
		{#if section === 'hero'}
			<div class="grid grid-cols-1 gap-5 md:grid-cols-2">
				<div>
					<p class="mb-2 text-xs font-medium text-ink">Foto Utama</p>
					<MediaPicker
						bind:this={heroMediaPickerRef}
						{siteId}
						target="hero"
						currentUrl={draft.hero.imageUrl}
						defaultPrompt={draft.business.name}
						layoutStyle={draft.design.layoutId}
						onchange={(url) => {
							if (draft) draft.hero.imageUrl = url;
						}}
					/>
				</div>

				<div class="space-y-3.5">
					<label for="input-headline" class="block text-xs font-medium text-ink">
						Judul Utama
						<textarea
							id="input-headline"
							name="heroHeadline"
							rows={2}
							bind:value={draft.hero.headline}
							placeholder="Mis. Kopi Segar Sangrai Mingguan"
							class="mt-1 w-full resize-none rounded-xl border border-control bg-canvas px-3 py-2.5 text-sm leading-snug text-ink"
						></textarea>
					</label>

					<label for="input-subheadline" class="block text-xs font-medium text-ink">
						Penjelasan Singkat
						<textarea
							id="input-subheadline"
							name="heroSubheadline"
							rows={3}
							bind:value={draft.hero.subheadline}
							placeholder="Tulis kalimat singkat yang menjelaskan keunggulan produk atau jasamu."
							class="mt-1 w-full resize-none rounded-xl border border-control bg-canvas p-3 text-sm text-ink"
						></textarea>
					</label>

					<label for="input-cta" class="block text-xs font-medium text-ink">
						Teks Tombol Utama
						<input
							id="input-cta"
							name="heroCtaLabel"
							type="text"
							bind:value={draft.hero.ctaLabel}
							placeholder="Mis. Lihat Pilihan Kopi"
							class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
						/>
					</label>

					<label for="input-badge" class="block text-xs font-medium text-ink">
						Label Kecil Atas
						<input
							id="input-badge"
							name="heroBadgeText"
							type="text"
							bind:value={draft.hero.badgeText}
							placeholder="Mis. Panen Baru / Buka Tiap Hari"
							class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
						/>
						<span class="mt-1 block text-[11px] font-normal text-ink-muted">Opsional. Boleh dikosongkan bila tidak perlu.</span>
					</label>
				</div>
			</div>
		{:else if section === 'contact'}
			<div class="grid grid-cols-1 gap-5 md:grid-cols-2">
				<div class="space-y-4">
					<div>
						<label for="input-wa" class="block text-xs font-medium text-ink">
							Nomor WhatsApp Pesanan
							<input
								id="input-wa"
								name="whatsapp"
								type="tel"
								inputmode="numeric"
								bind:value={draft.business.whatsapp}
								placeholder="0812xxxxxxxx"
								class="tabular-nums mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
							/>
						</label>
						<p class="mt-1.5 flex items-center gap-1.5 text-[11px] font-medium text-success">
							<ShieldCheck class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
							Pesanan pelanggan langsung masuk ke nomor ini.
						</p>
					</div>

					<div class="grid grid-cols-3 gap-2.5">
						<label for="input-city" class="col-span-2 block text-xs font-medium text-ink">
							Kota Usaha
							<input
								id="input-city"
								name="city"
								type="text"
								bind:value={draft.business.location.city}
								placeholder="Mis. Makassar"
								class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
							/>
						</label>
						<label for="input-tz" class="block text-xs font-medium text-ink">
							Zona Waktu
							<select
								id="input-tz"
								name="timezone"
								value={draft.business.timezone}
								onchange={(e) => {
									if (draft) draft.business.timezone = e.currentTarget.value as Timezone;
								}}
								class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-2 text-xs text-ink"
							>
								<option value="WIB">WIB</option>
								<option value="WITA">WITA</option>
								<option value="WIT">WIT</option>
							</select>
						</label>
					</div>

					<label for="input-address" class="block text-xs font-medium text-ink">
						Alamat Lengkap
						<textarea
							id="input-address"
							name="address"
							rows={2}
							bind:value={draft.business.location.address}
							placeholder="Nama jalan, nomor, dan patokan sekitar"
							class="mt-1 w-full resize-none rounded-xl border border-control bg-canvas p-3 text-sm text-ink"
						></textarea>
					</label>

					<div class="space-y-2 border-t border-line pt-3">
						<p class="text-xs font-medium text-ink">Metode Pembayaran</p>
						<div class="flex flex-wrap gap-2">
							{#each Object.entries(PAYMENT_LABELS) as [k, lbl]}
								{@const pm = k as PaymentMethod}
								{@const active = draft.business.payment.includes(pm)}
								<button
									type="button"
									onclick={() => togglePay(pm)}
									aria-pressed={active}
									class="min-h-[38px] rounded-xl border px-3.5 text-xs font-medium transition-colors {active ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink hover:border-control'}"
								>
									{lbl}
								</button>
							{/each}
						</div>
					</div>

					<div class="space-y-2">
						<p class="text-xs font-medium text-ink">Cara Terima Pesanan</p>
						<div class="flex flex-wrap gap-2">
							{#each availableFulfillments as [fm, lbl]}
								{@const active = draft.business.fulfillment.includes(fm)}
								<button
									type="button"
									onclick={() => toggleFulfill(fm)}
									aria-pressed={active}
									class="min-h-[38px] rounded-xl border px-3.5 text-xs font-medium transition-colors {active ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink hover:border-control'}"
								>
									{lbl}
								</button>
							{/each}
						</div>
					</div>
				</div>

				<div class="space-y-3">
					<div class="flex items-center justify-between gap-2">
						<p class="flex items-center gap-1.5 text-xs font-medium text-ink">
							<Clock class="h-3.5 w-3.5 text-ink-muted" aria-hidden="true" />Jam Buka
						</p>
						<button
							type="button"
							onclick={() => draft?.business.hours.push({ days: 'Sabtu - Minggu', open: '09:00', close: '21:00' })}
							class="inline-flex min-h-[32px] items-center gap-1 rounded-lg border border-line bg-tonal px-2.5 text-[11px] font-medium text-ink hover:border-control"
						>
							<Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah Jadwal
						</button>
					</div>

					{#if draft.business.hours.length === 0}
						<p class="rounded-xl border border-dashed border-line bg-canvas p-4 text-center text-xs text-ink-muted">
							Belum ada jadwal jam buka. Ketuk Tambah Jadwal agar status buka/tutup tampil otomatis.
						</p>
					{:else}
						<div class="space-y-2.5">
							{#each draft.business.hours as row, i}
								<div class="space-y-2 rounded-xl border border-line bg-canvas p-3">
									<div class="flex items-center gap-2">
										<input
											id="hours-days-{i}"
											name="hoursDays{i}"
											type="text"
											bind:value={row.days}
											aria-label="Hari buka jadwal {i + 1}"
											placeholder="Mis. Senin - Sabtu"
											class="min-h-[38px] min-w-0 flex-1 rounded-lg border border-line bg-surface px-2.5 text-xs font-medium text-ink"
										/>
										<button
											type="button"
											onclick={() => draft?.business.hours.splice(i, 1)}
											aria-label="Hapus jadwal {i + 1}"
											class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-lg text-danger hover:bg-danger-bg"
										>
											<Trash2 class="h-4 w-4" aria-hidden="true" />
										</button>
									</div>
									<div class="grid grid-cols-[1fr_auto_1fr] items-center gap-2">
										<input
											id="hours-open-{i}"
											name="hoursOpen{i}"
											type="time"
											value={toTimeInput(row.open)}
											aria-label="Jam buka jadwal {i + 1}"
											oninput={(e) => {
												if (draft) draft.business.hours[i].open = e.currentTarget.value;
											}}
											class="tabular-nums min-h-[38px] w-full rounded-lg border border-line bg-surface px-2.5 text-xs text-ink"
										/>
										<span class="text-xs text-ink-muted">s/d</span>
										<input
											id="hours-close-{i}"
											name="hoursClose{i}"
											type="time"
											value={toTimeInput(row.close)}
											aria-label="Jam tutup jadwal {i + 1}"
											oninput={(e) => {
												if (draft) draft.business.hours[i].close = e.currentTarget.value;
											}}
											class="tabular-nums min-h-[38px] w-full rounded-lg border border-line bg-surface px-2.5 text-xs text-ink"
										/>
									</div>
								</div>
							{/each}
						</div>
					{/if}
				</div>
			</div>
		{:else if section === 'about'}
			<div class="space-y-4">
				<label for="input-biz-name" class="block text-xs font-medium text-ink">
					Nama Usaha
					<input
						id="input-biz-name"
						name="businessName"
						type="text"
						bind:value={draft.business.name}
						class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
					/>
				</label>

				<label for="input-tagline" class="block text-xs font-medium text-ink">
					Tagline Usaha
					<input
						id="input-tagline"
						name="businessTagline"
						type="text"
						bind:value={draft.business.tagline}
						placeholder="Mis. Segar setiap hari dari dapur rumahan"
						class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
					/>
				</label>

				<label for="input-story" class="block text-xs font-medium text-ink">
					Cerita Singkat Usaha
					<textarea
						id="input-story"
						name="businessStory"
						rows={4}
						bind:value={draft.business.story}
						placeholder="Ceritakan awal berdiri, bahan pilihan, atau layanan terbaik usahamu."
						class="mt-1 w-full resize-none rounded-xl border border-control bg-canvas p-3 text-sm text-ink"
					></textarea>
				</label>
			</div>
		{:else if section === 'highlights'}
			<div class="space-y-3">
				{#each draft.highlights as item, i (item.id)}
					<div class="space-y-2.5 rounded-xl border border-line bg-canvas p-3.5">
						<div class="flex items-center justify-between">
							<span class="text-xs font-semibold text-ink-secondary">Keunggulan {i + 1}</span>
							<button
								type="button"
								onclick={() => draft?.highlights.splice(i, 1)}
								aria-label="Hapus keunggulan {i + 1}"
								class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-danger hover:bg-danger-bg"
							>
								<Trash2 class="h-4 w-4" aria-hidden="true" />
							</button>
						</div>
						<input
							id="highlight-title-{i}"
							name="highlightTitle{i}"
							type="text"
							bind:value={item.title}
							aria-label="Judul keunggulan {i + 1}"
							placeholder="Mis. Sangrai Segar Mingguan"
							class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink"
						/>
						<textarea
							id="highlight-desc-{i}"
							name="highlightDesc{i}"
							rows={2}
							bind:value={item.description}
							aria-label="Penjelasan keunggulan {i + 1}"
							placeholder="Tulis penjelasan singkat."
							class="w-full resize-none rounded-lg border border-control bg-surface p-2.5 text-sm text-ink"
						></textarea>
					</div>
				{:else}
					<p class="rounded-xl border border-dashed border-line bg-canvas p-6 text-center text-xs text-ink-muted">
						Belum ada keunggulan. Tambahkan maksimal 6 poin agar halaman tetap ringkas.
					</p>
				{/each}
				{#if draft.highlights.length < 6}
					<button
						type="button"
						onclick={() =>
							draft?.highlights.push({
								id: `hl-${Date.now()}`,
								title: 'Keunggulan Baru',
								titleEn: 'Highlight',
								description: 'Tulis penjelasan singkat.',
								descriptionEn: 'Short note.',
								icon: 'sparkles'
							})}
						class="inline-flex min-h-[42px] items-center gap-1.5 rounded-xl border border-control bg-surface px-4 text-xs font-semibold text-ink hover:bg-tonal"
					>
						<Plus class="h-4 w-4" aria-hidden="true" />Tambah Keunggulan
					</button>
				{/if}
			</div>
		{:else if section === 'trust'}
			<div class="space-y-3">
				<p class="rounded-xl border border-line bg-canvas px-3.5 py-2.5 text-xs text-ink-secondary">
					Lencana legalitas hanya tampil apabila nomor sertifikat diisi.
				</p>
				{#each draft.business.badges as b, i}
					<div class="flex items-center gap-2">
						<select
							id="badge-type-{i}"
							name="badgeType{i}"
							aria-label="Jenis izin {i + 1}"
							value={b.type}
							onchange={(e) => {
								if (draft) draft.business.badges[i].type = e.currentTarget.value as BadgeType;
							}}
							class="min-h-[42px] rounded-xl border border-control bg-canvas px-2.5 text-xs font-medium text-ink"
						>
							{#each Object.entries(BADGE_LABELS) as [k, lbl]}
								<option value={k}>{lbl}</option>
							{/each}
						</select>
						<input
							id="badge-number-{i}"
							name="badgeNumber{i}"
							type="text"
							bind:value={b.number}
							aria-label="Nomor izin {i + 1}"
							placeholder="Nomor izin resmi"
							class="min-h-[42px] min-w-0 flex-1 rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
						/>
						<button
							type="button"
							onclick={() => draft?.business.badges.splice(i, 1)}
							aria-label="Hapus lencana {i + 1}"
							class="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-xl text-danger hover:bg-danger-bg"
						>
							<Trash2 class="h-4 w-4" aria-hidden="true" />
						</button>
					</div>
				{:else}
					<p class="rounded-xl border border-dashed border-line bg-canvas p-5 text-center text-xs text-ink-muted">
						Belum ada nomor izin. Ketuk Tambah Nomor Izin jika memiliki Halal, P-IRT, BPOM, atau NIB.
					</p>
				{/each}
				<button
					type="button"
					onclick={() => draft?.business.badges.push({ type: 'halal', number: '' })}
					class="inline-flex min-h-[42px] items-center gap-1.5 rounded-xl border border-control bg-surface px-4 text-xs font-semibold text-ink hover:bg-tonal"
				>
					<Plus class="h-4 w-4" aria-hidden="true" />Tambah Nomor Izin
				</button>
			</div>
		{:else if section === 'testimonials'}
			<div class="space-y-3">
				{#each draft.testimonials as t, i (t.id)}
					<div class="space-y-2.5 rounded-xl border border-line bg-canvas p-3.5">
						<div class="flex items-center justify-between">
							<span class="text-xs font-semibold text-ink-secondary">Ulasan {i + 1}</span>
							<button
								type="button"
								onclick={() => draft?.testimonials.splice(i, 1)}
								aria-label="Hapus ulasan {i + 1}"
								class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-danger hover:bg-danger-bg"
							>
								<Trash2 class="h-4 w-4" aria-hidden="true" />
							</button>
						</div>
						<div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
							<input
								id="testimonial-author-{i}"
								name="testimonialAuthor{i}"
								type="text"
								bind:value={t.author}
								aria-label="Nama pelanggan ulasan {i + 1}"
								placeholder="Nama pelanggan"
								class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink"
							/>
							<input
								id="testimonial-role-{i}"
								name="testimonialRole{i}"
								type="text"
								bind:value={t.role}
								aria-label="Kota atau peran ulasan {i + 1}"
								placeholder="Kota atau peran"
								class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink"
							/>
						</div>
						<textarea
							id="testimonial-quote-{i}"
							name="testimonialQuote{i}"
							rows={2}
							bind:value={t.quote}
							aria-label="Isi ulasan {i + 1}"
							placeholder="Isi ulasan pelanggan"
							class="w-full resize-none rounded-lg border border-control bg-surface p-2.5 text-sm text-ink"
						></textarea>
					</div>
				{:else}
					<p class="rounded-xl border border-dashed border-line bg-canvas p-6 text-center text-xs text-ink-muted">
						Belum ada ulasan. Tambahkan testimoni singkat agar calon pembeli lebih yakin.
					</p>
				{/each}
				<button
					type="button"
					onclick={() =>
						draft?.testimonials.push({
							id: `tm-${Date.now()}`,
							author: 'Pelanggan',
							role: 'Pembeli',
							quote: 'Pelayanan cepat dan memuaskan.',
							quoteEn: 'Great service.'
						})}
					class="inline-flex min-h-[42px] items-center gap-1.5 rounded-xl border border-control bg-surface px-4 text-xs font-semibold text-ink hover:bg-tonal"
				>
					<Plus class="h-4 w-4" aria-hidden="true" />Tambah Ulasan
				</button>
			</div>
		{:else if section === 'faq'}
			<div class="space-y-3">
				{#each draft.faqs as f, i (f.id)}
					<div class="space-y-2.5 rounded-xl border border-line bg-canvas p-3.5">
						<div class="flex items-center justify-between">
							<span class="text-xs font-semibold text-ink-secondary">FAQ {i + 1}</span>
							<button
								type="button"
								onclick={() => draft?.faqs.splice(i, 1)}
								aria-label="Hapus FAQ {i + 1}"
								class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-danger hover:bg-danger-bg"
							>
								<Trash2 class="h-4 w-4" aria-hidden="true" />
							</button>
						</div>
						<input
							id="faq-question-{i}"
							name="faqQuestion{i}"
							type="text"
							bind:value={f.question}
							aria-label="Pertanyaan FAQ {i + 1}"
							placeholder="Pertanyaan pembeli"
							class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink"
						/>
						<textarea
							id="faq-answer-{i}"
							name="faqAnswer{i}"
							rows={2}
							bind:value={f.answer}
							aria-label="Jawaban FAQ {i + 1}"
							placeholder="Jawaban singkat"
							class="w-full resize-none rounded-lg border border-control bg-surface p-2.5 text-sm text-ink"
						></textarea>
					</div>
				{:else}
					<p class="rounded-xl border border-dashed border-line bg-canvas p-6 text-center text-xs text-ink-muted">
						Belum ada FAQ. Tambahkan pertanyaan umum soal pengiriman, jam buka, atau cara bayar.
					</p>
				{/each}
				<button
					type="button"
					onclick={() =>
						draft?.faqs.push({
							id: `faq-${Date.now()}`,
							question: 'Pertanyaan baru?',
							questionEn: 'Question?',
							answer: 'Tulis jawaban singkat.',
							answerEn: 'Answer.'
						})}
					class="inline-flex min-h-[42px] items-center gap-1.5 rounded-xl border border-control bg-surface px-4 text-xs font-semibold text-ink hover:bg-tonal"
				>
					<Plus class="h-4 w-4" aria-hidden="true" />Tambah FAQ
				</button>
			</div>
		{:else if section === 'rfq'}
			<div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
				<label for="input-moq" class="block text-xs font-medium text-ink">
					MOQ Default
					<input
						id="input-moq"
						name="exportMoq"
						type="text"
						bind:value={draft.business.exportMeta.moqDefault}
						placeholder="Mis. 500 kg (LCL)"
						class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
					/>
				</label>
				<label for="input-capacity" class="block text-xs font-medium text-ink">
					Kapasitas Produksi
					<input
						id="input-capacity"
						name="exportCapacity"
						type="text"
						bind:value={draft.business.exportMeta.productionCapacity}
						placeholder="Mis. 25 ton / bulan"
						class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
					/>
				</label>
				<label for="input-ports" class="block text-xs font-medium text-ink">
					Pelabuhan Muat
					<input
						id="input-ports"
						name="exportPorts"
						type="text"
						bind:value={draft.business.exportMeta.shippingPorts}
						placeholder="Mis. Tanjung Perak, Ambon"
						class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
					/>
				</label>
				<label for="input-lead-time" class="block text-xs font-medium text-ink">
					Waktu Persiapan (Lead Time)
					<input
						id="input-lead-time"
						name="exportLeadTime"
						type="text"
						bind:value={draft.business.exportMeta.leadTime}
						placeholder="Mis. 14 - 21 hari kerja"
						class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
					/>
				</label>
			</div>
		{/if}
	{/if}

	{#snippet footer()}
		<button
			type="button"
			onclick={onclose}
			class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink hover:bg-tonal"
		>
			Batal
		</button>
		<button
			type="button"
			onclick={handleSave}
			class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white hover:bg-accent-hover"
		>
			Simpan Perubahan
		</button>
	{/snippet}
</ModalDialog>
