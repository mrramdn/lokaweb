<script lang="ts">
	import { page } from '$app/state';
	import {
		ArrowLeft,
		CheckCircle2,
		ChevronDown,
		Download,
		ExternalLink,
		History,
		Loader2,
		Monitor,
		Moon,
		MoreHorizontal,
		PanelLeft,
		PanelLeftClose,
		Plus,
		Redo2,
		RotateCcw,
		Smartphone,
		Sun,
		Undo2,
		X
	} from 'lucide-svelte';
	import LokaIcon from '$lib/components/ui/LokaIcon.svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import SectionEditor from '$lib/components/studio/SectionEditor.svelte';
	import SectionEditModal from '$lib/components/studio/SectionEditModal.svelte';
	import SectionManagerModal from '$lib/components/studio/SectionManagerModal.svelte';
	import ProductListContent from '$lib/components/studio/ProductListContent.svelte';
	import ProductManager from '$lib/components/studio/ProductManager.svelte';
	import DesignPanel from '$lib/components/studio/DesignPanel.svelte';
	import AiAssistPanel from '$lib/components/studio/AiAssistPanel.svelte';
	import PublishModals from '$lib/components/studio/PublishModals.svelte';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import { toastStore } from '$lib/stores/toast.svelte';
	import type { SectionType, SiteProduct, SiteRecord, SiteSpec, VersionRecord } from '$lib/types/site';
	import { SITE_HOST } from '$lib/utils/siteHost';

	type DeviceMode = 'desktop' | 'mobile';
	type FloatingPanel = 'tampilan' | 'ai' | null;
	type SidebarTab = 'info' | 'produk' | 'tampilan' | 'ai';
	type ProductModalState = {
		open: boolean;
		mode: 'list' | 'add' | 'edit';
		productId: string | null;
	};

	const clone = <T>(v: T): T => JSON.parse(JSON.stringify($state.snapshot(v)));

	let siteId = $derived(page.params.id ?? '');
	let site = $state<SiteRecord | null>(null);
	let spec = $state<SiteSpec | null>(null);
	let versions = $state<VersionRecord[]>([]);
	let loading = $state(true);
	let loadError = $state('');

	// Optional sidebar: always minimized by default (Kanvas mode)
	let sidebarOpen = $state(false);
	let sidebarTab = $state<SidebarTab>('info');
	let activeSection = $state<SectionType | null>('hero');
	let selectTick = $state(0);
	let sidebarScrollEl = $state<HTMLDivElement | null>(null);
	let sidebarDeleteProduct = $state<SiteProduct | null>(null);

	let editingSection = $state<SectionType | null>(null);
	let focusFieldId = $state<string | null>(null);
	let sectionManagerOpen = $state(false);
	let productModal = $state<ProductModalState>({ open: false, mode: 'list', productId: null });
	let floatingPanel = $state<FloatingPanel>(null);

	let device = $state<DeviceMode>('desktop');
	let previewLang = $state<'id' | 'en'>('id');

	let saveState = $state<'saved' | 'saving' | 'error'>('saved');
	let publishOpen = $state(false);
	let toolkitOpen = $state(false);
	let moreOpen = $state(false);
	let historyOpen = $state(false);
	let moreWrapEl = $state<HTMLDivElement | null>(null);

	let past = $state<SiteSpec[]>([]);
	let future = $state<SiteSpec[]>([]);
	let saveTimer: ReturnType<typeof setTimeout> | null = null;

	let unpricedCount = $derived(
		spec && spec.business.mode !== 'export_b2b'
			? spec.products.filter((p) => !p.hidden && p.price <= 0).length
			: 0
	);

	let readinessItems = $derived.by(() => {
		if (!spec) return [];
		const hasHero = Boolean(spec.hero.headline.trim() && spec.hero.imageUrl);
		const hasPricedProduct =
			spec.business.mode === 'export_b2b'
				? spec.products.some((p) => !p.hidden)
				: spec.products.some((p) => !p.hidden && p.price > 0);
		const hasWa = Boolean(spec.business.whatsapp.trim());
		const hasCity = Boolean(spec.business.location.city.trim());
		return [
			{ id: 'hero', label: 'Judul & Foto', done: hasHero },
			{
				id: 'product',
				label: spec.business.mode === 'export_b2b' ? 'Produk Katalog' : 'Harga Produk',
				done: hasPricedProduct
			},
			{ id: 'wa', label: 'Nomor WhatsApp', done: hasWa },
			{ id: 'city', label: 'Kota Usaha', done: hasCity }
		];
	});

	let doneCount = $derived(readinessItems.filter((i) => i.done).length);
	let missingItems = $derived(readinessItems.filter((i) => !i.done));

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

	$effect(() => {
		if (!floatingPanel) return;
		function onKeyDown(e: KeyboardEvent) {
			if (e.key === 'Escape') floatingPanel = null;
		}
		document.addEventListener('keydown', onKeyDown);
		return () => document.removeEventListener('keydown', onKeyDown);
	});

	$effect(() => {
		if (!sidebarOpen) return;
		function onKeyDown(e: KeyboardEvent) {
			if (e.key === 'Escape' && window.innerWidth < 1024 && !productModal.open && !sidebarDeleteProduct && !historyOpen && !publishOpen && !toolkitOpen) {
				sidebarOpen = false;
			}
		}
		document.addEventListener('keydown', onKeyDown);
		return () => document.removeEventListener('keydown', onKeyDown);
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

	function commitSectionModal(nextSpec: SiteSpec, label: string) {
		if (!spec) return;
		past = [...past.slice(-24), clone(spec)];
		future = [];
		const snapshot = clone(nextSpec);
		spec = snapshot;
		if (saveTimer) clearTimeout(saveTimer);
		void persist(snapshot, true, label);
		toastStore.show('Perubahan disimpan.', 'success');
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

	function setSidebarMode(open: boolean) {
		sidebarOpen = open;
		if (open) {
			floatingPanel = null;
			editingSection = null;
			focusFieldId = null;
		}
	}

	function switchSidebarTab(tab: SidebarTab) {
		sidebarTab = tab;
		if (sidebarScrollEl) sidebarScrollEl.scrollTop = 0;
	}

	function toggleProductHidden(prod: SiteProduct) {
		mutate(
			(d) => {
				const i = d.products.findIndex((p) => p.id === prod.id);
				if (i >= 0) d.products[i].hidden = !d.products[i].hidden;
			},
			prod.hidden ? `Produk "${prod.name}" ditampilkan` : `Produk "${prod.name}" disembunyikan`
		);
	}

	function openSectionModal(sec: SectionType, focusId: string | null = null) {
		floatingPanel = null;
		sectionManagerOpen = false;
		if (sec === 'catalog') {
			openProductModal('list');
			return;
		}
		focusFieldId = focusId;
		editingSection = sec;
	}

	function openProductModal(mode: 'list' | 'add' | 'edit', productId: string | null = null) {
		floatingPanel = null;
		sectionManagerOpen = false;
		editingSection = null;
		productModal = { open: true, mode, productId };
	}

	function handlePreviewSectionSelect(sec: SectionType) {
		if (sidebarOpen) {
			activeSection = sec;
			selectTick += 1;
			switchSidebarTab(sec === 'catalog' ? 'produk' : 'info');
			return;
		}
		openSectionModal(sec);
	}

	function jumpToMissing(id: string) {
		if (id === 'hero') openSectionModal('hero', 'input-headline');
		else if (id === 'product') openProductModal('list');
		else if (id === 'wa') openSectionModal('contact', 'input-wa');
		else if (id === 'city') openSectionModal('contact', 'input-city');
	}

	function moveVisibleSection(type: SectionType, delta: -1 | 1) {
		if (!spec) return;
		const visibleTypes = spec.sections.filter((s) => s.visible).map((s) => s.type);
		const visPos = visibleTypes.indexOf(type);
		const targetVisPos = visPos + delta;
		if (visPos < 0 || targetVisPos < 0 || targetVisPos >= visibleTypes.length) return;
		const swapType = visibleTypes[targetVisPos];
		mutate(
			(d) => {
				const fromIdx = d.sections.findIndex((s) => s.type === type);
				const toIdx = d.sections.findIndex((s) => s.type === swapType);
				if (fromIdx < 0 || toIdx < 0) return;
				const next = [...d.sections];
				const [moved] = next.splice(fromIdx, 1);
				next.splice(toIdx, 0, moved);
				d.sections = next;
			},
			'Urutan bagian diubah',
			true
		);
	}

	function hideSection(type: SectionType) {
		mutate(
			(d) => {
				const target = d.sections.find((s) => s.type === type);
				if (target) target.visible = false;
			},
			'Bagian disembunyikan',
			true
		);
		toastStore.show('Bagian disembunyikan. Tekan Urungkan jika ingin mengembalikan.', 'success');
	}

	function toggleFloating(panel: Exclude<FloatingPanel, null>) {
		floatingPanel = floatingPanel === panel ? null : panel;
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
			<!-- Left: Back + Mobile Sidebar Toggle + Business Name + Status -->
			<div class="flex min-w-0 items-center gap-1.5 sm:gap-2">
				<a
					href="/dashboard"
					aria-label="Kembali ke dasbor"
					class="inline-flex h-9 shrink-0 items-center gap-1.5 rounded-lg border border-line px-2.5 text-xs font-medium text-ink hover:bg-tonal"
				>
					<ArrowLeft class="h-4 w-4" aria-hidden="true" />
					<span class="hidden lg:inline">Dasbor</span>
				</a>

				<button
					type="button"
					onclick={() => setSidebarMode(!sidebarOpen)}
					aria-pressed={sidebarOpen}
					aria-label={sidebarOpen ? 'Tutup sidebar' : 'Buka sidebar'}
					title={sidebarOpen ? 'Tutup sidebar' : 'Buka sidebar'}
					class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border transition-colors lg:hidden {sidebarOpen
						? 'border-accent bg-accent-tint text-accent-ink'
						: 'border-line bg-tonal text-ink hover:border-control'}"
				>
					{#if sidebarOpen}
						<PanelLeftClose class="h-4 w-4" aria-hidden="true" />
					{:else}
						<PanelLeft class="h-4 w-4" aria-hidden="true" />
					{/if}
				</button>

				<input
					id="studio-site-name"
					name="siteName"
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
					class="min-w-0 max-w-[110px] truncate rounded-lg border border-transparent bg-transparent px-1.5 py-1 text-sm font-semibold text-ink hover:border-line focus:border-accent sm:max-w-[140px] sm:px-2 md:max-w-[130px] lg:max-w-[160px] xl:max-w-[220px]"
				/>
				<span class="hidden shrink-0 rounded-full px-2.5 py-0.5 text-[11px] font-semibold lg:inline-flex {site.status === 'published' ? 'bg-success-bg text-success' : 'bg-tonal text-ink-secondary'}">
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

			<!-- Center: Mode Switcher (Kanvas | Sidebar) + Komputer / HP Switcher -->
			<div class="hidden items-center gap-2 md:flex">
				<div class="hidden rounded-xl border border-line bg-tonal p-0.5 lg:inline-flex" role="group" aria-label="Mode tampilan editor">
					<button
						type="button"
						onclick={() => setSidebarMode(false)}
						aria-pressed={!sidebarOpen}
						class="inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-xs font-semibold transition-colors {!sidebarOpen ? 'bg-surface text-ink shadow-[var(--shadow-xs)] ring-1 ring-control/30 dark:bg-elevated dark:text-white' : 'text-ink-muted hover:text-ink'}"
					>
						<LokaIcon name="canvas" class="h-3.5 w-3.5" />Kanvas
					</button>
					<button
						type="button"
						onclick={() => setSidebarMode(true)}
						aria-pressed={sidebarOpen}
						class="inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-xs font-semibold transition-colors {sidebarOpen ? 'bg-surface text-ink shadow-[var(--shadow-xs)] ring-1 ring-control/30 dark:bg-elevated dark:text-white' : 'text-ink-muted hover:text-ink'}"
					>
						<PanelLeft class="h-3.5 w-3.5" aria-hidden="true" />Sidebar
					</button>
				</div>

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
						<span class="hidden lg:inline">Lainnya</span>
						<ChevronDown class="hidden h-3 w-3 text-ink-muted lg:inline" aria-hidden="true" />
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
									floatingPanel = null;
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
						floatingPanel = null;
						if (site?.status === 'published' && site?.slug) toolkitOpen = true;
						else publishOpen = true;
					}}
					class="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg bg-accent px-3 text-xs font-semibold text-white hover:bg-accent-hover sm:px-3.5"
				>
					<LokaIcon name="rocket" class="h-3.5 w-3.5" />
					<span>{site.status === 'published' ? 'Bagikan & QR' : 'Tayangkan'}</span>
				</button>
			</div>
		</header>

		<!-- Workspace: Optional Collapsible Sidebar + Live Click-to-Edit Canvas -->
		<div class="relative flex min-h-0 flex-1 overflow-hidden">
			{#if sidebarOpen}
				<!-- Mobile/Tablet Slide-over Backdrop -->
				<button
					type="button"
					aria-label="Tutup panel sidebar"
					onclick={() => setSidebarMode(false)}
					class="fixed inset-0 z-30 bg-black/45 backdrop-blur-[2px] lg:hidden"
				></button>

				<!-- Optional Left Editor Sidebar (Hidden by Default) -->
				<aside
					aria-label="Panel editor sidebar"
					class="fixed inset-y-0 left-0 z-40 flex h-dvh w-[min(360px,88vw)] shrink-0 flex-col border-r border-line bg-surface shadow-[var(--shadow-lg)] lg:static lg:z-auto lg:h-full lg:w-[380px] lg:shadow-none"
				>
					<div class="flex h-11 shrink-0 items-center justify-between border-b border-line px-3.5">
						<span class="text-xs font-semibold text-ink">Panel Editor</span>
						<button
							type="button"
							onclick={() => setSidebarMode(false)}
							class="inline-flex min-h-[30px] items-center gap-1.5 rounded-lg px-2 text-[11px] font-medium text-ink-secondary hover:bg-tonal hover:text-ink"
						>
							<PanelLeftClose class="h-3.5 w-3.5" aria-hidden="true" />Sembunyikan
						</button>
					</div>

					<nav aria-label="Menu edit website" class="grid shrink-0 grid-cols-4 gap-1 border-b border-line bg-surface p-1.5">
						{#each [
							{ id: 'info', label: 'Info Usaha', icon: 'storefront' as const },
							{ id: 'produk', label: 'Produk', icon: 'catalog' as const },
							{ id: 'tampilan', label: 'Tampilan', icon: 'palette' as const },
							{ id: 'ai', label: 'Asisten AI', icon: 'spark' as const }
						] as tab (tab.id)}
							<button
								type="button"
								onclick={() => switchSidebarTab(tab.id as SidebarTab)}
								aria-pressed={sidebarTab === tab.id}
								class="relative flex min-h-[50px] flex-col items-center justify-center gap-1 rounded-xl px-1 text-[11px] font-semibold transition-colors {sidebarTab === tab.id
									? 'bg-accent-tint text-accent-ink'
									: 'text-ink-muted hover:bg-tonal hover:text-ink'}"
							>
								<LokaIcon name={tab.icon} class="h-4 w-4" />
								<span class="truncate">{tab.label}</span>
								{#if tab.id === 'produk' && unpricedCount > 0}
									<span class="absolute top-1.5 right-2 inline-flex h-4 min-w-[16px] items-center justify-center rounded-full bg-warning px-1 text-[10px] font-bold tabular-nums text-white" aria-label="{unpricedCount} produk belum ada harga">{unpricedCount}</span>
								{/if}
							</button>
						{/each}
					</nav>

					<div bind:this={sidebarScrollEl} class="min-h-0 flex-1 overflow-y-auto p-4 [-webkit-overflow-scrolling:touch]">
						{#if sidebarTab === 'info'}
							<SectionEditor
								{siteId}
								{spec}
								{activeSection}
								{selectTick}
								onselect={(sec) => (activeSection = sec)}
								onjumpproducts={() => switchSidebarTab('produk')}
								onmutate={mutate}
							/>
						{:else if sidebarTab === 'produk'}
							<ProductListContent
								{spec}
								onadd={() => openProductModal('add')}
								onedit={(prod) => openProductModal('edit', prod.id)}
								ontogglehidden={toggleProductHidden}
								ondelete={(prod) => (sidebarDeleteProduct = prod)}
							/>
						{:else if sidebarTab === 'tampilan'}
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
			{/if}

			<!-- Live Click-to-Edit Canvas -->
			<main class="studio-canvas-grid relative min-h-0 flex-1 overflow-y-auto px-3 pt-3 sm:px-6 sm:pt-5 {sidebarOpen ? 'pb-12' : 'pb-[calc(7rem+env(safe-area-inset-bottom))]'}">
				{#if !sidebarOpen}
					<!-- Slim Readiness Bar or Friendly Hint (Hidden when Sidebar already shows Checklist) -->
					<div class="mx-auto mb-3.5 flex max-w-[1160px] flex-wrap items-center justify-center gap-2">
						{#if doneCount < 4}
							<div class="flex w-full flex-wrap items-center justify-between gap-2 rounded-2xl border border-accent/25 bg-accent-tint/70 px-3.5 py-2.5 text-xs shadow-[var(--shadow-xs)]">
								<span class="font-semibold text-ink">
									Siap tayang <span class="tabular-nums text-accent-ink">{doneCount}/4</span>
								</span>
								<div class="flex flex-wrap items-center gap-1.5">
									{#each missingItems as item (item.id)}
										<button
											type="button"
											onclick={() => jumpToMissing(item.id)}
											class="inline-flex min-h-[30px] items-center gap-1 rounded-full border border-accent/35 bg-surface px-3 text-[11px] font-semibold text-accent-ink hover:bg-accent hover:text-white"
										>
											<Plus class="h-3 w-3" aria-hidden="true" />{item.label}
										</button>
									{/each}
								</div>
							</div>
						{:else}
							<p class="rounded-full border border-line bg-surface/95 px-4 py-1.5 text-center text-xs text-ink-secondary shadow-[var(--shadow-xs)]">
								Klik bagian atau produk mana saja di website untuk langsung mengubah isinya
							</p>
						{/if}
					</div>
				{/if}

				{#if device === 'mobile'}
					<!-- Minimal Phone Frame -->
					<div class="mx-auto w-full max-w-[390px] overflow-clip rounded-[32px] border-[6px] border-ink/15 bg-white shadow-[var(--shadow-lg)] dark:border-white/15">
						<div class="flex flex-col items-center gap-1.5 border-b border-black/10 bg-[#f4f4f5] px-4 pt-2.5 pb-2">
							<span class="h-1 w-14 rounded-full bg-black/20" aria-hidden="true"></span>
							<span class="max-w-full truncate rounded-full bg-white px-3 py-0.5 text-[11px] font-medium text-[#525866] shadow-[0_1px_2px_rgba(0,0,0,0.06)]">
								{SITE_HOST}/s/{site.slug || 'pratinjau'}
							</span>
						</div>
						<SiteRenderer
							{spec}
							mode="preview"
							slug={site.slug}
							forcedLang={spec.business.bilingual ? previewLang : 'id'}
							selectedSection={sidebarOpen ? activeSection : editingSection}
							onselectsection={handlePreviewSectionSelect}
							onselectproduct={(pid) => openProductModal('edit', pid)}
							onaddproduct={() => openProductModal('add')}
							onmovesection={moveVisibleSection}
							onhidesection={hideSection}
						/>
					</div>
				{:else}
					<!-- Full-Width Centered Browser Frame -->
					<div class="mx-auto w-full max-w-[1160px] overflow-clip rounded-2xl border border-line bg-white shadow-[var(--shadow-md)]">
						<div class="hidden h-9 items-center gap-3 border-b border-black/10 bg-[#f4f4f5] px-3.5 sm:flex">
							<div class="flex shrink-0 items-center gap-1.5" aria-hidden="true">
								<span class="h-2.5 w-2.5 rounded-full bg-black/15"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-black/15"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-black/15"></span>
							</div>
							<div class="mx-auto flex max-w-md flex-1 items-center justify-center truncate rounded-md bg-white px-3 py-0.5 text-[11px] font-medium text-[#525866] shadow-[0_1px_2px_rgba(0,0,0,0.05)]">
								{SITE_HOST}/s/{site.slug || 'pratinjau'}
							</div>
							<div class="w-10 shrink-0" aria-hidden="true"></div>
						</div>
						<SiteRenderer
							{spec}
							mode="preview"
							slug={site.slug}
							forcedLang={spec.business.bilingual ? previewLang : 'id'}
							selectedSection={sidebarOpen ? activeSection : editingSection}
							onselectsection={handlePreviewSectionSelect}
							onselectproduct={(pid) => openProductModal('edit', pid)}
							onaddproduct={() => openProductModal('add')}
							onmovesection={moveVisibleSection}
							onhidesection={hideSection}
						/>
					</div>
				{/if}

				<!-- Friendly Footer Trigger to Add/Manage Sections -->
				<div class="mx-auto mt-6 flex max-w-[1160px] justify-center">
					<button
						type="button"
						onclick={() => {
							floatingPanel = null;
							sectionManagerOpen = true;
						}}
						class="inline-flex min-h-[44px] items-center gap-2 rounded-full border border-dashed border-control bg-surface/95 px-5 text-xs font-semibold text-ink shadow-[var(--shadow-xs)] hover:border-accent hover:text-accent-ink"
					>
						<Plus class="h-4 w-4" aria-hidden="true" />Tambah atau Atur Bagian Halaman
					</button>
				</div>
			</main>
		</div>
	</div>

	{#if !sidebarOpen}
		<!-- Non-Blocking Floating Popover for Live Tampilan & Asisten AI (Kanvas Mode Only) -->
		{#if floatingPanel}
			<section
				aria-label={floatingPanel === 'tampilan' ? 'Pengaturan tampilan website' : 'Asisten AI'}
				class="fixed right-3 bottom-[calc(82px+env(safe-area-inset-bottom))] left-3 z-30 mx-auto w-auto max-w-[400px] overflow-hidden rounded-2xl border border-line bg-surface shadow-[var(--shadow-lg)] sm:right-6 sm:left-auto sm:mx-0 sm:w-[376px]"
			>
				<!-- Pure block scroll container avoids iOS Safari flex-1 height collapse -->
				<div class="max-h-[min(66dvh,560px)] overflow-y-auto overscroll-contain [-webkit-overflow-scrolling:touch]">
					<header class="sticky top-0 z-10 flex items-center justify-between gap-2 border-b border-line bg-surface px-4 py-3">
						<div class="flex items-center gap-2">
							{#if floatingPanel === 'tampilan'}
								<LokaIcon name="palette" class="h-4 w-4 text-accent-ink" />
								<h2 class="text-sm font-semibold text-ink">Tampilan Website</h2>
							{:else}
								<LokaIcon name="spark" class="h-4 w-4 text-accent-ink" />
								<h2 class="text-sm font-semibold text-ink">Asisten AI</h2>
							{/if}
						</div>
						<button
							type="button"
							onclick={() => (floatingPanel = null)}
							aria-label="Tutup panel"
							class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-secondary hover:bg-tonal hover:text-ink"
						>
							<X class="h-4 w-4" aria-hidden="true" />
						</button>
					</header>
					<div class="p-4">
						{#if floatingPanel === 'tampilan'}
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
				</div>
			</section>
		{/if}

		<!-- Floating Bottom Action Dock (Kanvas Mode Only) -->
		<nav
			aria-label="Alat cepat edit website"
			class="fixed bottom-[max(0.875rem,env(safe-area-inset-bottom))] left-1/2 z-30 w-[calc(100vw-24px)] max-w-[440px] -translate-x-1/2 rounded-2xl border border-line bg-surface/95 p-1.5 shadow-[var(--shadow-lg)] backdrop-blur-md"
		>
			<div class="grid grid-cols-4 gap-1">
				<button
					type="button"
					onclick={() => openProductModal('list')}
					class="relative flex min-h-[50px] flex-col items-center justify-center gap-1 rounded-xl px-1 text-[11px] font-semibold text-ink-secondary transition-colors hover:bg-tonal hover:text-ink"
				>
					<LokaIcon name="catalog" class="h-4 w-4" />
					<span class="truncate">Produk</span>
					{#if unpricedCount > 0}
						<span
							class="absolute top-1 right-2.5 inline-flex h-4 min-w-[16px] items-center justify-center rounded-full bg-warning px-1 text-[10px] font-bold tabular-nums text-white"
							aria-label="{unpricedCount} produk belum ada harga"
						>
							{unpricedCount}
						</span>
					{/if}
				</button>

				<button
					type="button"
					onclick={() => toggleFloating('tampilan')}
					aria-pressed={floatingPanel === 'tampilan'}
					class="flex min-h-[50px] flex-col items-center justify-center gap-1 rounded-xl px-1 text-[11px] font-semibold transition-colors {floatingPanel === 'tampilan'
						? 'bg-accent-tint text-accent-ink'
						: 'text-ink-secondary hover:bg-tonal hover:text-ink'}"
				>
					<LokaIcon name="palette" class="h-4 w-4" />
					<span class="truncate">Tampilan</span>
				</button>

				<button
					type="button"
					onclick={() => {
						floatingPanel = null;
						sectionManagerOpen = true;
					}}
					class="flex min-h-[50px] flex-col items-center justify-center gap-1 rounded-xl px-1 text-[11px] font-semibold text-ink-secondary transition-colors hover:bg-tonal hover:text-ink"
				>
					<LokaIcon name="layers" class="h-4 w-4" />
					<span class="truncate">Bagian</span>
				</button>

				<button
					type="button"
					onclick={() => toggleFloating('ai')}
					aria-pressed={floatingPanel === 'ai'}
					class="flex min-h-[50px] flex-col items-center justify-center gap-1 rounded-xl px-1 text-[11px] font-semibold transition-colors {floatingPanel === 'ai'
						? 'bg-accent-tint text-accent-ink'
						: 'text-ink-secondary hover:bg-tonal hover:text-ink'}"
				>
					<LokaIcon name="spark" class="h-4 w-4" />
					<span class="truncate">Asisten AI</span>
				</button>
			</div>
		</nav>
	{/if}

	<!-- Section Click-to-Edit Modal -->
	<SectionEditModal
		open={Boolean(editingSection && editingSection !== 'catalog')}
		{siteId}
		{spec}
		section={editingSection}
		{focusFieldId}
		onclose={() => {
			editingSection = null;
			focusFieldId = null;
		}}
		onsave={commitSectionModal}
	/>

	<!-- Section Manager Modal -->
	<SectionManagerModal
		open={sectionManagerOpen}
		{spec}
		onclose={() => (sectionManagerOpen = false)}
		oneditsection={(sec) => {
			if (sidebarOpen) {
				activeSection = sec;
				selectTick += 1;
				switchSidebarTab(sec === 'catalog' ? 'produk' : 'info');
			} else {
				openSectionModal(sec);
			}
		}}
		onmutate={mutate}
	/>

	<!-- Unified Single-Dialog Product Modal -->
	<ProductManager
		open={productModal.open}
		initialMode={productModal.mode}
		initialProductId={productModal.productId}
		{siteId}
		{spec}
		onclose={() => (productModal = { open: false, mode: 'list', productId: null })}
		onmutate={mutate}
	/>

	<!-- Sidebar Product Delete Confirmation -->
	<ConfirmDialog
		open={Boolean(sidebarDeleteProduct)}
		title="Hapus produk ini?"
		description={`"${sidebarDeleteProduct?.name ?? ''}" akan dihapus dari katalog.`}
		confirmLabel="Hapus"
		onconfirm={() => {
			if (sidebarDeleteProduct) {
				const id = sidebarDeleteProduct.id;
				const nm = sidebarDeleteProduct.name;
				mutate((d) => (d.products = d.products.filter((p) => p.id !== id)), `Produk "${nm}" dihapus`, true);
			}
			sidebarDeleteProduct = null;
		}}
		onclose={() => (sidebarDeleteProduct = null)}
	/>

	<!-- Version History Modal -->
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

	<!-- Publish & Share Modals -->
	<PublishModals
		{publishOpen}
		{toolkitOpen}
		{siteId}
		slug={site.slug}
		{spec}
		onclosepublish={() => (publishOpen = false)}
		onclosetoolkit={() => (toolkitOpen = false)}
		onjumpproducts={() => {
			if (sidebarOpen) switchSidebarTab('produk');
			else openProductModal('list');
		}}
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
