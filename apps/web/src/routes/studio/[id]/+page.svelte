<script lang="ts">
	import { page } from '$app/state';
	import {
		ArrowLeft,
		CheckCircle2,
		ExternalLink,
		Eye,
		Layers,
		Loader2,
		Monitor,
		Moon,
		Package,
		Palette,
		Redo2,
		Rocket,
		Smartphone,
		Sparkles,
		Sun,
		Tablet,
		Undo2
	} from 'lucide-svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import SectionEditor from '$lib/components/studio/SectionEditor.svelte';
	import ProductManager from '$lib/components/studio/ProductManager.svelte';
	import DesignPanel from '$lib/components/studio/DesignPanel.svelte';
	import AiAssistPanel from '$lib/components/studio/AiAssistPanel.svelte';
	import PublishModals from '$lib/components/studio/PublishModals.svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import { toastStore } from '$lib/stores/toast.svelte';
	import type { SectionType, SiteRecord, SiteSpec, VersionRecord } from '$lib/types/site';

	type StudioTab = 'bagian' | 'produk' | 'desain' | 'bantuan';
	type DeviceMode = 'desktop' | 'tablet' | 'mobile';

	const clone = <T>(v: T): T => JSON.parse(JSON.stringify($state.snapshot(v)));

	let siteId = $derived(page.params.id ?? '');
	let site = $state<SiteRecord | null>(null);
	let spec = $state<SiteSpec | null>(null);
	let versions = $state<VersionRecord[]>([]);
	let loading = $state(true);
	let loadError = $state('');

	let activeTab = $state<StudioTab>('bagian');
	let activeSection = $state<SectionType | null>('hero');
	let editingProductId = $state<string | null>(null);
	let device = $state<DeviceMode>('desktop');
	let previewLang = $state<'id' | 'en'>('id');
	let mobilePane = $state<'editor' | 'preview'>('editor');

	let saveState = $state<'saved' | 'saving' | 'error'>('saved');
	let publishOpen = $state(false);
	let toolkitOpen = $state(false);

	let past = $state<SiteSpec[]>([]);
	let future = $state<SiteSpec[]>([]);
	let saveTimer: ReturnType<typeof setTimeout> | null = null;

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
		toastStore.show('Versi sebelumnya berhasil dipulihkan.', 'success');
	}

	let previewWidthClass = $derived(
		device === 'mobile' ? 'max-w-[390px]' : device === 'tablet' ? 'max-w-[768px]' : 'max-w-full'
	);
</script>

<svelte:head>
	<title>{spec ? `Studio: ${spec.business.name}` : 'Studio Website'} - LokaWeb</title>
</svelte:head>

