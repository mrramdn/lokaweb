<script lang="ts">
	import { page } from '$app/state';
	import {
		ArrowLeft,
		CheckCircle2,
		ChevronDown,
		Download,
		ExternalLink,
		Eye,
		History,
		Loader2,
		Monitor,
		Moon,
		MoreHorizontal,
		Palette,
		Redo2,
		Rocket,
		RotateCcw,
		ShoppingBag,
		Smartphone,
		Sparkles,
		Store,
		Sun,
		Undo2
	} from 'lucide-svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import SectionEditor from '$lib/components/studio/SectionEditor.svelte';
	import ProductManager from '$lib/components/studio/ProductManager.svelte';
	import DesignPanel from '$lib/components/studio/DesignPanel.svelte';
	import AiAssistPanel from '$lib/components/studio/AiAssistPanel.svelte';
	import PublishModals from '$lib/components/studio/PublishModals.svelte';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import { toastStore } from '$lib/stores/toast.svelte';
	import type { SectionType, SiteRecord, SiteSpec, VersionRecord } from '$lib/types/site';

	type StudioTab = 'info' | 'produk' | 'tampilan' | 'ai';
	type DeviceMode = 'desktop' | 'mobile';

	const clone = <T>(v: T): T => JSON.parse(JSON.stringify($state.snapshot(v)));

	let siteId = $derived(page.params.id ?? '');
	let site = $state<SiteRecord | null>(null);
	let spec = $state<SiteSpec | null>(null);
	let versions = $state<VersionRecord[]>([]);
	let loading = $state(true);
	let loadError = $state('');

	let activeTab = $state<StudioTab>('info');
	let activeSection = $state<SectionType | null>('hero');
	let selectTick = $state(0);
	let editingProductId = $state<string | null>(null);
	let device = $state<DeviceMode>('desktop');
	let previewLang = $state<'id' | 'en'>('id');
	let mobilePane = $state<'editor' | 'preview'>('editor');

	let saveState = $state<'saved' | 'saving' | 'error'>('saved');
	let publishOpen = $state(false);
	let toolkitOpen = $state(false);
	let moreOpen = $state(false);
	let historyOpen = $state(false);
	let moreWrapEl = $state<HTMLDivElement | null>(null);
	let sidebarScrollEl = $state<HTMLDivElement | null>(null);

	function switchTab(tab: StudioTab) {
		activeTab = tab;
		if (sidebarScrollEl) sidebarScrollEl.scrollTop = 0;
	}

	let past = $state<SiteSpec[]>([]);
	let future = $state<SiteSpec[]>([]);
	let saveTimer: ReturnType<typeof setTimeout> | null = null;

	let unpricedCount = $derived(
		spec && spec.business.mode !== 'export_b2b'
			? spec.products.filter((p) => !p.hidden && p.price <= 0).length
			: 0
	);

	async function loadVersions(id: string) {
		try {
			const res = await fetch(`/api/sites/${id}/versions`);
			if (res.ok) {
				const d = await res.json();
				versions = Array.isArray(d?.versions) ? d.versions : [];
			}
		} catch {
			// ignore version list failure
		}
	}

	$effect(() => {
		const id = siteId;
		if (!id) return;
		loading = true;
		loadError = '';
		fetch(`/api/sites/${id}`)
			.then(async (r) => {
				const d = await r.json().catch(() => null);
				if (!r.ok || !d?.site) {
					loadError = d?.error || 'Website tidak ditemukan atau kamu belum memiliki akses.';
					return;
				}
				site = d.site;
				spec = clone(d.site.spec);
				past = [];
				future = [];
				loadVersions(id);
			})
			.catch(() => {
				loadError = 'Gagal memuat website dari server.';
			})
			.finally(() => {
				loading = false;
			});
	});

	$effect(() => {
		if (!moreOpen) return;
		function onDocClick(e: MouseEvent) {
			if (moreWrapEl && !moreWrapEl.contains(e.target as Node)) {
				moreOpen = false;
			}
		}
		function onKeyDown(e: KeyboardEvent) {
			if (e.key === 'Escape') moreOpen = false;
		}
		document.addEventListener('mousedown', onDocClick);
		document.addEventListener('keydown', onKeyDown);
		return () => {
			document.removeEventListener('mousedown', onDocClick);
			document.removeEventListener('keydown', onKeyDown);
		};
	});

	async function persist(nextSpec: SiteSpec, saveVersion = false, label = 'Perubahan disimpan') {
		if (!siteId) return;
		saveState = 'saving';
		try {
			const res = await fetch(`/api/sites/${siteId}`, {
				method: 'PATCH',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ spec: nextSpec, saveVersion, label })
			});
			const d = await res.json().catch(() => null);
			if (!res.ok || !d?.site) {
				saveState = 'error';
				return;
			}
			site = d.site;
			saveState = 'saved';
			if (saveVersion) {
				await loadVersions(siteId);
			}
		} catch {
			saveState = 'error';
		}
	}

	function mutate(fn: (draft: SiteSpec) => void, label = 'Perubahan disimpan', saveVersion = false) {
		if (!spec) return;
		const prev = clone(spec);
		const draft = clone(spec);
		fn(draft);
		past = [...past.slice(-24), prev];
		future = [];
		spec = draft;

		if (saveTimer) clearTimeout(saveTimer);
		if (saveVersion) {
			void persist(draft, true, label);
		} else {
			saveState = 'saving';
			saveTimer = setTimeout(() => {
				void persist(draft, false, label);
			}, 480);
		}
	}

	function undo() {
		if (!past.length || !spec) return;
		const prev = past[past.length - 1];
		past = past.slice(0, -1);
		future = [clone(spec), ...future.slice(0, 24)];
		spec = prev;
		void persist(prev, false, 'Urungkan perubahan');
	}

	function redo() {
		if (!future.length || !spec) return;
		const next = future[0];
		future = future.slice(1);
		past = [...past.slice(-24), clone(spec)];
		spec = next;
		void persist(next, false, 'Ulangi perubahan');
	}

	async function restoreVersion(versionId: string) {
		if (!siteId) return;
		const res = await fetch(`/api/sites/${siteId}/restore`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ versionId })
		});
		const d = await res.json().catch(() => null);
		if (!res.ok || !d?.site?.spec) {
			toastStore.show(d?.error || 'Gagal memulihkan versi.', 'error');
			return;
		}
		if (spec) past = [...past.slice(-24), clone(spec)];
		site = d.site;
		spec = clone(d.site.spec);
		await loadVersions(siteId);
		historyOpen = false;
		toastStore.show('Versi sebelumnya berhasil dipulihkan.', 'success');
	}

	function openSectionFromPreview(sec: SectionType) {
		activeSection = sec;
		selectTick += 1;
		switchTab(sec === 'catalog' ? 'produk' : 'info');
		mobilePane = 'editor';
	}
