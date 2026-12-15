<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ArrowLeft, ArrowRight, Check, Eye, Loader2, Monitor, Smartphone } from 'lucide-svelte';
	import LayoutWireframePreview from '$lib/components/ui/LayoutWireframePreview.svelte';
	import LokaIcon from '$lib/components/ui/LokaIcon.svelte';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import { toastStore } from '$lib/stores/toast.svelte';
	import {
		CATEGORY_LABELS,
		catalogStyleLabel,
		LAYOUT_DEFAULT_CATALOG,
		MODE_LABELS,
		resolveCatalogStyle,
		type BusinessCategory,
		type BusinessMode,
		type CatalogStyle,
		type LayoutId,
		type ResolvedCatalogStyle,
		type StarterTemplate,
		type Timezone
	} from '$lib/types/site';
	import { detectHintFromStory } from '$lib/utils/format';

	let step = $state<1 | 2 | 3>(1);
	let inputMode = $state<'story' | 'template'>('story');
	let templates = $state<StarterTemplate[]>([]);

	let story = $state('');
	let selectedTemplateId = $state('');
	let businessName = $state('');
	let category = $state<BusinessCategory>('kuliner');
	let mode = $state<BusinessMode>('umkm_catalog');
	let city = $state('');
	let province = $state('');
	let timezone = $state<Timezone>('WIB');
	let whatsapp = $state('');
	let bilingual = $state(false);
	let layoutId = $state<LayoutId>('editorial');
	let catalogStyle = $state<CatalogStyle>('auto');
	let layoutPinnedByUser = $state(false);
	let errorMsg = $state('');
	let generating = $state(false);
	let previewPreset = $state<(typeof STYLE_PRESETS)[number] | null>(null);
	let previewDevice = $state<'desktop' | 'mobile'>('desktop');

	let initialized = $state(false);

	const LAYOUT_DEFAULT_TEMPLATE: Record<LayoutId, string> = {
		boutique: 'tpl-fashion',
		gallery: 'tpl-parfum',
		pantry: 'tpl-pantry',
		minimal: 'tpl-keramik',
		export: 'tpl-ekspor',
		artisan: 'tpl-artisan',
		culinary: 'tpl-kuliner',
		service: 'tpl-jasa',
		editorial: 'tpl-kopi'
	};

	function templateForLayout(lid: LayoutId): StarterTemplate | null {
		const preferredId = LAYOUT_DEFAULT_TEMPLATE[lid];
		return (
			templates.find((t) => t.id === preferredId) ??
			templates.find((t) => t.layoutId === lid) ??
			null
		);
	}

	let previewTemplate = $derived(previewPreset ? templateForLayout(previewPreset.layoutId) : null);

	const STYLE_PRESETS: Array<{
		layoutId: LayoutId;
		catalogStyle: ResolvedCatalogStyle;
		title: string;
		desc: string;
	}> = [
		{ layoutId: 'boutique', catalogStyle: 'lookbook', title: 'Lookbook 2 Kolom', desc: 'Foto tegak 2 kolom di HP, cocok fashion & kriya' },
		{ layoutId: 'gallery', catalogStyle: 'atelier', title: 'Galeri Gelap Atelier', desc: 'Kanvas gelap tenang dengan bingkai foto pameran' },
		{ layoutId: 'pantry', catalogStyle: 'hud', title: 'Pantry Kemasan HUD', desc: 'Nuansa hangat cerah + tag kategori & harga di foto' },
		{ layoutId: 'minimal', catalogStyle: 'atelier', title: 'Minimalis Shoji Kyoto', desc: 'Panel judul buram halus & batas arsitektural 1px' },
		{ layoutId: 'export', catalogStyle: 'spotlight', title: 'Tab & Spek Ekspor', desc: 'Hero tegas + tabel spek & tombol tab foto' },
		{ layoutId: 'artisan', catalogStyle: 'carousel', title: 'Galeri Geser Samping', desc: 'Foto kiri & katalog geser horizontal ringkas' },
		{ layoutId: 'culinary', catalogStyle: 'menu', title: 'Menu Ringkas Kuliner', desc: 'Foto besar + baris daftar menu cepat pesan' },
		{ layoutId: 'service', catalogStyle: 'list', title: 'Tabel Tarif Jasa', desc: 'Jelas mencantumkan harga & estimasi waktu' },
		{ layoutId: 'editorial', catalogStyle: 'grid', title: 'Editorial Kartu Bento', desc: '1 produk utama lebar + kartu rapi' }
	];

	function defaultLayoutForCategory(cat: BusinessCategory): LayoutId {
		if (cat === 'fashion') return 'boutique';
		if (cat === 'ekspor') return 'export';
		if (cat === 'kerajinan') return 'artisan';
		if (cat === 'kuliner' || cat === 'kue') return 'culinary';
		if (cat === 'jasa') return 'service';
		return 'editorial';
	}

	const exampleStories = [
		{
			label: 'Kopi Gayo (Aceh)',
			text: 'Kami Kopi Gayo Nusantara di Takengon, Aceh. Jual Kopi Arabika Gayo 250gr 78rb, Drip Bag Isi 10 65rb, dan Cold Brew 25rb. Buka setiap hari jam 8 pagi sampai 9 malam. Siap kirim seluruh Indonesia.'
		},
		{
			label: 'Kue Basah (Makassar)',
			text: 'Saya punya usaha Dapur Kue Sari di Makassar. Menjual Barongko Pisang 25rb, Kue Lapis Beras 30rb, dan Risoles Mayo 15rb. Buka jam 7 pagi sampai 5 sore, bisa ambil sendiri atau antar kurir.'
		},
		{
			label: 'Ekspor Rempah (Ambon)',
			text: 'Kami eksportir Nusantara Spice Export di Ambon, Maluku. Jual pala kering utuh grade A MOQ 500 kg, cengkeh Lalpari MOQ 300 kg, dan kayu manis sticks. Melayani pengiriman FOB dan CIF ke Eropa dan Timur Tengah.'
		},
		{
			label: 'Cuci Sepatu (Yogyakarta)',
			text: 'Kami studio jasa Kilau Shoe Care di Yogyakarta. Melayani Deep Clean 45rb, Fast Clean 25rb, dan Repaint Kanvas 120rb. Buka jam 9 pagi sampai 8 malam.'
		},
		{
			label: 'Tenun Lokal (Kupang)',
			text: 'Usaha Tenun Timur Lestari di Kupang, NTT. Menjual Selendang Tenun Ikat 280rb dan Kain Tenun Sabu 650rb. Cocok untuk oleh-oleh dan koleksi busana.'
		},
		{
			label: 'Rendang Padang',
			text: 'Warung Rasa Minang di Padang. Jual Rendang Sapi 250gr 95rb, Dendeng Balado 85rb, dan Sambal Lado Mudo 35rb. Bisa kirim vacuum ke luar kota.'
		}
	];

	$effect(() => {
		fetch('/api/templates')
			.then((r) => (r.ok ? r.json() : { templates: [] }))
			.then((d) => {
				templates = Array.isArray(d?.templates) ? d.templates : [];
			})
			.catch(() => {});
	});

	$effect(() => {
		if (initialized) return;
		initialized = true;
		const sp = page.url.searchParams;
		const qCat = sp.get('kategori');
		const qDesain = sp.get('desain');
		const qMode = sp.get('mode');
		const qStory = sp.get('story');
		const qLayout = sp.get('layout');
		const qKatalog = sp.get('katalog');

		if (qCat && qCat in CATEGORY_LABELS) {
			category = qCat as BusinessCategory;
			if (qCat === 'ekspor') {
				mode = 'export_b2b';
				bilingual = true;
			} else if (qCat === 'jasa') {
				mode = 'service_local';
			}
			layoutId = defaultLayoutForCategory(category);
		}
		if (qMode && qMode in MODE_LABELS) {
			mode = qMode as BusinessMode;
			if (mode === 'export_b2b') bilingual = true;
		}
		if (qDesain) {
			selectedTemplateId = qDesain;
			inputMode = 'template';
		}
		if (qLayout && qLayout in LAYOUT_DEFAULT_CATALOG) {
			layoutId = qLayout as LayoutId;
			catalogStyle = LAYOUT_DEFAULT_CATALOG[layoutId];
			layoutPinnedByUser = true;
		}
		if (qKatalog && ['auto', 'grid', 'lookbook', 'spotlight', 'carousel', 'menu', 'list', 'atelier', 'hud'].includes(qKatalog)) {
			catalogStyle = qKatalog as CatalogStyle;
			layoutPinnedByUser = true;
		}
		if (qStory) {
			story = qStory;
			inputMode = 'story';
		}
	});

	function goToStep2() {
		errorMsg = '';
		if (inputMode === 'story' && story.trim().length < 12) {
			errorMsg = 'Ceritakan sedikit tentang usahamu (minimal 1 kalimat) atau pilih contoh di bawah.';
			return;
		}
		if (inputMode === 'template' && !selectedTemplateId) {
			errorMsg = 'Pilih salah satu desain terlebih dahulu.';
			return;
		}

		if (inputMode === 'story') {
			const hint = detectHintFromStory(story);
			if (hint.category && hint.category !== 'lainnya' && hint.category in CATEGORY_LABELS) {
				category = hint.category as BusinessCategory;
				if (category === 'ekspor') {
					mode = 'export_b2b';
					bilingual = true;
				} else if (category === 'jasa') {
					mode = 'service_local';
				} else {
					mode = 'umkm_catalog';
				}
			}
			if (hint.city && !city.trim()) city = hint.city;
			if (hint.province && !province.trim()) province = hint.province;
			if (hint.city) timezone = hint.timezone;
			if (!layoutPinnedByUser) {
				layoutId = defaultLayoutForCategory(category);
				catalogStyle = LAYOUT_DEFAULT_CATALOG[layoutId];
			}
		} else {
			const tpl = templates.find((t) => t.id === selectedTemplateId);
			if (tpl) {
				category = tpl.category;
				mode = tpl.mode;
				if (tpl.mode === 'export_b2b') bilingual = true;
				if (!layoutPinnedByUser) {
					layoutId = tpl.layoutId;
					catalogStyle = resolveCatalogStyle(tpl.spec.design);
				}
			}
		}
		step = 2;
	}

	async function generateWebsite() {
		errorMsg = '';
		step = 3;
		generating = true;
		try {
			const res = await fetch('/api/sites/generate', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					story: inputMode === 'story' ? story.trim() : '',
					templateId: selectedTemplateId || undefined,
					businessName: businessName.trim() || undefined,
					category,
					mode,
					city: city.trim() || undefined,
					province: province.trim() || undefined,
					whatsapp: whatsapp.trim() || undefined,
					bilingual,
					layoutId,
					catalogStyle
				})
			});
			const data = await res.json().catch(() => null);
			if (!res.ok || !data?.site?.id) {
				errorMsg = data?.error || 'Belum dapat menyusun website saat ini. Coba lagi.';
				step = 2;
				toastStore.show(errorMsg, 'error');
				return;
			}
			toastStore.show('Website usahamu siap dirapikan!', 'success');
			await goto(`/studio/${data.site.id}`);
		} catch {
			errorMsg = 'Koneksi ke server terputus. Coba ulangi beberapa detik lagi.';
			step = 2;
		} finally {
			generating = false;
		}
	}
