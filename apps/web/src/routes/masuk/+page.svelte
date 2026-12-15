<script lang="ts">
	import { goto } from '$app/navigation';
	import { Eye, EyeOff, Globe, Loader2, Sparkles } from 'lucide-svelte';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import { toastStore } from '$lib/stores/toast.svelte';

	let email = $state('');
	let password = $state('');
	let showPassword = $state(false);
	let busy = $state(false);
	let demoBusy = $state(false);
	let errorMsg = $state('');

	async function login(e: SubmitEvent) {
		e.preventDefault();
		errorMsg = '';
		busy = true;
		try {
			const res = await fetch('/api/auth/login', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ email, password })
			});
			const d = await res.json().catch(() => null);
			if (!res.ok) {
				errorMsg = d?.error || 'Email atau kata sandi belum cocok.';
				return;
			}
			toastStore.show('Selamat datang kembali!', 'success');
			await goto('/dashboard');
		} finally {
			busy = false;
		}
	}

	async function loginDemo() {
		errorMsg = '';
		demoBusy = true;
		try {
			const res = await fetch('/api/auth/demo', { method: 'POST' });
			if (!res.ok) {
				errorMsg = 'Akun demo belum tersedia.';
				return;
			}
			toastStore.show('Masuk ke Akun Demo UMKM!', 'success');
			await goto('/dashboard');
		} finally {
			demoBusy = false;
		}
	}
</script>

<svelte:head>
	<title>Masuk - LokaWeb</title>
</svelte:head>

<div class="min-h-screen bg-canvas text-ink">
	<Navbar />

	<main class="mx-auto flex max-w-md flex-col justify-center px-4 py-14 sm:px-6">
		<div class="rounded-3xl border border-line bg-surface p-7 shadow-[var(--shadow-sm)] sm:p-8">
			<span class="inline-flex h-11 w-11 items-center justify-center rounded-2xl bg-accent-tint text-accent-ink">
				<Globe class="h-5 w-5" aria-hidden="true" />
			</span>
			<h1 class="mt-4 text-2xl font-semibold tracking-tight text-ink">Masuk ke LokaWeb</h1>
			<p class="mt-1 text-sm text-ink-secondary">Kelola website usahamu dan pantau pesanan pelanggan.</p>

			<button
				type="button"
				disabled={demoBusy}
				onclick={loginDemo}
				class="mt-6 flex min-h-[48px] w-full items-center justify-center gap-2 rounded-2xl border border-accent/40 bg-accent-tint px-4 text-sm font-semibold text-accent-ink transition-colors hover:bg-accent hover:text-white disabled:opacity-60"
			>
				{#if demoBusy}<Loader2 class="h-4 w-4 animate-spin" aria-hidden="true" />{:else}<Sparkles class="h-4 w-4" aria-hidden="true" />{/if}
				Masuk dengan Akun Demo UMKM
			</button>

			<div class="my-6 flex items-center gap-3 text-xs text-ink-muted">
				<span class="h-px flex-1 bg-line"></span>
				<span>atau email pribadimu</span>
				<span class="h-px flex-1 bg-line"></span>
			</div>

			<form onsubmit={login} class="space-y-4">
				<label class="block text-sm font-medium text-ink">
					Email
					<input
						type="email"
						required
						autocomplete="email"
						bind:value={email}
						placeholder="nama@usahamu.id"
						class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-4 text-sm text-ink"
					/>
				</label>

				<label class="block text-sm font-medium text-ink">
					Kata Sandi
					<div class="relative mt-1.5">
						<input
							type={showPassword ? 'text' : 'password'}
							required
							autocomplete="current-password"
							bind:value={password}
							class="min-h-[48px] w-full rounded-xl border border-control bg-canvas px-4 pr-12 text-sm text-ink"
						/>
						<button
							type="button"
							onclick={() => (showPassword = !showPassword)}
							aria-pressed={showPassword}
							aria-label={showPassword ? 'Sembunyikan kata sandi' : 'Tampilkan kata sandi'}
							class="absolute top-1/2 right-2 inline-flex h-9 w-9 -translate-y-1/2 items-center justify-center rounded-lg text-ink-muted hover:text-ink"
						>
							{#if showPassword}<EyeOff class="h-4 w-4" aria-hidden="true" />{:else}<Eye class="h-4 w-4" aria-hidden="true" />{/if}
						</button>
					</div>
				</label>

				{#if errorMsg}
					<p role="alert" class="rounded-xl bg-danger-bg px-3.5 py-2.5 text-xs font-medium text-danger">{errorMsg}</p>
				{/if}

				<button
					type="submit"
					disabled={busy}
					class="flex min-h-[48px] w-full items-center justify-center gap-2 rounded-2xl bg-accent text-sm font-semibold text-white hover:bg-accent-hover disabled:opacity-60"
				>
					{#if busy}<Loader2 class="h-4 w-4 animate-spin" aria-hidden="true" />{/if}
					Masuk
				</button>
			</form>

			<p class="mt-6 text-center text-sm text-ink-secondary">
				Belum punya akun?
				<a href="/daftar" class="font-semibold text-accent-ink hover:underline">Daftar gratis</a>
			</p>
		</div>
	</main>
</div>