{#if loading}
	<div class="flex min-h-screen flex-col items-center justify-center gap-3 bg-canvas text-ink">
		<Loader2 class="h-7 w-7 animate-spin text-accent-ink" aria-hidden="true" />
		<p class="text-sm text-ink-secondary">Membuka studio website...</p>
	</div>
{:else if loadError || !site || !spec}
	<div class="flex min-h-screen flex-col items-center justify-center gap-4 bg-canvas px-4 text-center text-ink">
		<h1 class="text-2xl font-semibold">Studio tidak dapat dibuka</h1>
		<p class="max-w-md text-sm text-ink-secondary">{loadError || 'Website tidak ditemukan.'}</p>
		<div class="flex flex-wrap justify-center gap-3">
			<a href="/dashboard" class="inline-flex min-h-[44px] items-center rounded-xl border border-control px-4 text-sm font-medium text-ink">Ke Dasbor</a>
			<a href="/mulai" class="inline-flex min-h-[44px] items-center rounded-xl bg-accent px-5 text-sm font-semibold text-white">Buat Website Baru</a>
		</div>
	</div>
{:else}
	<div class="flex h-dvh flex-col overflow-hidden bg-canvas text-ink">
		<!-- Sticky 56px Studio Top Bar -->
		<header class="flex h-14 shrink-0 items-center justify-between gap-2 border-b border-line bg-surface px-3 sm:px-4">
			<div class="flex min-w-0 items-center gap-2">
				<a
					href="/dashboard"
					aria-label="Kembali ke dasbor"
					class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-line text-ink hover:bg-tonal"
				>
					<ArrowLeft class="h-4 w-4" aria-hidden="true" />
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
					class="min-w-0 max-w-[180px] truncate rounded-lg border border-transparent bg-transparent px-2 py-1 text-sm font-semibold text-ink hover:border-line focus:border-accent sm:max-w-[240px]"
				/>
				<span class="hidden shrink-0 rounded-full px-2.5 py-0.5 text-[11px] font-semibold sm:inline-flex {site.status === 'published' ? 'bg-success-bg text-success' : 'bg-tonal text-ink-secondary'}">
					{site.status === 'published' ? 'Tayang' : 'Draf'}
				</span>
				<span class="hidden text-xs text-ink-muted lg:inline-flex lg:items-center lg:gap-1">
					{#if saveState === 'saving'}
						Menyimpan...
					{:else if saveState === 'error'}
						Gagal simpan
					{:else}
						<CheckCircle2 class="h-3.5 w-3.5 text-success" aria-hidden="true" />Tersimpan
					{/if}
				</span>
			</div>

			<!-- Viewport + Language Controls -->
			<div class="hidden items-center gap-2 md:flex">
				<div class="inline-flex rounded-lg border border-line bg-tonal p-0.5">
					<button type="button" onclick={undo} disabled={past.length === 0} aria-label="Urungkan" class="inline-flex h-8 w-8 items-center justify-center rounded-md text-ink hover:bg-surface disabled:opacity-35"><Undo2 class="h-3.5 w-3.5" aria-hidden="true" /></button>
					<button type="button" onclick={redo} disabled={future.length === 0} aria-label="Ulangi" class="inline-flex h-8 w-8 items-center justify-center rounded-md text-ink hover:bg-surface disabled:opacity-35"><Redo2 class="h-3.5 w-3.5" aria-hidden="true" /></button>
				</div>

				<div class="inline-flex rounded-lg border border-line bg-tonal p-0.5">
					<button type="button" onclick={() => (device = 'desktop')} aria-label="Tampilan desktop" aria-pressed={device === 'desktop'} class="inline-flex h-8 w-8 items-center justify-center rounded-md {device === 'desktop' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}"><Monitor class="h-3.5 w-3.5" aria-hidden="true" /></button>
					<button type="button" onclick={() => (device = 'tablet')} aria-label="Tampilan tablet" aria-pressed={device === 'tablet'} class="inline-flex h-8 w-8 items-center justify-center rounded-md {device === 'tablet' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}"><Tablet class="h-3.5 w-3.5" aria-hidden="true" /></button>
					<button type="button" onclick={() => (device = 'mobile')} aria-label="Tampilan ponsel" aria-pressed={device === 'mobile'} class="inline-flex h-8 w-8 items-center justify-center rounded-md {device === 'mobile' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}"><Smartphone class="h-3.5 w-3.5" aria-hidden="true" /></button>
				</div>

				{#if spec.business.bilingual}
					<div class="inline-flex rounded-lg border border-line bg-tonal p-0.5 text-xs font-semibold">
						<button type="button" onclick={() => (previewLang = 'id')} class="h-8 rounded-md px-2.5 {previewLang === 'id' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}">ID</button>
						<button type="button" onclick={() => (previewLang = 'en')} class="h-8 rounded-md px-2.5 {previewLang === 'en' ? 'bg-surface text-ink shadow-[var(--shadow-xs)]' : 'text-ink-muted'}">EN</button>
					</div>
				{/if}
			</div>

			<div class="flex shrink-0 items-center gap-2">
				<button
					type="button"
					onclick={() => themeStore.toggle()}
					aria-label={themeStore.resolved === 'dark' ? 'Aktifkan mode terang' : 'Aktifkan mode gelap'}
					class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line bg-tonal text-ink hover:border-control"
				>
					{#if themeStore.resolved === 'dark'}<Sun class="h-4 w-4" aria-hidden="true" />{:else}<Moon class="h-4 w-4" aria-hidden="true" />{/if}
				</button>

				{#if site.slug}
					<a
						href="/s/{site.slug}"
						target="_blank"
						rel="noopener noreferrer"
						class="hidden min-h-[36px] items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-medium text-ink hover:bg-tonal sm:inline-flex"
					>
						<ExternalLink class="h-3.5 w-3.5" aria-hidden="true" />Lihat
					</a>
				{/if}

				<button
					type="button"
					onclick={() => {
						if (site?.status === 'published' && site?.slug) toolkitOpen = true;
						else publishOpen = true;
					}}
					class="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg bg-accent px-3.5 text-xs font-semibold text-white hover:bg-accent-hover"
				>
					<Rocket class="h-3.5 w-3.5" aria-hidden="true" />
					{site.status === 'published' ? 'Bagikan' : 'Tayangkan'}
				</button>
			</div>
		</header>

		<!-- Mobile Pane Switcher -->
		<div class="flex shrink-0 border-b border-line bg-surface p-1.5 lg:hidden">
			<button type="button" onclick={() => (mobilePane = 'editor')} class="min-h-[38px] flex-1 rounded-lg text-xs font-semibold {mobilePane === 'editor' ? 'bg-accent text-white' : 'text-ink-secondary'}">Ubah Konten</button>
			<button type="button" onclick={() => (mobilePane = 'preview')} class="inline-flex min-h-[38px] flex-1 items-center justify-center gap-1.5 rounded-lg text-xs font-semibold {mobilePane === 'preview' ? 'bg-accent text-white' : 'text-ink-secondary'}"><Eye class="h-3.5 w-3.5" aria-hidden="true" />Pratinjau</button>
		</div>

		<!-- Split Workspace -->
		<div class="flex min-h-0 flex-1 overflow-hidden">
			<!-- Left Editor Sidebar -->
			<aside class="flex w-full shrink-0 flex-col border-r border-line bg-surface lg:w-[370px] {mobilePane === 'preview' ? 'hidden lg:flex' : 'flex'}">
				<nav aria-label="Panel editor studio" class="grid shrink-0 grid-cols-4 border-b border-line bg-surface p-1.5 gap-1">
					{#each [
						{ id: 'bagian', label: 'Bagian', icon: Layers },
						{ id: 'produk', label: 'Produk', icon: Package },
						{ id: 'desain', label: 'Desain', icon: Palette },
						{ id: 'bantuan', label: 'Bantuan', icon: Sparkles }
					] as tab (tab.id)}
						<button
							type="button"
							onclick={() => (activeTab = tab.id as StudioTab)}
							aria-pressed={activeTab === tab.id}
							class="flex min-h-[48px] flex-col items-center justify-center gap-0.5 rounded-xl text-[11px] font-semibold transition-colors {activeTab === tab.id
								? 'bg-accent-tint text-accent-ink'
								: 'text-ink-muted hover:bg-tonal hover:text-ink'}"
						>
							<tab.icon class="h-4 w-4" aria-hidden="true" />
							<span>{tab.label}</span>
						</button>
					{/each}
				</nav>

				<div class="min-h-0 flex-1 overflow-y-auto p-4">
					{#if activeTab === 'bagian'}
						<SectionEditor
							{siteId}
							{spec}
							{activeSection}
							onselect={(sec) => (activeSection = sec)}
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
					{:else if activeTab === 'desain'}
						<DesignPanel {spec} onmutate={mutate} />
					{:else}
						<AiAssistPanel
							{siteId}
							{versions}
							onreplaced={(nextSpec) => {
								if (spec) past = [...past.slice(-24), clone(spec)];
								spec = clone(nextSpec);
								void loadVersions(siteId);
							}}
							onrestore={restoreVersion}
						/>
					{/if}
				</div>
			</aside>

			<!-- Right Live Preview Canvas -->
			<main class="studio-canvas-grid min-h-0 flex-1 overflow-y-auto p-3 sm:p-6 {mobilePane === 'editor' ? 'hidden lg:block' : 'block'}">
				<div class="mx-auto w-full overflow-hidden rounded-2xl border border-line bg-white shadow-[var(--shadow-md)] transition-all duration-200 {previewWidthClass}">
					<SiteRenderer
						{spec}
						mode="preview"
						slug={site.slug}
						forcedLang={spec.business.bilingual ? previewLang : 'id'}
						selectedSection={activeSection}
						onselectsection={(sec) => {
							activeSection = sec;
							activeTab = sec === 'catalog' ? 'produk' : 'bagian';
							mobilePane = 'editor';
						}}
						onselectproduct={(pid) => {
							editingProductId = pid;
							activeTab = 'produk';
							mobilePane = 'editor';
						}}
					/>
				</div>
			</main>
		</div>
	</div>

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
