<script lang="ts">
	import { goto } from '$app/navigation';
	import {
		Copy,
		Download,
		ExternalLink,
		Eye,
		Loader2,
		LogOut,
		Monitor,
		Moon,
		Pencil,
		Plus,
		Settings,
		Sun,
		Trash2
	} from 'lucide-svelte';
	import LokaIcon from '$lib/components/ui/LokaIcon.svelte';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
	import QrStandeeCard from '$lib/components/ui/QrStandeeCard.svelte';
	import { themeStore, type ThemePref } from '$lib/stores/theme.svelte';
	import { toastStore } from '$lib/stores/toast.svelte';
	import { buildWhatsAppUrl, formatRupiah } from '$lib/utils/format';
	import { CATEGORY_LABELS, type InquiryRecord, type SiteRecord, type UserInfo } from '$lib/types/site';
	import { SITE_HOST } from '$lib/utils/siteHost';

	type DashTab = 'situs' | 'pesanan' | 'pengaturan';

	let tab = $state<DashTab>('situs');
	let user = $state<UserInfo | null>(null);
	let sites = $state<SiteRecord[]>([]);
	let inquiries = $state<InquiryRecord[]>([]);
	let loading = $state(true);
	let demoLoggingIn = $state(false);

	let statusFilter = $state<'semua' | 'baru' | 'diproses' | 'selesai'>('semua');
	let selectedInquiry = $state<InquiryRecord | null>(null);
	let qrSite = $state<SiteRecord | null>(null);
	let deleteTarget = $state<SiteRecord | null>(null);
	let logoutOpen = $state(false);

	async function loadAll() {
		loading = true;
		try {
			const [meRes, sRes, iRes] = await Promise.all([
				fetch('/api/auth/me'),
				fetch('/api/sites'),
				fetch('/api/inquiries')
			]);
			if (meRes.ok) {
				const d = await meRes.json();
				user = d?.user ?? null;
			}
			if (sRes.ok) {
				const d = await sRes.json();
				sites = Array.isArray(d?.sites) ? d.sites : [];
			}
			if (iRes.ok) {
				const d = await iRes.json();
				inquiries = Array.isArray(d?.inquiries) ? d.inquiries : [];
			}
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		void loadAll();
	});

	async function demoLogin() {
		demoLoggingIn = true;
		try {
			const r = await fetch('/api/auth/demo', { method: 'POST' });
			if (r.ok) {
				toastStore.show('Masuk ke Akun Demo UMKM.', 'success');
				await loadAll();
			} else {
				toastStore.show('Gagal masuk ke akun demo.', 'error');
			}
		} finally {
			demoLoggingIn = false;
		}
	}

	async function duplicateSite(id: string) {
		const r = await fetch(`/api/sites/${id}/duplicate`, { method: 'POST' });
		if (r.ok) {
			toastStore.show('Salinan website berhasil dibuat.', 'success');
			await loadAll();
		} else {
			toastStore.show('Belum dapat menduplikasi website.', 'error');
		}
	}

	async function confirmDeleteSite() {
		if (!deleteTarget) return;
		const id = deleteTarget.id;
		const r = await fetch(`/api/sites/${id}`, { method: 'DELETE' });
		deleteTarget = null;
		if (r.ok) {
			toastStore.show('Website dihapus.', 'success');
			sites = sites.filter((s) => s.id !== id);
		} else {
			toastStore.show('Gagal menghapus website.', 'error');
		}
	}

	async function updateInquiryStatus(id: string, status: 'baru' | 'diproses' | 'selesai') {
		const r = await fetch(`/api/inquiries/${id}`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ status })
		});
		if (r.ok) {
			inquiries = inquiries.map((i) => (i.id === id ? { ...i, status } : i));
			if (selectedInquiry?.id === id) selectedInquiry = { ...selectedInquiry, status };
			toastStore.show('Status pesanan diperbarui.', 'success');
		}
	}

	async function doLogout() {
		await fetch('/api/auth/logout', { method: 'POST' });
		logoutOpen = false;
		toastStore.show('Kamu sudah keluar.', 'info');
		await goto('/');
	}

	let totalViews = $derived(sites.reduce((a, s) => a + (s.viewsCount ?? 0), 0));
	let totalWa = $derived(sites.reduce((a, s) => a + (s.waClicksCount ?? 0), 0));
	let newInquiries = $derived(inquiries.filter((i) => i.status === 'baru').length);
	let filteredInquiries = $derived(
		statusFilter === 'semua' ? inquiries : inquiries.filter((i) => i.status === statusFilter)
	);
	let origin = $derived(typeof window !== 'undefined' ? window.location.origin : `https://${SITE_HOST}`);

	const themeOptions: Array<{ id: ThemePref; label: string; desc: string; icon: typeof Sun }> = [
		{ id: 'light', label: 'Terang', desc: 'Hangat dan bersih untuk siang hari.', icon: Sun },
		{ id: 'dark', label: 'Gelap', desc: 'Nyaman di mata saat malam hari.', icon: Moon },
		{ id: 'system', label: 'Ikuti Sistem', desc: 'Menyesuaikan perangkat otomatis.', icon: Monitor }
	];