</script>

<svelte:head>
	<title>{spec ? `Ubah Website: ${spec.business.name}` : 'Studio Website'} - LokaWeb</title>
</svelte:head>

{#if loading}
	<div class="flex min-h-screen flex-col items-center justify-center gap-3 bg-canvas text-ink">
		<Loader2 class="h-7 w-7 animate-spin text-accent-ink" aria-hidden="true" />
		<p class="text-sm text-ink-secondary">Membuka halaman edit website...</p>
	</div>
{:else if loadError || !site || !spec}
	<div class="flex min-h-screen flex-col items-center justify-center gap-4 bg-canvas px-4 text-center text-ink">
		<h1 class="text-2xl font-semibold">Website tidak dapat dibuka</h1>
		<p class="max-w-md text-sm text-ink-secondary">{loadError || 'Website tidak ditemukan.'}</p>
		<div class="flex flex-wrap justify-center gap-3">
			<a href="/dashboard" class="inline-flex min-h-[44px] items-center rounded-xl border border-control px-4 text-sm font-medium text-ink">Ke Dasbor</a>
			<a href="/mulai" class="inline-flex min-h-[44px] items-center rounded-xl bg-accent px-5 text-sm font-semibold text-white">Buat Website Baru</a>
		</div>
	</div>
{:else}
	<div class="flex h-dvh flex-col overflow-hidden bg-canvas text-ink">
		<!-- Clean 56px Top Bar -->
		<header class="flex h-14 shrink-0 items-center justify-between gap-2 border-b border-line bg-surface px-3 sm:px-4">
			<!-- Left: Back + Business Name + Status -->
			<div class="flex min-w-0 items-center gap-2">
				<a
					href="/dashboard"
					aria-label="Kembali ke dasbor"
					class="inline-flex h-9 shrink-0 items-center gap-1.5 rounded-lg border border-line px-2.5 text-xs font-medium text-ink hover:bg-tonal"
				>
					<ArrowLeft class="h-4 w-4" aria-hidden="true" />
					<span class="hidden sm:inline">Dasbor</span>
				</a>
				<input
					type="text"
					value={spec.business.name}
					aria-label="Nama website"
					oninput={(e) => {
						const v = e.currentTarget.value;
						mutate((d) => {
							d.business.name = v;
							d.meta.sources.name = 'pemilik';
						});
					}}
					class="min-w-0 max-w-[150px] truncate rounded-lg border border-transparent bg-transparent px-2 py-1 text-sm font-semibold text-ink hover:border-line focus:border-accent sm:max-w-[230px]"
				/>
				<span class="hidden shrink-0 rounded-full px-2.5 py-0.5 text-[11px] font-semibold sm:inline-flex {site.status === 'published' ? 'bg-success-bg text-success' : 'bg-tonal text-ink-secondary'}">
					{site.status === 'published' ? 'Tayang' : 'Draf'}
				</span>
				<span class="hidden text-xs text-ink-muted xl:inline-flex xl:items-center xl:gap-1">
					{#if saveState === 'saving'}
						Menyimpan...
					{:else if saveState === 'error'}
						Gagal simpan
					{:else}
						<CheckCircle2 class="h-3.5 w-3.5 text-success" aria-hidden="true" />Tersimpan
					{/if}
				</span>
			</div>

			<!-- Center: Simple Komputer / HP Switcher -->
			<div class="hidden items-center gap-2 md:flex">
				<div class="inline-flex rounded-xl border border-line bg-tonal p-0.5" role="group" aria-label="Ukuran layar pratinjau">
					<button
						type="button"
						onclick={() => (device = 'desktop')}
						aria-pressed={device === 'desktop'}
						class="inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-xs font-semibold transition-colors {device === 'desktop' ? 'bg-surface text-ink shadow-[var(--shadow-xs)] ring-1 ring-control/30 dark:bg-elevated dark:text-white' : 'text-ink-muted hover:text-ink'}"
					>
						<Monitor class="h-3.5 w-3.5" aria-hidden="true" />Komputer
					</button>
					<button
						type="button"
						onclick={() => (device = 'mobile')}
						aria-pressed={device === 'mobile'}
						class="inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-xs font-semibold transition-colors {device === 'mobile' ? 'bg-surface text-ink shadow-[var(--shadow-xs)] ring-1 ring-control/30 dark:bg-elevated dark:text-white' : 'text-ink-muted hover:text-ink'}"
					>
						<Smartphone class="h-3.5 w-3.5" aria-hidden="true" />HP
					</button>
				</div>

				{#if spec.business.bilingual}
					<div class="inline-flex rounded-xl border border-line bg-tonal p-0.5 text-xs font-semibold" role="group" aria-label="Bahasa pratinjau">
						<button type="button" onclick={() => (previewLang = 'id')} aria-pressed={previewLang === 'id'} class="h-8 rounded-lg px-2.5 {previewLang === 'id' ? 'bg-surface text-ink shadow-[var(--shadow-xs)] ring-1 ring-control/30 dark:bg-elevated dark:text-white' : 'text-ink-muted hover:text-ink'}">ID</button>
						<button type="button" onclick={() => (previewLang = 'en')} aria-pressed={previewLang === 'en'} class="h-8 rounded-lg px-2.5 {previewLang === 'en' ? 'bg-surface text-ink shadow-[var(--shadow-xs)] ring-1 ring-control/30 dark:bg-elevated dark:text-white' : 'text-ink-muted hover:text-ink'}">EN</button>
					</div>
				{/if}
			</div>

			<!-- Right: Undo + Lainnya Menu + Primary Publish CTA -->
			<div class="flex shrink-0 items-center gap-1.5 sm:gap-2">
				<button
					type="button"
					onclick={undo}
					disabled={past.length === 0}
					aria-label="Urungkan perubahan"
					title="Urungkan"
					class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line bg-tonal text-ink hover:bg-elevated disabled:opacity-35"
				>
					<Undo2 class="h-4 w-4" aria-hidden="true" />
				</button>

				<div class="relative" bind:this={moreWrapEl}>
					<button
						type="button"
						onclick={() => (moreOpen = !moreOpen)}
						aria-expanded={moreOpen}
						aria-haspopup="menu"
						aria-label="Menu lainnya"
						class="inline-flex h-9 items-center gap-1 rounded-lg border border-line bg-tonal px-2.5 text-xs font-medium text-ink hover:border-control"
					>
						<MoreHorizontal class="h-4 w-4" aria-hidden="true" />
						<span class="hidden sm:inline">Lainnya</span>
						<ChevronDown class="hidden h-3 w-3 text-ink-muted sm:inline" aria-hidden="true" />
					</button>

					{#if moreOpen}
						<div role="menu" class="absolute right-0 z-50 mt-2 w-56 overflow-hidden rounded-xl border border-line bg-surface p-1.5 shadow-[var(--shadow-md)]">
							<button
								type="button"
								role="menuitem"
								disabled={future.length === 0}
								onclick={() => {
									redo();
									moreOpen = false;
								}}
								class="flex min-h-[40px] w-full items-center gap-2.5 rounded-lg px-3 text-left text-xs font-medium text-ink hover:bg-tonal disabled:opacity-40"
							>
								<Redo2 class="h-4 w-4 text-ink-muted" aria-hidden="true" />Ulangi perubahan
							</button>
							<button
								type="button"
								role="menuitem"
								onclick={() => {
									historyOpen = true;
									moreOpen = false;
									void loadVersions(siteId);
								}}
								class="flex min-h-[40px] w-full items-center gap-2.5 rounded-lg px-3 text-left text-xs font-medium text-ink hover:bg-tonal"
							>
								<History class="h-4 w-4 text-ink-muted" aria-hidden="true" />Riwayat versi
							</button>
							<button
								type="button"
								role="menuitem"
								onclick={() => {
									themeStore.toggle();
									moreOpen = false;
								}}
								class="flex min-h-[40px] w-full items-center gap-2.5 rounded-lg px-3 text-left text-xs font-medium text-ink hover:bg-tonal"
							>
								{#if themeStore.resolved === 'dark'}
									<Sun class="h-4 w-4 text-ink-muted" aria-hidden="true" />Mode terang editor
								{:else}
									<Moon class="h-4 w-4 text-ink-muted" aria-hidden="true" />Mode gelap editor
								{/if}
							</button>
							<div class="my-1 border-t border-line"></div>
							{#if site.slug}
								<a
									href="/s/{site.slug}"
									target="_blank"
									rel="noopener noreferrer"
									role="menuitem"
									onclick={() => (moreOpen = false)}
									class="flex min-h-[40px] w-full items-center gap-2.5 rounded-lg px-3 text-left text-xs font-medium text-ink hover:bg-tonal"
								>
									<ExternalLink class="h-4 w-4 text-ink-muted" aria-hidden="true" />Buka website di tab baru
								</a>
							{/if}
							<a
								href="/api/sites/{siteId}/export-html"
								role="menuitem"
								onclick={() => (moreOpen = false)}
								class="flex min-h-[40px] w-full items-center gap-2.5 rounded-lg px-3 text-left text-xs font-medium text-ink hover:bg-tonal"
							>
								<Download class="h-4 w-4 text-ink-muted" aria-hidden="true" />Unduh file HTML
							</a>
						</div>
					{/if}
				</div>

				<button
					type="button"
					onclick={() => {
						if (site?.status === 'published' && site?.slug) toolkitOpen = true;
						else publishOpen = true;
					}}
					class="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg bg-accent px-3.5 text-xs font-semibold text-white hover:bg-accent-hover"
				>
					<Rocket class="h-3.5 w-3.5" aria-hidden="true" />
					<span>{site.status === 'published' ? 'Bagikan & QR' : 'Tayangkan'}</span>
				</button>
			</div>
		</header>

		<!-- Mobile Pane Switcher -->
		<div class="flex shrink-0 gap-1.5 border-b border-line bg-surface p-1.5 lg:hidden">
			<button type="button" onclick={() => (mobilePane = 'editor')} class="min-h-[40px] flex-1 rounded-lg text-xs font-semibold {mobilePane === 'editor' ? 'bg-accent text-white' : 'bg-tonal text-ink-secondary'}">Ubah</button>
			<button type="button" onclick={() => (mobilePane = 'preview')} class="inline-flex min-h-[40px] flex-1 items-center justify-center gap-1.5 rounded-lg text-xs font-semibold {mobilePane === 'preview' ? 'bg-accent text-white' : 'bg-tonal text-ink-secondary'}"><Eye class="h-3.5 w-3.5" aria-hidden="true" />Lihat Hasil</button>
		</div>

		<!-- Split Workspace -->
		<div class="flex min-h-0 flex-1 overflow-hidden">
			<!-- Left Guided Editor Sidebar -->
			<aside class="flex w-full shrink-0 flex-col border-r border-line bg-surface lg:w-[400px] {mobilePane === 'preview' ? 'hidden lg:flex' : 'flex'}">
				<nav aria-label="Menu edit website" class="grid shrink-0 grid-cols-4 gap-1 border-b border-line bg-surface p-1.5">
					{#each [
						{ id: 'info', label: 'Info Usaha', icon: Store },
						{ id: 'produk', label: 'Produk', icon: ShoppingBag },
						{ id: 'tampilan', label: 'Tampilan', icon: Palette },
						{ id: 'ai', label: 'Asisten AI', icon: Sparkles }
					] as tab (tab.id)}
						<button
							type="button"
							onclick={() => switchTab(tab.id as StudioTab)}
							aria-pressed={activeTab === tab.id}
							class="relative flex min-h-[50px] flex-col items-center justify-center gap-1 rounded-xl px-1 text-[11px] font-semibold transition-colors {activeTab === tab.id
								? 'bg-accent-tint text-accent-ink'
								: 'text-ink-muted hover:bg-tonal hover:text-ink'}"
						>
							<tab.icon class="h-4 w-4" aria-hidden="true" />
							<span class="truncate">{tab.label}</span>
							{#if tab.id === 'produk' && unpricedCount > 0}
								<span class="absolute top-1.5 right-2 inline-flex h-4 min-w-[16px] items-center justify-center rounded-full bg-warning px-1 text-[10px] font-bold tabular-nums text-white" aria-label="{unpricedCount} produk belum ada harga">{unpricedCount}</span>
							{/if}
						</button>
					{/each}
				</nav>

				<div bind:this={sidebarScrollEl} class="min-h-0 flex-1 overflow-y-auto p-4">
					{#if activeTab === 'info'}
						<SectionEditor
							{siteId}
							{spec}
							{activeSection}
							{selectTick}
							onselect={(sec) => (activeSection = sec)}
							onjumpproducts={() => switchTab('produk')}
							onmutate={mutate}
						/>
					{:else if activeTab === 'produk'}
						<ProductManager
							{siteId}
							{spec}
							{editingProductId}
							onclearid={() => (editingProductId = null)}
							onmutate={mutate}
						/>
					{:else if activeTab === 'tampilan'}
						<DesignPanel {spec} onmutate={mutate} />
					{:else}
						<AiAssistPanel
							{siteId}
							onreplaced={(nextSpec) => {
								if (spec) past = [...past.slice(-24), clone(spec)];
								spec = clone(nextSpec);
								void loadVersions(siteId);
							}}
						/>
					{/if}
				</div>
			</aside>

			<!-- Right Friendly Live Preview Canvas -->
			<main class="studio-canvas-grid min-h-0 flex-1 overflow-y-auto p-3 sm:p-6 {mobilePane === 'editor' ? 'hidden lg:block' : 'block'}">
				<div class="mx-auto mb-3 hidden max-w-full items-center justify-center lg:flex">
					<p class="rounded-full border border-line bg-surface/90 px-3.5 py-1 text-xs text-ink-secondary shadow-[var(--shadow-xs)]">
						Klik bagian mana saja di website untuk langsung mengubah isinya
					</p>
				</div>

				{#if device === 'mobile'}
					<!-- Minimal Phone Frame -->
					<div class="mx-auto w-full max-w-[390px] overflow-hidden rounded-[32px] border-[6px] border-ink/15 bg-white shadow-[var(--shadow-lg)] dark:border-white/15">
						<div class="flex flex-col items-center gap-1.5 border-b border-black/10 bg-[#f4f4f5] px-4 pt-2.5 pb-2">
							<span class="h-1 w-14 rounded-full bg-black/20" aria-hidden="true"></span>
							<span class="max-w-full truncate rounded-full bg-white px-3 py-0.5 text-[11px] font-medium text-[#525866] shadow-[0_1px_2px_rgba(0,0,0,0.06)]">
								lokaweb.id/s/{site.slug || 'pratinjau'}
							</span>
						</div>
						<div class="max-h-[calc(100dvh-185px)] overflow-y-auto">
							<SiteRenderer
								{spec}
								mode="preview"
								slug={site.slug}
								forcedLang={spec.business.bilingual ? previewLang : 'id'}
								selectedSection={activeSection}
								onselectsection={openSectionFromPreview}
								onselectproduct={(pid) => {
									editingProductId = pid;
									activeTab = 'produk';
									mobilePane = 'editor';
								}}
							/>
						</div>
					</div>
				{:else}
					<!-- Minimal Browser Frame -->
					<div class="mx-auto w-full overflow-hidden rounded-2xl border border-line bg-white shadow-[var(--shadow-md)]">
						<div class="flex h-9 items-center gap-3 border-b border-black/10 bg-[#f4f4f5] px-3.5">
							<div class="flex shrink-0 items-center gap-1.5" aria-hidden="true">
								<span class="h-2.5 w-2.5 rounded-full bg-black/15"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-black/15"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-black/15"></span>
							</div>
							<div class="mx-auto flex max-w-md flex-1 items-center justify-center truncate rounded-md bg-white px-3 py-0.5 text-[11px] font-medium text-[#525866] shadow-[0_1px_2px_rgba(0,0,0,0.05)]">
								lokaweb.id/s/{site.slug || 'pratinjau'}
							</div>
							<div class="w-10 shrink-0" aria-hidden="true"></div>
						</div>
						<SiteRenderer
							{spec}
							mode="preview"
							slug={site.slug}
							forcedLang={spec.business.bilingual ? previewLang : 'id'}
							selectedSection={activeSection}
							onselectsection={openSectionFromPreview}
							onselectproduct={(pid) => {
								editingProductId = pid;
								activeTab = 'produk';
								mobilePane = 'editor';
							}}
						/>
					</div>
				{/if}
			</main>
		</div>
	</div>

	<ModalDialog
		open={historyOpen}
		title="Riwayat Versi"
		subtitle="Pulihkan tampilan sebelumnya jika ingin kembali ke versi lama."
		onclose={() => (historyOpen = false)}
	>
		{#if versions.length === 0}
			<p class="rounded-xl border border-line bg-canvas p-4 text-center text-sm text-ink-muted">Belum ada versi tersimpan.</p>
		{:else}
			<ul class="space-y-2">
				{#each versions as v (v.id)}
					<li class="flex items-center justify-between gap-3 rounded-xl border border-line bg-canvas px-4 py-3 text-sm">
						<div class="min-w-0">
							<p class="truncate font-medium text-ink">{v.label}</p>
							<p class="mt-0.5 text-xs text-ink-muted">{new Date(v.createdAt).toLocaleString('id-ID')}</p>
						</div>
						<button type="button" onclick={() => restoreVersion(v.id)} class="inline-flex min-h-[38px] shrink-0 items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink hover:bg-tonal">
							<RotateCcw class="h-3.5 w-3.5" aria-hidden="true" />Pulihkan
						</button>
					</li>
				{/each}
			</ul>
		{/if}
		{#snippet footer()}
			<button type="button" onclick={() => (historyOpen = false)} class="min-h-[42px] rounded-xl border border-control px-4 text-sm font-medium text-ink">Tutup</button>
		{/snippet}
	</ModalDialog>

	<PublishModals
		{publishOpen}
		{toolkitOpen}
		{siteId}
		slug={site.slug}
		{spec}
		onclosepublish={() => (publishOpen = false)}
		onclosetoolkit={() => (toolkitOpen = false)}
		onjumpproducts={() => (activeTab = 'produk')}
		onpublished={(newSlug, updatedSpec) => {
			if (site) {
				site = { ...site, slug: newSlug, status: 'published', spec: updatedSpec };
			}
			spec = clone(updatedSpec);
			publishOpen = false;
			toolkitOpen = true;
			toastStore.show('Website berhasil ditayangkan!', 'success');
		}}
	/>
{/if}
