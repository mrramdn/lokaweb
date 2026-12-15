<script lang="ts">
	import { Globe, Menu, Moon, Sun, X } from 'lucide-svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import type { UserInfo } from '$lib/types/site';

	let user = $state<UserInfo | null>(null);
	let menuOpen = $state(false);

	$effect(() => {
		fetch('/api/auth/me')
			.then((r) => (r.ok ? r.json() : null))
			.then((d) => {
				if (d?.user) user = d.user;
			})
			.catch(() => {});
	});
</script>

<header class="sticky top-0 z-40 border-b border-line bg-surface/92 backdrop-blur-md">
	<div class="mx-auto flex h-[68px] max-w-6xl items-center justify-between gap-4 px-4 sm:px-6">
		<a href="/" class="inline-flex shrink-0 items-center gap-2.5 text-ink">
			<span class="inline-flex h-9 w-9 items-center justify-center rounded-xl bg-accent text-white shadow-[var(--shadow-xs)]">
				<Globe class="h-5 w-5" strokeWidth={2} aria-hidden="true" />
			</span>
			<span class="text-[18px] font-semibold tracking-tight">LokaWeb</span>
		</a>

		<nav aria-label="Navigasi utama" class="hidden items-center gap-7 md:flex">
			<a href="/desain" class="text-[15px] font-medium text-ink-secondary transition-colors hover:text-ink">Desain</a>
			<a href="/#cara-kerja" class="text-[15px] font-medium text-ink-secondary transition-colors hover:text-ink">Cara Kerja</a>
			<a href="/#contoh" class="text-[15px] font-medium text-ink-secondary transition-colors hover:text-ink">Contoh Situs</a>
			<a href="/#harga" class="text-[15px] font-medium text-ink-secondary transition-colors hover:text-ink">Biaya</a>
		</nav>

		<div class="hidden items-center gap-2.5 md:flex">
			<button
				type="button"
				onclick={() => themeStore.toggle()}
				aria-label={themeStore.resolved === 'dark' ? 'Aktifkan mode terang' : 'Aktifkan mode gelap'}
				title={themeStore.resolved === 'dark' ? 'Ganti ke Mode Terang' : 'Ganti ke Mode Gelap'}
				class="inline-flex h-10 w-10 items-center justify-center rounded-xl border border-line bg-tonal text-ink transition-colors hover:border-control"
			>
				{#if themeStore.resolved === 'dark'}
					<Sun class="h-4 w-4" aria-hidden="true" />
				{:else}
					<Moon class="h-4 w-4" aria-hidden="true" />
				{/if}
			</button>

			{#if user}
				<a
					href="/dashboard"
					class="inline-flex min-h-[42px] items-center rounded-xl border border-control bg-surface px-4 text-sm font-medium text-ink transition-colors hover:bg-tonal"
				>
					Dasbor Saya
				</a>
			{:else}
				<a
					href="/masuk"
					class="inline-flex min-h-[42px] items-center rounded-xl px-3.5 text-sm font-medium text-ink-secondary transition-colors hover:text-ink"
				>
					Masuk
				</a>
			{/if}

			<a
				href="/mulai"
				class="inline-flex min-h-[42px] items-center rounded-xl bg-accent px-5 text-sm font-semibold text-white transition-colors hover:bg-accent-hover"
			>
				Buat Gratis
			</a>
		</div>

		<div class="flex items-center gap-2 md:hidden">
			<button
				type="button"
				onclick={() => themeStore.toggle()}
				aria-label={themeStore.resolved === 'dark' ? 'Aktifkan mode terang' : 'Aktifkan mode gelap'}
				class="inline-flex h-11 w-11 items-center justify-center rounded-xl border border-line bg-tonal text-ink"
			>
				{#if themeStore.resolved === 'dark'}
					<Sun class="h-4 w-4" aria-hidden="true" />
				{:else}
					<Moon class="h-4 w-4" aria-hidden="true" />
				{/if}
			</button>
			<button
				type="button"
				onclick={() => (menuOpen = !menuOpen)}
				aria-expanded={menuOpen}
				aria-label="Buka menu navigasi"
				class="inline-flex h-11 w-11 items-center justify-center rounded-xl border border-line text-ink"
			>
				{#if menuOpen}
					<X class="h-5 w-5" aria-hidden="true" />
				{:else}
					<Menu class="h-5 w-5" aria-hidden="true" />
				{/if}
			</button>
		</div>
	</div>

	{#if menuOpen}
		<div class="border-t border-line bg-surface px-4 py-4 md:hidden">
			<nav class="flex flex-col gap-1">
				<a href="/desain" onclick={() => (menuOpen = false)} class="flex min-h-[44px] items-center rounded-xl px-3 text-sm font-medium text-ink hover:bg-tonal">Koleksi Desain</a>
				<a href="/#cara-kerja" onclick={() => (menuOpen = false)} class="flex min-h-[44px] items-center rounded-xl px-3 text-sm font-medium text-ink hover:bg-tonal">Cara Kerja</a>
				<a href="/#contoh" onclick={() => (menuOpen = false)} class="flex min-h-[44px] items-center rounded-xl px-3 text-sm font-medium text-ink hover:bg-tonal">Contoh Website</a>
				<a href="/#harga" onclick={() => (menuOpen = false)} class="flex min-h-[44px] items-center rounded-xl px-3 text-sm font-medium text-ink hover:bg-tonal">Biaya</a>
				<a href="/dashboard" onclick={() => (menuOpen = false)} class="flex min-h-[44px] items-center rounded-xl px-3 text-sm font-medium text-ink hover:bg-tonal">{user ? 'Dasbor Saya' : 'Situs Saya'}</a>
				<div class="mt-3 flex flex-col gap-2 border-t border-line pt-3">
					{#if !user}
						<a href="/masuk" onclick={() => (menuOpen = false)} class="flex min-h-[46px] items-center justify-center rounded-xl border border-control text-sm font-medium text-ink">Masuk</a>
					{/if}
					<a href="/mulai" onclick={() => (menuOpen = false)} class="flex min-h-[46px] items-center justify-center rounded-xl bg-accent text-sm font-semibold text-white">Buat Website Gratis</a>
				</div>
			</nav>
		</div>
	{/if}
</header>