</script>

<svelte:head>
	<title>Dasbor Saya - LokaWeb</title>
</svelte:head>

<div class="min-h-screen bg-canvas text-ink">
	<Navbar />

	<main class="mx-auto max-w-6xl px-4 py-10 sm:px-6">
		<div class="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-center">
			<div>
				<h1 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
					{user ? `Halo, ${user.name}` : 'Dasbor Situs Saya'}
				</h1>
				<p class="mt-1 text-sm text-ink-secondary">
					Kelola website, pantau pengunjung, dan tindak lanjuti pesanan atau penawaran ekspor.
				</p>
			</div>
			<a
				href="/mulai"
				class="inline-flex min-h-[46px] items-center gap-2 rounded-2xl bg-accent px-5 text-sm font-semibold text-white hover:bg-accent-hover"
			>
				<Plus class="h-4 w-4" aria-hidden="true" />Buat Website Baru
			</a>
		</div>

		{#if !loading && !user}
			<div class="mt-6 flex flex-col items-start justify-between gap-4 rounded-2xl border border-accent/30 bg-accent-tint/60 p-5 sm:flex-row sm:items-center">
				<div>
					<p class="text-sm font-semibold text-ink">Kamu sedang memakai sesi tamu</p>
					<p class="mt-0.5 text-xs text-ink-secondary">Masuk ke Akun Demo UMKM untuk melihat contoh website aktif &amp; pesanan masuk, atau simpan draf ke akunmu sendiri.</p>
				</div>
				<div class="flex shrink-0 flex-wrap gap-2">
					<button
						type="button"
						disabled={demoLoggingIn}
						onclick={demoLogin}
						class="min-h-[42px] rounded-xl bg-accent px-4 text-xs font-semibold text-white hover:bg-accent-hover disabled:opacity-60"
					>
						{demoLoggingIn ? 'Masuk...' : 'Coba Akun Demo UMKM'}
					</button>
					<a href="/masuk" class="inline-flex min-h-[42px] items-center rounded-xl border border-control bg-surface px-4 text-xs font-medium text-ink">Masuk Akun</a>
				</div>
			</div>
		{/if}

		<!-- KPI Cards -->
		<div class="mt-7 grid grid-cols-2 gap-4 lg:grid-cols-4">
			<div class="rounded-2xl border border-line bg-surface p-5">
				<p class="flex items-center gap-1.5 text-xs font-medium text-ink-muted"><LokaIcon name="storefront" class="h-4 w-4 text-accent-ink" />Total Website</p>
				<p class="tabular-nums mt-2 text-2xl font-semibold text-ink">{sites.length}</p>
			</div>
			<div class="rounded-2xl border border-line bg-surface p-5">
				<p class="flex items-center gap-1.5 text-xs font-medium text-ink-muted"><LokaIcon name="globe-export" class="h-4 w-4 text-accent-ink" />Kunjungan</p>
				<p class="tabular-nums mt-2 text-2xl font-semibold text-ink">{totalViews}</p>
			</div>
			<div class="rounded-2xl border border-line bg-surface p-5">
				<p class="flex items-center gap-1.5 text-xs font-medium text-ink-muted"><LokaIcon name="whatsapp" class="h-4 w-4 text-success" />Klik WhatsApp</p>
				<p class="tabular-nums mt-2 text-2xl font-semibold text-ink">{totalWa}</p>
			</div>
			<div class="rounded-2xl border border-line bg-surface p-5">
				<p class="flex items-center gap-1.5 text-xs font-medium text-ink-muted"><LokaIcon name="inbox" class="h-4 w-4 text-accent-ink" />Pesanan Baru</p>
				<p class="tabular-nums mt-2 text-2xl font-semibold text-accent-ink">{newInquiries}</p>
			</div>
		</div>

		<!-- Tabs -->
		<div class="mt-8 flex gap-2 overflow-x-auto border-b border-line pb-3">
			{#each [
				{ id: 'situs', label: 'Situs Saya', loka: 'templates' as const, lucide: null },
				{ id: 'pesanan', label: `Pesanan & Penawaran (${inquiries.length})`, loka: 'inbox' as const, lucide: null },
				{ id: 'pengaturan', label: 'Pengaturan', loka: null, lucide: Settings }
			] as item (item.id)}
				<button
					type="button"
					onclick={() => (tab = item.id as DashTab)}
					aria-pressed={tab === item.id}
					class="inline-flex min-h-[42px] shrink-0 items-center gap-2 whitespace-nowrap rounded-xl px-4 text-sm font-semibold transition-colors {tab === item.id
						? 'bg-accent text-white'
						: 'bg-surface border border-line text-ink-secondary hover:text-ink'}"
				>
					{#if item.loka}
						<LokaIcon name={item.loka} class="h-4 w-4" />
					{:else if item.lucide}
						<item.lucide class="h-4 w-4" aria-hidden="true" />
					{/if}
					{item.label}
				</button>
			{/each}
		</div>

		{#if loading}
			<div class="flex items-center justify-center py-16 text-ink-muted">
				<Loader2 class="h-6 w-6 animate-spin" aria-hidden="true" />
			</div>
		{:else if tab === 'situs'}
			{#if sites.length === 0}
				<div class="mt-8 rounded-3xl border border-line bg-surface p-10 text-center">
					<p class="text-base font-semibold text-ink">Belum ada website di ruang kerjamu.</p>
					<p class="mt-1 text-sm text-ink-secondary">Mulai ceritakan usahamu atau pilih salah satu desain siap pakai.</p>
					<a href="/mulai" class="mt-5 inline-flex min-h-[46px] items-center gap-2 rounded-2xl bg-accent px-6 text-sm font-semibold text-white">
						<Plus class="h-4 w-4" aria-hidden="true" />Buat Website Pertama
					</a>
				</div>
			{:else}
				<div class="mt-6 grid grid-cols-1 gap-5 md:grid-cols-2 lg:grid-cols-3">
					{#each sites as s (s.id)}
						<article class="flex flex-col overflow-hidden rounded-2xl border border-line bg-surface shadow-[var(--shadow-xs)]">
							<div class="relative aspect-[16/9] overflow-hidden bg-tonal">
								<img src={s.spec.hero.imageUrl} alt={s.spec.business.name} class="h-full w-full object-cover" />
								<span class="absolute top-3 left-3 rounded-full px-2.5 py-0.5 text-[11px] font-semibold backdrop-blur-sm {s.status === 'published' ? 'bg-success-bg/95 text-success' : 'bg-surface/95 text-ink-secondary'}">
									{s.status === 'published' ? 'Tayang' : 'Draf'}
								</span>
							</div>

							<div class="flex flex-1 flex-col p-4">
								<p class="truncate text-xs text-ink-muted">{CATEGORY_LABELS[s.spec.business.category] ?? 'UMKM'} · {s.spec.business.location.city || 'Indonesia'}</p>
								<h2 class="mt-1 truncate text-base font-semibold text-ink">{s.spec.business.name}</h2>
								{#if s.slug}
									<p class="mt-0.5 truncate text-xs text-accent-ink">/s/{s.slug}</p>
								{:else}
									<p class="mt-0.5 truncate text-xs text-ink-muted">Belum ditayangkan</p>
								{/if}

								<div class="mt-auto pt-3">
									<div class="flex gap-4 text-xs text-ink-muted">
										<span class="tabular-nums">{s.viewsCount} dilihat</span>
										<span class="tabular-nums">{s.waClicksCount} klik WA</span>
									</div>

									<div class="mt-3.5 flex items-center gap-1.5 border-t border-line pt-3">
										<a href="/studio/{s.id}" class="inline-flex h-[38px] min-w-0 flex-1 items-center justify-center gap-1.5 whitespace-nowrap rounded-xl bg-accent px-3 text-xs font-semibold text-white hover:bg-accent-hover">
											<Pencil class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />Edit Studio
										</a>
										{#if s.slug}
											<a href="/s/{s.slug}" target="_blank" rel="noopener noreferrer" aria-label="Buka {s.spec.business.name}" class="inline-flex h-[38px] w-[38px] shrink-0 items-center justify-center rounded-xl border border-line text-ink hover:bg-tonal"><ExternalLink class="h-3.5 w-3.5" aria-hidden="true" /></a>
											<button type="button" onclick={() => (qrSite = s)} aria-label="Kartu QR {s.spec.business.name}" class="inline-flex h-[38px] w-[38px] shrink-0 items-center justify-center rounded-xl border border-line text-ink hover:bg-tonal"><LokaIcon name="qr" class="h-4 w-4" /></button>
										{/if}
										<button type="button" onclick={() => duplicateSite(s.id)} aria-label="Duplikasi {s.spec.business.name}" class="inline-flex h-[38px] w-[38px] shrink-0 items-center justify-center rounded-xl border border-line text-ink hover:bg-tonal"><Copy class="h-3.5 w-3.5" aria-hidden="true" /></button>
										<button type="button" onclick={() => (deleteTarget = s)} aria-label="Hapus {s.spec.business.name}" class="inline-flex h-[38px] w-[38px] shrink-0 items-center justify-center rounded-xl border border-line text-danger hover:bg-danger-bg"><Trash2 class="h-3.5 w-3.5" aria-hidden="true" /></button>
									</div>
								</div>
							</div>
						</article>
					{/each}
				</div>
			{/if}
		{:else if tab === 'pesanan'}
			<div class="mt-6 space-y-4">
				<div class="flex flex-wrap items-center justify-between gap-3">
					<div class="flex flex-wrap gap-2">
						{#each [
							{ id: 'semua', label: 'Semua' },
							{ id: 'baru', label: 'Baru' },
							{ id: 'diproses', label: 'Diproses' },
							{ id: 'selesai', label: 'Selesai' }
						] as st (st.id)}
							<button
								type="button"
								onclick={() => (statusFilter = st.id as typeof statusFilter)}
								class="min-h-[38px] rounded-full border px-3.5 text-xs font-semibold {statusFilter === st.id ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink-secondary'}"
							>
								{st.label}
							</button>
						{/each}
					</div>
					<a href="/api/inquiries/export" class="inline-flex min-h-[40px] items-center gap-2 rounded-xl border border-control bg-surface px-4 text-xs font-semibold text-ink hover:bg-tonal">
						<Download class="h-3.5 w-3.5" aria-hidden="true" />Unduh CSV
					</a>
				</div>

				{#if filteredInquiries.length === 0}
					<div class="rounded-2xl border border-line bg-surface p-10 text-center text-sm text-ink-secondary">
						Belum ada pesanan atau penawaran pada filter ini.
					</div>
				{:else}
					<div class="overflow-x-auto rounded-2xl border border-line bg-surface">
						<table class="w-full min-w-[680px] text-left text-sm">
							<thead class="border-b border-line bg-tonal/60 text-xs font-semibold text-ink-muted">
								<tr>
									<th class="px-4 py-3">Jenis</th>
									<th class="px-4 py-3">Pembeli</th>
									<th class="px-4 py-3">Website</th>
									<th class="px-4 py-3">Total</th>
									<th class="px-4 py-3">Status</th>
									<th class="px-4 py-3 text-right">Aksi</th>
								</tr>
							</thead>
							<tbody class="divide-y divide-line">
								{#each filteredInquiries as inq (inq.id)}
									<tr class="hover:bg-tonal/40">
										<td class="px-4 py-3 text-xs font-semibold">{inq.type === 'rfq' ? 'RFQ Ekspor' : 'Pesanan WA'}</td>
										<td class="px-4 py-3">
											<p class="font-medium text-ink">{inq.buyerName}</p>
											<p class="text-xs text-ink-muted">{inq.companyName || inq.country}</p>
										</td>
										<td class="px-4 py-3 text-xs text-ink-secondary">{inq.siteName || inq.siteSlug}</td>
										<td class="tabular-nums px-4 py-3 text-xs font-medium text-ink">{inq.totalAmount > 0 ? formatRupiah(inq.totalAmount) : 'RFQ'}</td>
										<td class="px-4 py-3">
											<select
												value={inq.status}
												aria-label="Ubah status pesanan {inq.buyerName}"
												onchange={(e) => updateInquiryStatus(inq.id, e.currentTarget.value as 'baru' | 'diproses' | 'selesai')}
												class="min-h-[34px] rounded-lg border border-line bg-canvas px-2 text-xs font-medium text-ink"
											>
												<option value="baru">Baru</option>
												<option value="diproses">Diproses</option>
												<option value="selesai">Selesai</option>
											</select>
										</td>
										<td class="px-4 py-3 text-right">
											<button type="button" onclick={() => (selectedInquiry = inq)} class="min-h-[34px] rounded-lg border border-line px-3 text-xs font-medium text-ink hover:bg-tonal">Detail</button>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</div>
		{:else}
			<div class="mt-6 max-w-2xl space-y-6">
				<section class="rounded-3xl border border-line bg-surface p-6">
					<h2 class="text-lg font-semibold text-ink">Tampilan Layar (Mode Terang &amp; Gelap)</h2>
					<p class="mt-1 text-sm text-ink-secondary">Pilih tampilan yang paling nyaman di matamu. Pengaturan tersimpan di browser ini.</p>
					<div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
						{#each themeOptions as opt (opt.id)}
							<button
								type="button"
								onclick={() => themeStore.set(opt.id)}
								aria-pressed={themeStore.pref === opt.id}
								class="flex flex-col items-start gap-2 rounded-2xl border p-4 text-left transition-colors {themeStore.pref === opt.id
									? 'border-accent bg-accent-tint/70'
									: 'border-line bg-canvas hover:border-control'}"
							>
								<opt.icon class="h-5 w-5 {themeStore.pref === opt.id ? 'text-accent-ink' : 'text-ink-muted'}" aria-hidden="true" />
								<div>
									<p class="text-sm font-semibold text-ink">{opt.label}</p>
									<p class="mt-0.5 text-xs text-ink-secondary">{opt.desc}</p>
								</div>
							</button>
						{/each}
					</div>
				</section>

				{#if user}
					<section class="rounded-3xl border border-line bg-surface p-6">
						<h2 class="text-lg font-semibold text-ink">Akun Aktif</h2>
						<p class="mt-1 text-sm text-ink-secondary">{user.name} ({user.email})</p>
						<button
							type="button"
							onclick={() => (logoutOpen = true)}
							class="mt-4 inline-flex min-h-[44px] items-center gap-2 rounded-xl border border-danger/40 px-4 text-sm font-semibold text-danger hover:bg-danger-bg"
						>
							<LogOut class="h-4 w-4" aria-hidden="true" />Keluar dari Akun
						</button>
					</section>
				{/if}
			</div>
		{/if}
	</main>
</div>

<ModalDialog open={Boolean(qrSite)} title="Kartu QR Siap Cetak" subtitle={qrSite?.spec.business.name ?? ''} onclose={() => (qrSite = null)}>
	{#if qrSite?.slug}
		<QrStandeeCard businessName={qrSite.spec.business.name} city={qrSite.spec.business.location.city} url="{origin}/s/{qrSite.slug}" />
	{/if}
</ModalDialog>

<ModalDialog open={Boolean(selectedInquiry)} title="Detail Pesanan / Penawaran" onclose={() => (selectedInquiry = null)}>
	{#if selectedInquiry}
		{@const waReply = buildWhatsAppUrl(selectedInquiry.buyerContact, `Halo ${selectedInquiry.buyerName}, terima kasih sudah menghubungi ${selectedInquiry.siteName}. Kami ingin menindaklanjuti permintaan: ${selectedInquiry.summary}`)}
		<div class="space-y-3 text-sm">
			<div class="rounded-xl bg-tonal p-4">
				<p class="font-semibold text-ink">{selectedInquiry.buyerName} {selectedInquiry.companyName ? `(${selectedInquiry.companyName})` : ''}</p>
				<p class="mt-0.5 text-xs text-ink-secondary">{selectedInquiry.buyerContact} · {selectedInquiry.country}</p>
			</div>
			<p class="whitespace-pre-line text-ink-secondary">{selectedInquiry.summary}</p>
			{#if selectedInquiry.totalAmount > 0}
				<p class="tabular-nums font-semibold text-ink">Total: {formatRupiah(selectedInquiry.totalAmount)}</p>
			{/if}
		</div>
		{#if waReply}
			<a href={waReply} target="_blank" rel="noopener noreferrer" class="mt-5 inline-flex min-h-[46px] w-full items-center justify-center gap-2 rounded-xl bg-wa px-4 text-sm font-semibold text-white hover:bg-wa-hover">
				<LokaIcon name="whatsapp" class="h-4 w-4" />Balas via WhatsApp
			</a>
		{/if}
	{/if}
</ModalDialog>

<ConfirmDialog
	open={Boolean(deleteTarget)}
	title="Hapus website ini?"
	description={`"${deleteTarget?.spec.business.name ?? ''}" beserta seluruh riwayat versinya akan dihapus permanen.`}
	confirmLabel="Hapus Permanen"
	onconfirm={confirmDeleteSite}
	onclose={() => (deleteTarget = null)}
/>

<ConfirmDialog
	open={logoutOpen}
	title="Keluar dari akun?"
	description="Kamu selalu bisa masuk kembali kapan saja untuk mengelola website dan pesanan."
	confirmLabel="Keluar"
	tone="primary"
	onconfirm={doLogout}
	onclose={() => (logoutOpen = false)}
/>
