<script lang="ts">
	import { ArrowDown, ArrowUp, ChevronDown, ChevronUp, Eye, EyeOff, Plus, Trash2 } from 'lucide-svelte';
	import { BADGE_LABELS, SECTION_LABELS, type BadgeType, type SectionType, type SiteSpec, type Timezone } from '$lib/types/site';
	import MediaPicker from './MediaPicker.svelte';

	interface Props {
		siteId: string;
		spec: SiteSpec;
		activeSection: SectionType | null;
		onselect: (type: SectionType | null) => void;
		onmutate: (fn: (draft: SiteSpec) => void, label?: string, saveVersion?: boolean) => void;
	}

	let { siteId, spec, activeSection, onselect, onmutate }: Props = $props();

	let missingCity = $derived(!spec.business.location.city.trim());
	let missingWa = $derived(!spec.business.whatsapp.trim());

	function move(idx: number, delta: number) {
		const target = idx + delta;
		if (target < 0 || target >= spec.sections.length) return;
		onmutate((d) => {
			const next = [...d.sections];
			const [moved] = next.splice(idx, 1);
			next.splice(target, 0, moved);
			d.sections = next;
		}, 'Urutan bagian diubah', true);
	}
</script>

<div class="space-y-3">
	<p class="text-xs leading-relaxed text-ink-muted">
		Ketuk bagian di bawah (atau langsung pada pratinjau kanan) untuk mengubah tulisan, foto, dan jam buka.
	</p>

	{#if missingCity || missingWa}
		<div class="space-y-3 rounded-xl border border-accent/30 bg-accent-tint/50 p-3.5">
			<div>
				<p class="text-xs font-semibold text-ink">Lengkapi Info Penting</p>
				<p class="mt-0.5 text-[11px] text-ink-secondary">Langsung diterapkan tanpa memanggil AI lagi.</p>
			</div>
			{#if missingCity}
				<label class="block text-xs font-medium text-ink">
					Kota Usaha
					<input
						type="text"
						value={spec.business.location.city}
						placeholder="Mis. Makassar, Bandung, Medan"
						oninput={(e) => onmutate((d) => { d.business.location.city = e.currentTarget.value; d.meta.sources.location = 'pemilik'; })}
						class="mt-1 min-h-[38px] w-full rounded-lg border border-control bg-surface px-2.5 text-xs text-ink"
					/>
				</label>
			{/if}
			{#if missingWa}
				<label class="block text-xs font-medium text-ink">
					Nomor WhatsApp Pesanan
					<input
						type="tel"
						inputmode="numeric"
						value={spec.business.whatsapp}
						placeholder="0812xxxxxxxx"
						oninput={(e) => onmutate((d) => { d.business.whatsapp = e.currentTarget.value; d.meta.sources.whatsapp = 'pemilik'; })}
						class="mt-1 min-h-[38px] w-full rounded-lg border border-control bg-surface px-2.5 text-xs text-ink"
					/>
				</label>
			{/if}
		</div>
	{/if}

	<div class="space-y-2">
		{#each spec.sections as sec, idx (sec.id)}
			{@const isOpen = activeSection === sec.type}
			<div class="overflow-hidden rounded-xl border bg-surface transition-colors {isOpen ? 'border-accent' : 'border-line'}">
				<div class="flex items-center gap-1 px-2.5 py-2">
					<button type="button" onclick={() => onselect(isOpen ? null : sec.type)} class="flex min-h-[38px] flex-1 items-center gap-2 text-left text-sm font-medium text-ink">
						{#if isOpen}<ChevronUp class="h-4 w-4 shrink-0 text-accent-ink" aria-hidden="true" />{:else}<ChevronDown class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />{/if}
						<span class="truncate {!sec.visible ? 'text-ink-muted line-through' : ''}">{SECTION_LABELS[sec.type]}</span>
					</button>
					<div class="flex shrink-0 items-center">
						<button type="button" disabled={idx === 0} onclick={() => move(idx, -1)} aria-label="Pindah ke atas" class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-muted hover:bg-tonal disabled:opacity-30"><ArrowUp class="h-3.5 w-3.5" aria-hidden="true" /></button>
						<button type="button" disabled={idx === spec.sections.length - 1} onclick={() => move(idx, 1)} aria-label="Pindah ke bawah" class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-muted hover:bg-tonal disabled:opacity-30"><ArrowDown class="h-3.5 w-3.5" aria-hidden="true" /></button>
						{#if sec.type !== 'hero'}
							<button type="button" onclick={() => onmutate((d) => (d.sections[idx].visible = !d.sections[idx].visible))} aria-label={sec.visible ? 'Sembunyikan' : 'Tampilkan'} class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-muted hover:bg-tonal">
								{#if sec.visible}<Eye class="h-3.5 w-3.5" aria-hidden="true" />{:else}<EyeOff class="h-3.5 w-3.5" aria-hidden="true" />{/if}
							</button>
						{/if}
					</div>
				</div>

				{#if isOpen}
					<div class="space-y-4 border-t border-line bg-canvas p-4">
						{#if sec.type === 'hero'}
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
							<label class="block text-xs font-medium text-ink">Label Kecil Atas
								<input type="text" value={spec.hero.badgeText} oninput={(e) => onmutate((d) => (d.hero.badgeText = e.currentTarget.value))} class="mt-1 min-h-[42px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink" />
							</label>
							<label class="block text-xs font-medium text-ink">Judul Utama
								<input type="text" value={spec.hero.headline} oninput={(e) => onmutate((d) => { d.hero.headline = e.currentTarget.value; d.meta.sources.hero = 'pemilik'; })} class="mt-1 min-h-[42px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink" />
							</label>
							<label class="block text-xs font-medium text-ink">Subjudul
								<textarea rows={3} value={spec.hero.subheadline} oninput={(e) => onmutate((d) => { d.hero.subheadline = e.currentTarget.value; d.meta.sources.hero = 'pemilik'; })} class="mt-1 w-full rounded-lg border border-control bg-surface p-3 text-sm text-ink"></textarea>
							</label>
							<label class="block text-xs font-medium text-ink">Teks Tombol Utama
								<input type="text" value={spec.hero.ctaLabel} oninput={(e) => onmutate((d) => (d.hero.ctaLabel = e.currentTarget.value))} class="mt-1 min-h-[42px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink" />
							</label>
						{:else if sec.type === 'catalog'}
							<p class="text-xs text-ink-secondary">Kelola item katalog, harga, dan foto dari tab <strong>Produk</strong> di panel atas.</p>
						{:else if sec.type === 'about'}
							<label class="block text-xs font-medium text-ink">Tagline Usaha
								<input type="text" value={spec.business.tagline} oninput={(e) => onmutate((d) => { d.business.tagline = e.currentTarget.value; d.meta.sources.tagline = 'pemilik'; })} class="mt-1 min-h-[42px] w-full rounded-lg border border-control bg-surface px-3 text-sm text-ink" />
							</label>
							<label class="block text-xs font-medium text-ink">Cerita Usaha
								<textarea rows={4} value={spec.business.story} oninput={(e) => onmutate((d) => { d.business.story = e.currentTarget.value; d.meta.sources.story = 'pemilik'; })} class="mt-1 w-full rounded-lg border border-control bg-surface p-3 text-sm text-ink"></textarea>
							</label>
						{:else if sec.type === 'trust'}
							<p class="text-xs text-ink-secondary">Lencana legalitas hanya tampil apabila nomor sertifikat diisi.</p>
							{#each spec.business.badges as b, i}
								<div class="flex items-center gap-2">
									<select value={b.type} onchange={(e) => onmutate((d) => (d.business.badges[i].type = e.currentTarget.value as BadgeType))} class="min-h-[40px] rounded-lg border border-control bg-surface px-2 text-xs text-ink">
										{#each Object.entries(BADGE_LABELS) as [k, lbl]}<option value={k}>{lbl}</option>{/each}
									</select>
									<input type="text" value={b.number} oninput={(e) => onmutate((d) => (d.business.badges[i].number = e.currentTarget.value))} placeholder="Nomor izin" class="min-h-[40px] flex-1 rounded-lg border border-control bg-surface px-2.5 text-xs text-ink" />
									<button type="button" onclick={() => onmutate((d) => d.business.badges.splice(i, 1))} aria-label="Hapus lencana" class="text-danger"><Trash2 class="h-4 w-4" aria-hidden="true" /></button>
								</div>
							{/each}
							<button type="button" onclick={() => onmutate((d) => d.business.badges.push({ type: 'halal', number: 'ID' }))} class="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah Nomor Izin</button>
						{:else if sec.type === 'highlights'}
							{#each spec.highlights as item, i (item.id)}
								<div class="space-y-2 rounded-lg border border-line bg-surface p-3">
									<div class="flex justify-between"><span class="text-xs font-semibold text-ink-muted">Keunggulan {i + 1}</span><button type="button" onclick={() => onmutate((d) => d.highlights.splice(i, 1))} class="text-danger"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button></div>
									<input type="text" value={item.title} oninput={(e) => onmutate((d) => (d.highlights[i].title = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
									<textarea rows={2} value={item.description} oninput={(e) => onmutate((d) => (d.highlights[i].description = e.currentTarget.value))} class="w-full rounded-lg border border-control bg-canvas p-2 text-xs text-ink"></textarea>
								</div>
							{/each}
							{#if spec.highlights.length < 6}
								<button type="button" onclick={() => onmutate((d) => d.highlights.push({ id: `hl-${Date.now()}`, title: 'Keunggulan Baru', titleEn: 'Highlight', description: 'Tulis penjelasan singkat.', descriptionEn: 'Short note.', icon: 'sparkles' }))} class="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah</button>
							{/if}
						{:else if sec.type === 'testimonials'}
							{#each spec.testimonials as t, i (t.id)}
								<div class="space-y-2 rounded-lg border border-line bg-surface p-3">
									<div class="flex justify-between"><span class="text-xs font-semibold text-ink-muted">Ulasan {i + 1}</span><button type="button" onclick={() => onmutate((d) => d.testimonials.splice(i, 1))} class="text-danger"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button></div>
									<input type="text" value={t.author} oninput={(e) => onmutate((d) => (d.testimonials[i].author = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
									<input type="text" value={t.role} oninput={(e) => onmutate((d) => (d.testimonials[i].role = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
									<textarea rows={2} value={t.quote} oninput={(e) => onmutate((d) => (d.testimonials[i].quote = e.currentTarget.value))} class="w-full rounded-lg border border-control bg-canvas p-2 text-xs text-ink"></textarea>
								</div>
							{/each}
							<button type="button" onclick={() => onmutate((d) => d.testimonials.push({ id: `tm-${Date.now()}`, author: 'Pelanggan', role: 'Pembeli', quote: 'Pelayanan cepat dan memuaskan.', quoteEn: 'Great service.' }))} class="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah Ulasan</button>
						{:else if sec.type === 'faq'}
							{#each spec.faqs as f, i (f.id)}
								<div class="space-y-2 rounded-lg border border-line bg-surface p-3">
									<div class="flex justify-between"><span class="text-xs font-semibold text-ink-muted">FAQ {i + 1}</span><button type="button" onclick={() => onmutate((d) => d.faqs.splice(i, 1))} class="text-danger"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button></div>
									<input type="text" value={f.question} oninput={(e) => onmutate((d) => (d.faqs[i].question = e.currentTarget.value))} class="min-h-[38px] w-full rounded-lg border border-control bg-canvas px-2.5 text-xs text-ink" />
									<textarea rows={2} value={f.answer} oninput={(e) => onmutate((d) => (d.faqs[i].answer = e.currentTarget.value))} class="w-full rounded-lg border border-control bg-canvas p-2 text-xs text-ink"></textarea>
								</div>
							{/each}
							<button type="button" onclick={() => onmutate((d) => d.faqs.push({ id: `faq-${Date.now()}`, question: 'Pertanyaan baru?', questionEn: 'Question?', answer: 'Tulis jawaban singkat.', answerEn: 'Answer.' }))} class="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink"><Plus class="h-3.5 w-3.5" aria-hidden="true" />Tambah FAQ</button>
						{:else if sec.type === 'rfq'}
							<input type="text" placeholder="MOQ default (mis. 500 kg)" value={spec.business.exportMeta.moqDefault} oninput={(e) => onmutate((d) => (d.business.exportMeta.moqDefault = e.currentTarget.value))} class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
							<input type="text" placeholder="Kapasitas produksi" value={spec.business.exportMeta.productionCapacity} oninput={(e) => onmutate((d) => (d.business.exportMeta.productionCapacity = e.currentTarget.value))} class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
							<input type="text" placeholder="Pelabuhan muat" value={spec.business.exportMeta.shippingPorts} oninput={(e) => onmutate((d) => (d.business.exportMeta.shippingPorts = e.currentTarget.value))} class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
							<input type="text" placeholder="Waktu persiapan (lead time)" value={spec.business.exportMeta.leadTime} oninput={(e) => onmutate((d) => (d.business.exportMeta.leadTime = e.currentTarget.value))} class="min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink" />
						{:else if sec.type === 'contact'}
							<div class="grid grid-cols-2 gap-2">
								<label class="block text-xs font-medium text-ink">Kota
									<input type="text" value={spec.business.location.city} oninput={(e) => onmutate((d) => { d.business.location.city = e.currentTarget.value; d.meta.sources.location = 'pemilik'; })} class="mt-1 min-h-[40px] w-full rounded-lg border border-control bg-surface px-2.5 text-xs text-ink" />
								</label>
								<label class="block text-xs font-medium text-ink">Zona
									<select value={spec.business.timezone} onchange={(e) => onmutate((d) => (d.business.timezone = e.currentTarget.value as Timezone))} class="mt-1 min-h-[40px] w-full rounded-lg border border-control bg-surface px-2 text-xs text-ink">
										<option value="WIB">WIB</option>
										<option value="WITA">WITA</option>
										<option value="WIT">WIT</option>
									</select>
								</label>
							</div>
							<label class="block text-xs font-medium text-ink">Alamat Lengkap
								<textarea rows={2} value={spec.business.location.address} oninput={(e) => onmutate((d) => (d.business.location.address = e.currentTarget.value))} class="mt-1 w-full rounded-lg border border-control bg-surface p-2.5 text-xs text-ink"></textarea>
							</label>
							<label class="block text-xs font-medium text-ink">Nomor WhatsApp
								<input type="tel" inputmode="numeric" value={spec.business.whatsapp} oninput={(e) => onmutate((d) => (d.business.whatsapp = e.currentTarget.value))} placeholder="0812..." class="mt-1 min-h-[40px] w-full rounded-lg border border-control bg-surface px-2.5 text-xs text-ink" />
							</label>
						{/if}
					</div>
				{/if}
			</div>
		{/each}
	</div>
</div>
