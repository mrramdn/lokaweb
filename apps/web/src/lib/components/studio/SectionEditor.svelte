<script lang="ts">
	import {
		ArrowDown,
		ArrowUp,
		CheckCircle2,
		ChevronDown,
		ChevronUp,
		Circle,
		Clock,
		Eye,
		EyeOff,
		Plus,
		ShieldCheck,
		SlidersHorizontal,
		Trash2
	} from 'lucide-svelte';
	import {
		BADGE_LABELS,
		FULFILLMENT_LABELS,
		PAYMENT_LABELS,
		SECTION_LABELS,
		type BadgeType,
		type FulfillmentMethod,
		type PaymentMethod,
		type SectionType,
		type SiteSpec,
		type Timezone
	} from '$lib/types/site';
	import MediaPicker from './MediaPicker.svelte';

	interface Props {
		siteId: string;
		spec: SiteSpec;
		activeSection: SectionType | null;
		selectTick?: number;
		onselect: (type: SectionType | null) => void;
		onjumpproducts: () => void;
		onmutate: (fn: (draft: SiteSpec) => void, label?: string, saveVersion?: boolean) => void;
	}

	let { siteId, spec, activeSection, selectTick = 0, onselect, onjumpproducts, onmutate }: Props = $props();

	const OPTIONAL_TYPES: SectionType[] = ['highlights', 'trust', 'testimonials', 'faq', 'rfq'];

	let showExtra = $state(false);
	let openExtraType = $state<SectionType | null>(null);

	// React when user clicks a section on the live preview
	$effect(() => {
		if (!selectTick || !activeSection) return;
		if (OPTIONAL_TYPES.includes(activeSection)) {
			showExtra = true;
			openExtraType = activeSection;
			setTimeout(() => {
				document.getElementById('editor-extra')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
			}, 40);
		} else if (activeSection === 'hero' || activeSection === 'contact' || activeSection === 'about') {
			setTimeout(() => {
				document.getElementById(`editor-${activeSection}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
			}, 40);
		}
	});

	let hasHero = $derived(Boolean(spec.hero.headline.trim() && spec.hero.imageUrl));
	let hasPricedProduct = $derived(
		spec.business.mode === 'export_b2b'
			? spec.products.some((p) => !p.hidden)
			: spec.products.some((p) => !p.hidden && p.price > 0)
	);
	let hasWa = $derived(Boolean(spec.business.whatsapp.trim()));
	let hasCity = $derived(Boolean(spec.business.location.city.trim()));

	let checklist = $derived([
		{ id: 'hero', label: 'Judul & foto utama sudah terisi', done: hasHero },
		{ id: 'product', label: spec.business.mode === 'export_b2b' ? 'Minimal 1 produk tampil di katalog' : 'Minimal 1 produk punya harga jelas', done: hasPricedProduct },
		{ id: 'wa', label: 'Nomor WhatsApp pesanan terisi', done: hasWa },
		{ id: 'city', label: 'Kota usaha terisi', done: hasCity }
	]);
	let doneCount = $derived(checklist.filter((c) => c.done).length);
	let optionalVisibleCount = $derived(spec.sections.filter((s) => OPTIONAL_TYPES.includes(s.type) && s.visible).length);

	function toTimeInput(value: string): string {
		const m = value.trim().match(/^(\d{1,2})[.:](\d{2})$/);
		if (!m) return '';
		return `${m[1].padStart(2, '0')}:${m[2]}`;
	}

	function jumpToCheck(id: string) {
		if (id === 'product') {
			onjumpproducts();
			return;
		}
		const targetMap: Record<string, string> = {
			hero: 'input-headline',
			wa: 'input-wa',
			city: 'input-city'
		};
		const el = document.getElementById(targetMap[id]);
		if (el) {
			el.scrollIntoView({ behavior: 'smooth', block: 'center' });
			el.focus();
		}
	}

	function moveSection(idx: number, delta: number) {
		const target = idx + delta;
		if (target < 0 || target >= spec.sections.length) return;
		onmutate((d) => {
			const next = [...d.sections];
			const [moved] = next.splice(idx, 1);
			next.splice(target, 0, moved);
			d.sections = next;
		}, 'Urutan bagian diubah', true);
	}

	function togglePay(m: PaymentMethod) {
		onmutate((d) => {
			if (d.business.payment.includes(m) && d.business.payment.length > 1) {
				d.business.payment = d.business.payment.filter((x) => x !== m);
			} else if (!d.business.payment.includes(m)) {
				d.business.payment = [...d.business.payment, m];
			}
		});
	}

	function toggleFulfill(f: FulfillmentMethod) {
		onmutate((d) => {
			if (d.business.fulfillment.includes(f) && d.business.fulfillment.length > 1) {
				d.business.fulfillment = d.business.fulfillment.filter((x) => x !== f);
			} else if (!d.business.fulfillment.includes(f)) {
				d.business.fulfillment = [...d.business.fulfillment, f];
			}
		});
	}

	let availableFulfillments = $derived(
		spec.business.mode === 'export_b2b'
			? (Object.entries(FULFILLMENT_LABELS) as [FulfillmentMethod, string][])
			: (Object.entries(FULFILLMENT_LABELS).filter(([k]) => k !== 'ekspor') as [FulfillmentMethod, string][])
	);
</script>

<div class="space-y-4">
	<!-- Actionable Checklist Siap Tayang -->
	{#if doneCount < 4}
		<section class="space-y-3 rounded-2xl border border-accent/25 bg-accent-tint/45 p-3.5">
			<div class="flex items-center justify-between gap-2">
				<p class="text-xs font-semibold text-ink">Checklist Siap Tayang</p>
				<span class="rounded-full bg-surface px-2 py-0.5 text-[11px] font-semibold tabular-nums text-accent-ink">{doneCount} dari 4 siap</span>
			</div>
			<div class="h-1.5 w-full overflow-hidden rounded-full bg-surface">
				<div class="h-full rounded-full bg-accent transition-all duration-300" style="width: {(doneCount / 4) * 100}%;"></div>
			</div>
			<ul class="space-y-1.5">
				{#each checklist as item (item.id)}
					<li>
						<button
							type="button"
							onclick={() => jumpToCheck(item.id)}
							class="flex w-full items-center gap-2 rounded-lg px-1.5 py-1 text-left text-xs transition-colors hover:bg-surface/70 {item.done ? 'text-ink-muted line-through' : 'font-medium text-ink'}"
						>
							{#if item.done}
								<CheckCircle2 class="h-3.5 w-3.5 shrink-0 text-success" aria-hidden="true" />
							{:else}
								<Circle class="h-3.5 w-3.5 shrink-0 text-accent-ink" aria-hidden="true" />
							{/if}
							<span>{item.label}</span>
						</button>
					</li>
				{/each}
			</ul>
		</section>
	{:else}
		<div class="flex items-center gap-2 rounded-xl border border-success/30 bg-success-bg px-3.5 py-2.5 text-xs font-medium text-success">
			<CheckCircle2 class="h-4 w-4 shrink-0" aria-hidden="true" />
			<span>Semua info utama lengkap dan siap ditayangkan</span>
		</div>
	{/if}

	<!-- Card 1: Tampilan Pembuka -->
	<section id="editor-hero" class="space-y-3.5 rounded-2xl border bg-canvas p-4 {activeSection === 'hero' ? 'border-accent/60' : 'border-line'}">
		<div>
			<h2 class="text-sm font-semibold text-ink">1. Tampilan Pembuka</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Bagian pertama yang dilihat pelanggan saat membuka link.</p>
		</div>

		<div>
			<p class="mb-1.5 text-xs font-medium text-ink">Foto Utama</p>
			<MediaPicker
				{siteId}
				target="hero"
				currentUrl={spec.hero.imageUrl}
				defaultPrompt={spec.business.name}
				layoutStyle={spec.design.layoutId}
				onchange={(url) => onmutate((d) => { d.hero.imageUrl = url; d.meta.sources.hero = 'pemilik'; })}
			/>
		</div>

		<label for="input-headline" class="block text-xs font-medium text-ink">
			Judul Utama
			<textarea
				id="input-headline"
				name="heroHeadline"
				rows={2}
				value={spec.hero.headline}
				oninput={(e) => onmutate((d) => { d.hero.headline = e.currentTarget.value; d.meta.sources.hero = 'pemilik'; })}
				class="mt-1 w-full resize-none rounded-xl border border-control bg-surface px-3 py-2.5 text-sm leading-snug text-ink"
			></textarea>
		</label>

		<label for="input-subheadline" class="block text-xs font-medium text-ink">
			Penjelasan Singkat
			<textarea
				id="input-subheadline"
				name="heroSubheadline"
				rows={4}
				value={spec.hero.subheadline}
				oninput={(e) => onmutate((d) => { d.hero.subheadline = e.currentTarget.value; d.meta.sources.hero = 'pemilik'; })}
				class="mt-1 w-full resize-none rounded-xl border border-control bg-surface p-3 text-sm text-ink"
			></textarea>
		</label>

		<div class="space-y-3">
			<label for="input-cta" class="block text-xs font-medium text-ink">
				Teks Tombol Utama
				<input
					id="input-cta"
					name="heroCtaLabel"
					type="text"
					value={spec.hero.ctaLabel}
					oninput={(e) => onmutate((d) => (d.hero.ctaLabel = e.currentTarget.value))}
					class="mt-1 min-h-[40px] w-full rounded-xl border border-control bg-surface px-3 text-sm text-ink"
				/>
			</label>
			<label for="input-badge" class="block text-xs font-medium text-ink">
				Label Kecil Atas
				<input
					id="input-badge"
					name="heroBadgeText"
					type="text"
					placeholder="Mis. Buka Tiap Hari"
					value={spec.hero.badgeText}
					oninput={(e) => onmutate((d) => (d.hero.badgeText = e.currentTarget.value))}
					class="mt-1 min-h-[40px] w-full rounded-xl border border-control bg-surface px-3 text-sm text-ink"
				/>
				<span class="mt-1 block text-[11px] font-normal text-ink-muted">Opsional, mis. Panen Baru.</span>
			</label>
		</div>
	</section>

	<!-- Card 2: Kontak, WhatsApp & Jam Buka -->
	<section id="editor-contact" class="space-y-3.5 rounded-2xl border bg-canvas p-4 {activeSection === 'contact' ? 'border-accent/60' : 'border-line'}">
		<div>
			<h2 class="text-sm font-semibold text-ink">2. Kontak, WhatsApp &amp; Jam Buka</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Agar pelanggan tahu lokasi toko dan langsung bisa pesan.</p>
		</div>

		<div>
			<label for="input-wa" class="block text-xs font-medium text-ink">
				Nomor WhatsApp Pesanan
				<input
					id="input-wa"
					name="whatsapp"
					type="tel"
					inputmode="numeric"
					value={spec.business.whatsapp}
					placeholder="0812xxxxxxxx"
					oninput={(e) => onmutate((d) => { d.business.whatsapp = e.currentTarget.value; d.meta.sources.whatsapp = 'pemilik'; })}
					class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-surface px-3 text-sm tabular-nums text-ink"
				/>
			</label>
			<p class="mt-1 flex items-center gap-1.5 text-[11px] font-medium text-success">
				<ShieldCheck class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
				Pesanan pelanggan langsung masuk ke nomor ini.
			</p>
		</div>

		<div class="grid grid-cols-3 gap-2">
			<label for="input-city" class="col-span-2 block text-xs font-medium text-ink">
				Kota Usaha
				<input
					id="input-city"
					name="city"
					type="text"
					value={spec.business.location.city}
					placeholder="Mis. Makassar"
					oninput={(e) => onmutate((d) => { d.business.location.city = e.currentTarget.value; d.meta.sources.location = 'pemilik'; })}
					class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-surface px-3 text-sm text-ink"
				/>
			</label>
			<label for="input-tz" class="block text-xs font-medium text-ink">
				Zona Waktu
				<select
					id="input-tz"
					name="timezone"
					value={spec.business.timezone}
					onchange={(e) => onmutate((d) => (d.business.timezone = e.currentTarget.value as Timezone))}
					class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-surface px-2 text-xs text-ink"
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
				value={spec.business.location.address}
				placeholder="Nama jalan, nomor, patokan sekitar"
				oninput={(e) => onmutate((d) => (d.business.location.address = e.currentTarget.value))}
				class="mt-1 w-full resize-none rounded-xl border border-control bg-surface p-2.5 text-sm text-ink"
			></textarea>
		</label>

		<!-- Simple Editable Jam Buka -->
		<div class="space-y-2 border-t border-line pt-3">
			<div class="flex items-center justify-between">
				<p class="flex items-center gap-1.5 text-xs font-medium text-ink">
					<Clock class="h-3.5 w-3.5 text-ink-muted" aria-hidden="true" />Jam Buka
				</p>
				<button
					type="button"
					onclick={() => onmutate((d) => d.business.hours.push({ days: 'Sabtu - Minggu', open: '09:00', close: '21:00' }))}
					class="inline-flex min-h-[30px] items-center gap-1 rounded-lg border border-line bg-surface px-2.5 text-[11px] font-medium text-ink hover:bg-tonal"
				>
					<Plus class="h-3 w-3" aria-hidden="true" />Tambah Jadwal
				</button>
			</div>

			{#if spec.business.hours.length === 0}
				<p class="text-[11px] text-ink-muted">Belum ada jadwal jam buka. Ketuk Tambah Jadwal agar status buka/tutup tampil otomatis.</p>
			{:else}
				<div class="space-y-2">
					{#each spec.business.hours as row, i}
						<div class="space-y-2 rounded-xl border border-line bg-surface p-2.5">
							<div class="flex items-center gap-2">
								<input
									type="text"
									value={row.days}
									aria-label="Hari buka"
									placeholder="Mis. Senin - Sabtu"
									oninput={(e) => onmutate((d) => (d.business.hours[i].days = e.currentTarget.value))}
									class="min-h-[38px] min-w-0 flex-1 rounded-lg border border-line bg-canvas px-2.5 text-xs font-medium text-ink"
								/>
								<button
									type="button"
									onclick={() => onmutate((d) => d.business.hours.splice(i, 1))}
									aria-label="Hapus jadwal"
									class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-lg text-danger hover:bg-danger-bg"
								>
									<Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
								</button>
							</div>
							<div class="grid grid-cols-[1fr_auto_1fr] items-center gap-2">
								<input
									type="time"
									value={toTimeInput(row.open)}
									aria-label="Jam buka"
									oninput={(e) => onmutate((d) => (d.business.hours[i].open = e.currentTarget.value))}
									class="min-h-[38px] w-full rounded-lg border border-line bg-canvas px-2.5 text-xs tabular-nums text-ink"
								/>
								<span class="text-xs text-ink-muted">s/d</span>
								<input
									type="time"
									value={toTimeInput(row.close)}
									aria-label="Jam tutup"
									oninput={(e) => onmutate((d) => (d.business.hours[i].close = e.currentTarget.value))}
									class="min-h-[38px] w-full rounded-lg border border-line bg-canvas px-2.5 text-xs tabular-nums text-ink"
								/>
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</div>
	</section>

	<!-- Card 3: Cerita Usaha & Cara Pesan -->
	<section id="editor-about" class="space-y-3.5 rounded-2xl border bg-canvas p-4 {activeSection === 'about' ? 'border-accent/60' : 'border-line'}">
		<div>
			<h2 class="text-sm font-semibold text-ink">3. Cerita Usaha &amp; Cara Pesan</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Ceritakan singkat usahamu serta cara bayar yang diterima.</p>
		</div>

		<label for="input-tagline" class="block text-xs font-medium text-ink">
			Tagline Usaha
			<input
				id="input-tagline"
				name="businessTagline"
				type="text"
				value={spec.business.tagline}
				oninput={(e) => onmutate((d) => { d.business.tagline = e.currentTarget.value; d.meta.sources.tagline = 'pemilik'; })}
				class="mt-1 min-h-[42px] w-full rounded-xl border border-control bg-surface px-3 text-sm text-ink"
			/>
		</label>

		<label for="input-story" class="block text-xs font-medium text-ink">
			Cerita Singkat Usaha
			<textarea
				id="input-story"
				name="businessStory"
				rows={4}
				value={spec.business.story}
				oninput={(e) => onmutate((d) => { d.business.story = e.currentTarget.value; d.meta.sources.story = 'pemilik'; })}
				class="mt-1 w-full resize-none rounded-xl border border-control bg-surface p-3 text-sm text-ink"
			></textarea>
		</label>

		<div class="space-y-2 border-t border-line pt-3">
			<p class="text-xs font-medium text-ink">Metode Pembayaran</p>
			<div class="flex flex-wrap gap-2">
				{#each Object.entries(PAYMENT_LABELS) as [k, lbl]}
					{@const pm = k as PaymentMethod}
					{@const active = spec.business.payment.includes(pm)}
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
					{@const active = spec.business.fulfillment.includes(fm)}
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
	</section>

	<!-- Progressive Disclosure: Bagian Tambahan & Urutan Halaman -->
	<section id="editor-extra" class="overflow-hidden rounded-2xl border border-line bg-surface">
		<button
			type="button"
			onclick={() => (showExtra = !showExtra)}
			aria-expanded={showExtra}
			class="flex min-h-[54px] w-full items-center justify-between gap-3 px-4 py-3 text-left hover:bg-tonal/60"
		>
			<div class="flex min-w-0 items-center gap-2.5">
				<SlidersHorizontal class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
				<div class="min-w-0">
					<p class="text-xs font-semibold text-ink">Atur Bagian Tambahan</p>
					<p class="truncate text-[11px] text-ink-muted">Ulasan, FAQ, izin, info ekspor &amp; urutan ({optionalVisibleCount} aktif)</p>
				</div>
			</div>
			{#if showExtra}
				<ChevronUp class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
			{:else}
				<ChevronDown class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
			{/if}
		</button>

		{#if showExtra}
			<div class="space-y-2 border-t border-line bg-canvas p-3">
				<p class="px-1 text-[11px] text-ink-muted">Nyalakan bagian yang kamu butuhkan, atau geser naik/turun untuk mengatur urutan.</p>
				{#each spec.sections as sec, idx (sec.id)}
					{@const isOptional = OPTIONAL_TYPES.includes(sec.type)}
					{@const isOpen = isOptional && openExtraType === sec.type}
					<div class="overflow-hidden rounded-xl border bg-surface {isOpen ? 'border-accent' : 'border-line'}">
						<div class="flex items-center gap-1 px-2.5 py-1.5">
							{#if isOptional}
								<button
									type="button"
									onclick={() => {
										openExtraType = isOpen ? null : sec.type;
										onselect(isOpen ? null : sec.type);
									}}
									class="flex min-h-[38px] flex-1 items-center gap-2 text-left text-xs font-medium text-ink"
								>
									{#if isOpen}<ChevronUp class="h-3.5 w-3.5 shrink-0 text-accent-ink" aria-hidden="true" />{:else}<ChevronDown class="h-3.5 w-3.5 shrink-0 text-ink-muted" aria-hidden="true" />{/if}
									<span class="truncate {!sec.visible ? 'text-ink-muted line-through' : ''}">{SECTION_LABELS[sec.type]}</span>
								</button>
							{:else}
								<div class="flex min-h-[38px] flex-1 items-center gap-2 px-1 text-left text-xs font-medium text-ink-secondary">
									<span class="truncate">{SECTION_LABELS[sec.type]}</span>
									<span class="rounded-full bg-tonal px-2 py-0.5 text-[10px]">Utama</span>
								</div>
							{/if}

							<div class="flex shrink-0 items-center">
								<button type="button" disabled={idx === 0} onclick={() => moveSection(idx, -1)} aria-label="Pindah ke atas" class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-muted hover:bg-tonal disabled:opacity-30"><ArrowUp class="h-3.5 w-3.5" aria-hidden="true" /></button>
								<button type="button" disabled={idx === spec.sections.length - 1} onclick={() => moveSection(idx, 1)} aria-label="Pindah ke bawah" class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-muted hover:bg-tonal disabled:opacity-30"><ArrowDown class="h-3.5 w-3.5" aria-hidden="true" /></button>
								{#if isOptional}
									<button
										type="button"
										onclick={() => onmutate((d) => (d.sections[idx].visible = !d.sections[idx].visible))}
										aria-label={sec.visible ? 'Sembunyikan' : 'Tampilkan'}
										class="inline-flex h-8 items-center gap-1 rounded-lg px-2 text-[11px] font-medium {sec.visible ? 'bg-success-bg text-success' : 'bg-tonal text-ink-muted'}"
									>
										{#if sec.visible}<Eye class="h-3 w-3" aria-hidden="true" />Tampil{:else}<EyeOff class="h-3 w-3" aria-hidden="true" />Mati{/if}
									</button>
								{/if}
							</div>
						</div>

						{#if isOpen}
							<div class="space-y-3 border-t border-line bg-canvas p-3">
								{#if sec.type === 'trust'}
									<p class="text-[11px] text-ink-secondary">Lencana legalitas hanya tampil apabila nomor sertifikat diisi.</p>
									{#each spec.business.badges as b, i}
										<div class="flex items-center gap-2">
											<select value={b.type} onchange={(e) => onmutate((d) => (d.business.badges[i].type = e.currentTarget.value as BadgeType))} class="min-h-[38px] rounded-lg border border-control bg-surface px-2 text-xs text-ink">
												{#each Object.entries(BADGE_LABELS) as [k, lbl]}<option value={k}>{lbl}</option>{/each}
											</select>
											<input type="text" value={b.number} oninput={(e) => onmutate((d) => (d.business.badges[i].number = e.currentTarget.value))} placeholder="Nomor izin" class="min-h-[38px] flex-1 rounded-lg border border-control bg-surface px-2.5 text-xs text-ink" />
											<button type="button" onclick={() => onmutate((d) => d.business.badges.splice(i, 1))} aria-label="Hapus lencana" class="text-danger"><Trash2 class="h-4 w-4" aria-hidden="true" /></button>
										</div>
									{/each}
									<button type="button" onclick={() => onmutate((d) => d.business.badges.push({ type: 'halal', number: 'ID' }))} class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah Nomor Izin</button>
								{:else if sec.type === 'highlights'}
									{#each spec.highlights as item, i (item.id)}
										<div class="space-y-2 rounded-lg border border-line bg-surface p-2.5">
											<div class="flex justify-between"><span class="text-[11px] font-semibold text-ink-muted">Keunggulan {i + 1}</span><button type="button" onclick={() => onmutate((d) => d.highlights.splice(i, 1))} aria-label="Hapus keunggulan" class="text-danger"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button></div>
											<input type="text" value={item.title} oninput={(e) => onmutate((d) => (d.highlights[i].title = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
											<textarea rows={2} value={item.description} oninput={(e) => onmutate((d) => (d.highlights[i].description = e.currentTarget.value))} class="w-full rounded-lg border border-control bg-canvas p-2 text-xs text-ink"></textarea>
										</div>
									{/each}
									{#if spec.highlights.length < 6}
										<button type="button" onclick={() => onmutate((d) => d.highlights.push({ id: `hl-${Date.now()}`, title: 'Keunggulan Baru', titleEn: 'Highlight', description: 'Tulis penjelasan singkat.', descriptionEn: 'Short note.', icon: 'sparkles' }))} class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah Keunggulan</button>
									{/if}
								{:else if sec.type === 'testimonials'}
									{#each spec.testimonials as t, i (t.id)}
										<div class="space-y-2 rounded-lg border border-line bg-surface p-2.5">
											<div class="flex justify-between"><span class="text-[11px] font-semibold text-ink-muted">Ulasan {i + 1}</span><button type="button" onclick={() => onmutate((d) => d.testimonials.splice(i, 1))} aria-label="Hapus ulasan" class="text-danger"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button></div>
											<input type="text" value={t.author} placeholder="Nama pelanggan" oninput={(e) => onmutate((d) => (d.testimonials[i].author = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
											<input type="text" value={t.role} placeholder="Kota atau peran" oninput={(e) => onmutate((d) => (d.testimonials[i].role = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
											<textarea rows={2} value={t.quote} placeholder="Isi ulasan" oninput={(e) => onmutate((d) => (d.testimonials[i].quote = e.currentTarget.value))} class="w-full rounded-lg border border-control bg-canvas p-2 text-xs text-ink"></textarea>
										</div>
									{/each}
									<button type="button" onclick={() => onmutate((d) => d.testimonials.push({ id: `tm-${Date.now()}`, author: 'Pelanggan', role: 'Pembeli', quote: 'Pelayanan cepat dan memuaskan.', quoteEn: 'Great service.' }))} class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah Ulasan</button>
								{:else if sec.type === 'faq'}
									{#each spec.faqs as f, i (f.id)}
										<div class="space-y-2 rounded-lg border border-line bg-surface p-2.5">
											<div class="flex justify-between"><span class="text-[11px] font-semibold text-ink-muted">FAQ {i + 1}</span><button type="button" onclick={() => onmutate((d) => d.faqs.splice(i, 1))} aria-label="Hapus FAQ" class="text-danger"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button></div>
											<input type="text" value={f.question} placeholder="Pertanyaan pembeli" oninput={(e) => onmutate((d) => (d.faqs[i].question = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
											<textarea rows={2} value={f.answer} placeholder="Jawaban singkat" oninput={(e) => onmutate((d) => (d.faqs[i].answer = e.currentTarget.value))} class="w-full rounded-lg border border-control bg-canvas p-2 text-xs text-ink"></textarea>
										</div>
									{/each}
									<button type="button" onclick={() => onmutate((d) => d.faqs.push({ id: `faq-${Date.now()}`, question: 'Pertanyaan baru?', questionEn: 'Question?', answer: 'Tulis jawaban singkat.', answerEn: 'Answer.' }))} class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah FAQ</button>
								{:else if sec.type === 'rfq'}
									<label class="block text-[11px] font-medium text-ink">MOQ Default
										<input type="text" placeholder="Mis. 500 kg (LCL)" value={spec.business.exportMeta.moqDefault} oninput={(e) => onmutate((d) => (d.business.exportMeta.moqDefault = e.currentTarget.value))} class="mt-1 min-h-[38px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
									</label>
									<label class="block text-[11px] font-medium text-ink">Kapasitas Produksi
										<input type="text" placeholder="Mis. 25 ton / bulan" value={spec.business.exportMeta.productionCapacity} oninput={(e) => onmutate((d) => (d.business.exportMeta.productionCapacity = e.currentTarget.value))} class="mt-1 min-h-[38px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
									</label>
									<label class="block text-[11px] font-medium text-ink">Pelabuhan Muat
										<input type="text" placeholder="Mis. Tanjung Perak, Ambon" value={spec.business.exportMeta.shippingPorts} oninput={(e) => onmutate((d) => (d.business.exportMeta.shippingPorts = e.currentTarget.value))} class="mt-1 min-h-[38px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
									</label>
									<label class="block text-[11px] font-medium text-ink">Waktu Persiapan (Lead Time)
										<input type="text" placeholder="Mis. 14 - 21 hari kerja" value={spec.business.exportMeta.leadTime} oninput={(e) => onmutate((d) => (d.business.exportMeta.leadTime = e.currentTarget.value))} class="mt-1 min-h-[38px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
									</label>
								{/if}
							</div>
						{/if}
					</div>
				{/each}
			</div>
		{/if}
	</section>
</div>