</script>

<svelte:head>
	<title>Buat Website Baru - LokaWeb</title>
</svelte:head>

<div class="min-h-screen bg-canvas text-ink">
	<Navbar />

	<main class="mx-auto max-w-3xl px-4 py-10 sm:px-6 sm:py-14">
		<!-- Step progress indicator -->
		<nav aria-label="Langkah pembuatan website" class="relative mb-7">
			<div
				aria-hidden="true"
				class="pointer-events-none absolute top-4 right-[16.666%] left-[16.666%] h-px bg-line sm:hidden"
			>
				<div
					class="h-full bg-success/70 transition-all duration-300"
					style="width: {step === 1 ? '0%' : step === 2 ? '50%' : '100%'};"
				></div>
			</div>
			<ol class="relative grid grid-cols-3 gap-2 text-xs font-semibold sm:flex sm:items-center sm:gap-3">
				{#each [
					{ n: 1, label: 'Cerita / Desain' },
					{ n: 2, label: 'Detail Usaha' },
					{ n: 3, label: 'Siapkan Website' }
				] as s, idx (s.n)}
					{#if idx > 0}
						<li
							aria-hidden="true"
							class="hidden h-px flex-1 transition-colors duration-200 sm:block {step > idx ? 'bg-success/65' : 'bg-line'}"
						></li>
					{/if}
					<li
						aria-current={step === s.n ? 'step' : undefined}
						class="relative z-10 flex min-w-0 flex-col items-center gap-1.5 text-center sm:shrink-0 sm:flex-row sm:gap-2.5 sm:text-left"
					>
						<span
							class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full tabular-nums text-xs transition-colors {step > s.n
								? 'bg-success text-white'
								: step === s.n
									? 'bg-accent text-white shadow-[var(--shadow-xs)]'
									: 'border border-line bg-surface text-ink-muted'}"
						>
							{#if step > s.n}<Check class="h-4 w-4" aria-hidden="true" />{:else}{s.n}{/if}
						</span>
						<span
							class="max-w-full truncate text-[12px] sm:text-[13px] {step === s.n
								? 'text-ink'
								: step > s.n
									? 'text-ink-secondary'
									: 'text-ink-muted'}"
						>
							{s.label}
						</span>
					</li>
				{/each}
			</ol>
		</nav>

		{#if step === 1}
			<div class="rounded-3xl border border-line bg-surface p-6 shadow-[var(--shadow-sm)] sm:p-8">
				<h1 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
					Bagaimana kamu ingin mulai?
				</h1>
				<p class="mt-2 text-[15px] text-ink-secondary">
					Tulis cerita singkat seperti chat WhatsApp, atau langsung pilih desain yang sudah jadi.
				</p>

				<div class="mt-6 grid grid-cols-2 gap-2 rounded-2xl border border-line bg-tonal p-1.5">
					<button
						type="button"
						onclick={() => (inputMode = 'story')}
						class="inline-flex min-h-[44px] items-center justify-center gap-2 rounded-xl text-sm font-semibold transition-colors {inputMode === 'story' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted hover:text-ink'}"
					>
						<LokaIcon name="story" class="h-4 w-4" />Ceritakan Usaha
					</button>
					<button
						type="button"
						onclick={() => (inputMode = 'template')}
						class="inline-flex min-h-[44px] items-center justify-center gap-2 rounded-xl text-sm font-semibold transition-colors {inputMode === 'template' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted hover:text-ink'}"
					>
						<LokaIcon name="templates" class="h-4 w-4" />Pilih Desain
					</button>
				</div>

				{#if inputMode === 'story'}
					<div class="mt-6 space-y-4">
						<label class="block text-sm font-medium text-ink">
							Ceritakan usaha, produk, harga, dan jam bukamu
							<textarea
								rows={5}
								bind:value={story}
								placeholder="Contoh: Kami Kopi Gayo Nusantara di Takengon, Aceh. Jual Kopi Arabika 250gr 78rb dan Cold Brew 25rb. Buka jam 8 pagi sampai 9 malam."
								class="mt-2 w-full rounded-2xl border border-control bg-canvas p-4 text-[15px] leading-relaxed text-ink placeholder:text-ink-muted"
							></textarea>
						</label>

						<div>
							<p class="mb-2 text-xs font-semibold text-ink-muted">Atau coba salah satu contoh:</p>
							<div class="flex flex-wrap gap-2">
								{#each exampleStories as ex (ex.label)}
									<button
										type="button"
										onclick={() => {
											story = ex.text;
											city = '';
											province = '';
										}}
										class="min-h-[36px] rounded-full border border-line bg-tonal px-3.5 text-xs font-medium text-ink-secondary transition-colors hover:border-accent hover:text-ink"
									>
										{ex.label}
									</button>
								{/each}
							</div>
						</div>
					</div>
				{:else}
					<div class="mt-6 grid grid-cols-1 gap-3 sm:grid-cols-2">
						{#each templates as tpl (tpl.id)}
							<button
								type="button"
								onclick={() => (selectedTemplateId = tpl.id)}
								class="overflow-hidden rounded-2xl border text-left transition-all {selectedTemplateId === tpl.id
									? 'border-accent bg-accent-tint/50 ring-2 ring-accent/25'
									: 'border-line bg-canvas hover:border-control'}"
							>
								<div class="aspect-[16/9] overflow-hidden bg-tonal">
									<img src={tpl.previewImage} alt={tpl.name} class="h-full w-full object-cover" />
								</div>
								<div class="p-3.5">
									<p class="text-sm font-semibold text-ink">{tpl.name}</p>
									<div class="mt-1 flex flex-wrap items-center gap-1.5">
										<span class="text-xs text-ink-secondary">{CATEGORY_LABELS[tpl.category]}</span>
										<span class="rounded-full bg-accent-tint px-2 py-0.5 text-[10px] font-semibold text-accent-ink">
											{catalogStyleLabel(resolveCatalogStyle(tpl.spec.design))}
										</span>
									</div>
								</div>
							</button>
						{/each}
					</div>
				{/if}

				{#if errorMsg}
					<p role="alert" class="mt-5 rounded-xl bg-danger-bg px-4 py-3 text-sm font-medium text-danger">{errorMsg}</p>
				{/if}

				<div class="mt-8 flex justify-end">
					<button
						type="button"
						onclick={goToStep2}
						class="inline-flex min-h-[50px] items-center gap-2 rounded-2xl bg-accent px-7 text-sm font-semibold text-white hover:bg-accent-hover"
					>
						Lanjut ke Detail Usaha
						<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
				</div>
			</div>
		{:else if step === 2}
			<div class="rounded-3xl border border-line bg-surface p-6 shadow-[var(--shadow-sm)] sm:p-8">
				<h1 class="text-2xl font-semibold tracking-tight text-ink">
					Periksa informasi dasar usahamu
				</h1>
				<p class="mt-2 text-[15px] text-ink-secondary">
					Kami sudah mendeteksi kategori dan lokasi otomatis dari ceritamu. Ubah bila perlu sebelum website disusun.
				</p>

				<div class="mt-6 space-y-5">
					<label class="block text-sm font-medium text-ink">
						Nama Usaha (opsional, otomatis terisi bila kosong)
						<input
							type="text"
							bind:value={businessName}
							placeholder="Contoh: Kopi Gayo Nusantara"
							class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-4 text-sm text-ink"
						/>
					</label>

					<div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
						<label class="block text-sm font-medium text-ink">
							Bidang Usaha
							<select
								bind:value={category}
								onchange={() => {
									if (category === 'ekspor') { mode = 'export_b2b'; bilingual = true; }
									else if (category === 'jasa') mode = 'service_local';
									else mode = 'umkm_catalog';
									if (!layoutPinnedByUser) {
										layoutId = defaultLayoutForCategory(category);
										catalogStyle = LAYOUT_DEFAULT_CATALOG[layoutId];
									}
								}}
								class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
							>
								{#each Object.entries(CATEGORY_LABELS) as [k, lbl]}
									<option value={k}>{lbl}</option>
								{/each}
							</select>
						</label>

						<label class="block text-sm font-medium text-ink">
							Jenis Website
							<select
								bind:value={mode}
								onchange={() => { if (mode === 'export_b2b') bilingual = true; }}
								class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
							>
								{#each Object.entries(MODE_LABELS) as [k, lbl]}
									<option value={k}>{lbl}</option>
								{/each}
							</select>
						</label>
					</div>

					<div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
						<label class="block text-sm font-medium text-ink">
							Kota
							<input
								type="text"
								bind:value={city}
								placeholder="Contoh: Takengon"
								class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-4 text-sm text-ink"
							/>
						</label>
						<label class="block text-sm font-medium text-ink">
							Provinsi
							<input
								type="text"
								bind:value={province}
								placeholder="Contoh: Aceh"
								class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-4 text-sm text-ink"
							/>
						</label>
						<label class="block text-sm font-medium text-ink">
							Zona Waktu
							<select
								bind:value={timezone}
								class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink"
							>
								<option value="WIB">WIB</option>
								<option value="WITA">WITA</option>
								<option value="WIT">WIT</option>
							</select>
						</label>
					</div>

					<label class="block text-sm font-medium text-ink">
						Nomor WhatsApp Pesanan (opsional, bisa diisi nanti)
						<input
							type="tel"
							inputmode="numeric"
							bind:value={whatsapp}
							placeholder="0812xxxxxxxx"
							class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-4 text-sm text-ink"
						/>
						<span class="mt-1.5 flex items-center gap-1.5 text-xs text-ink-muted">
							<LokaIcon name="shield" class="h-4 w-4 text-success" />
							Nomor WhatsApp disamarkan otomatis dan tidak pernah dikirim ke layanan AI eksternal.
						</span>
					</label>

					<label class="flex cursor-pointer items-center gap-3 rounded-2xl border border-line bg-tonal p-4 text-sm text-ink">
						<input type="checkbox" bind:checked={bilingual} class="h-4 w-4 accent-[var(--accent)]" />
						<span>Aktifkan tombol dua bahasa (Indonesia &amp; Inggris) untuk menjangkau buyer luar negeri.</span>
					</label>

					<div>
						<div class="mb-2">
							<p class="text-sm font-medium text-ink">Gaya Tampilan &amp; Katalog Produk</p>
							<p class="text-xs text-ink-muted">Agar tiap situs tampil unik sesuai usahamu. Masih bisa diganti kapan saja di Studio.</p>
						</div>
						<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
							{#each STYLE_PRESETS as preset (preset.layoutId)}
								{@const active = layoutId === preset.layoutId && (catalogStyle === 'auto' || catalogStyle === preset.catalogStyle)}
								{@const sampleTpl = templateForLayout(preset.layoutId)}
								<div
									class="flex h-full flex-col overflow-hidden rounded-2xl border transition-colors {active ? 'border-accent bg-accent-tint/50 ring-1 ring-accent' : 'border-line bg-canvas hover:border-control'}"
								>
									<button
										type="button"
										onclick={() => {
											layoutId = preset.layoutId;
											catalogStyle = preset.catalogStyle;
											layoutPinnedByUser = true;
										}}
										aria-pressed={active}
										class="flex flex-1 flex-col p-3 text-left"
									>
										<LayoutWireframePreview layoutId={preset.layoutId} showCatalog={true} class="mb-2.5" />
										<div class="flex w-full items-center justify-between gap-2">
											<p class="text-xs font-semibold text-ink">{preset.title}</p>
											{#if active}
												<span class="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-accent text-white">
													<Check class="h-2.5 w-2.5" aria-hidden="true" />
												</span>
											{/if}
										</div>
										<p class="mt-1 text-[11px] leading-relaxed text-ink-secondary">{preset.desc}</p>
									</button>
									<div class="flex items-center justify-between gap-2 border-t border-line/80 bg-surface/60 px-3 py-2">
										<span class="truncate text-[10px] font-semibold uppercase tracking-wide text-ink-muted">
											{catalogStyleLabel(preset.catalogStyle)}
										</span>
										{#if sampleTpl}
											<button
												type="button"
												onclick={() => {
													previewPreset = preset;
													previewDevice = 'desktop';
												}}
												class="inline-flex min-h-[28px] shrink-0 items-center gap-1 rounded-lg border border-control bg-surface px-2.5 text-[11px] font-medium text-ink hover:bg-tonal"
											>
												<Eye class="h-3.5 w-3.5" aria-hidden="true" />
												Pratinjau
											</button>
										{/if}
									</div>
								</div>
							{/each}
						</div>
					</div>
				</div>

				{#if errorMsg}
					<p role="alert" class="mt-5 rounded-xl bg-danger-bg px-4 py-3 text-sm font-medium text-danger">{errorMsg}</p>
				{/if}

				<div class="mt-8 flex flex-wrap items-center justify-between gap-3">
					<button
						type="button"
						onclick={() => (step = 1)}
						class="inline-flex min-h-[48px] items-center gap-2 rounded-2xl border border-control bg-surface px-5 text-sm font-medium text-ink hover:bg-tonal"
					>
						<ArrowLeft class="h-4 w-4" aria-hidden="true" />
						Kembali
					</button>
					<button
						type="button"
						disabled={generating}
						onclick={generateWebsite}
						class="inline-flex min-h-[50px] items-center gap-2 rounded-2xl bg-accent px-7 text-sm font-semibold text-white hover:bg-accent-hover disabled:opacity-60"
					>
						<LokaIcon name="spark" class="h-4 w-4" />
						Susun Website Sekarang
					</button>
				</div>
			</div>
		{:else}
			<div class="rounded-3xl border border-line bg-surface p-10 text-center shadow-[var(--shadow-sm)] sm:p-14">
				<div class="mx-auto inline-flex h-16 w-16 items-center justify-center rounded-2xl bg-accent-tint text-accent-ink">
					<Loader2 class="h-8 w-8 animate-spin" aria-hidden="true" />
				</div>
				<h1 class="mt-6 text-2xl font-semibold text-ink">Menyiapkan website usahamu...</h1>
				<p class="mx-auto mt-2 max-w-md text-[15px] text-ink-secondary">
					Kami sedang menata halaman utama, daftar produk, jam buka sesuai zona waktu, dan tombol WhatsApp. Sebentar lagi kamu akan diarahkan ke Studio.
				</p>
			</div>
		{/if}
	</main>
</div>

<ModalDialog
	open={Boolean(previewPreset && previewTemplate)}
	title={previewPreset ? `Pratinjau: ${previewPreset.title}` : ''}
	subtitle={previewPreset?.desc ?? ''}
	size="xl"
	onclose={() => (previewPreset = null)}
>
	{#if previewPreset && previewTemplate}
		<div class="space-y-4">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<p class="text-xs text-ink-secondary">
					Contoh interaktif memakai <strong>{previewTemplate.name}</strong>. Seluruh teks, harga, dan foto akan diganti sesuai usahamu.
				</p>
				<div class="inline-flex rounded-xl border border-line bg-tonal p-1">
					<button
						type="button"
						onclick={() => (previewDevice = 'desktop')}
						aria-pressed={previewDevice === 'desktop'}
						class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium {previewDevice === 'desktop' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}"
					>
						<Monitor class="h-3.5 w-3.5" aria-hidden="true" />Desktop
					</button>
					<button
						type="button"
						onclick={() => (previewDevice = 'mobile')}
						aria-pressed={previewDevice === 'mobile'}
						class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium {previewDevice === 'mobile' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}"
					>
						<Smartphone class="h-3.5 w-3.5" aria-hidden="true" />Ponsel
					</button>
				</div>
			</div>

			<div class="flex justify-center rounded-2xl border border-line bg-tonal p-3">
				<div class="w-full overflow-hidden rounded-xl border border-line bg-white transition-all {previewDevice === 'mobile' ? 'max-w-[390px]' : ''}">
					<SiteRenderer
						spec={previewTemplate.spec}
						mode="showcase"
						slug={previewTemplate.sampleSlug}
						forcedCatalogStyle={previewPreset.catalogStyle}
					/>
				</div>
			</div>
		</div>
	{/if}
	{#snippet footer()}
		<button
			type="button"
			onclick={() => (previewPreset = null)}
			class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink hover:bg-tonal"
		>
			Tutup
		</button>
		{#if previewPreset}
			<button
				type="button"
				onclick={() => {
					if (!previewPreset) return;
					layoutId = previewPreset.layoutId;
					catalogStyle = previewPreset.catalogStyle;
					layoutPinnedByUser = true;
					previewPreset = null;
				}}
				class="inline-flex min-h-[44px] items-center gap-1.5 rounded-xl bg-accent px-5 text-sm font-semibold text-white hover:bg-accent-hover"
			>
				<Check class="h-4 w-4" aria-hidden="true" />
				Pilih Gaya Ini
			</button>
		{/if}
	{/snippet}
</ModalDialog>
