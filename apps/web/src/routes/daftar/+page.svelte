<script lang="ts">
	import { goto } from '$app/navigation';
	import { Eye, EyeOff, Globe, Loader2 } from 'lucide-svelte';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import { toastStore } from '$lib/stores/toast.svelte';

	let name = $state('');
	let email = $state('');
	let password = $state('');
	let showPassword = $state(false);
	let busy = $state(false);
	let errorMsg = $state('');

	async function register(e: SubmitEvent) {
		e.preventDefault();
		errorMsg = '';
		busy = true;
		try {
			const res = await fetch('/api/auth/register', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ name, email, password })
			});
			const d = await res.json().catch(() => null);
			if (!res.ok) {
				errorMsg = d?.error || 'Pendaftaran belum berhasil. Periksa kembali isianmu.';
				return;
			}
			toastStore.show('Akun berhasil dibuat!', 'success');
			await goto('/dashboard');
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head>
	<title>Daftar Akun - LokaWeb</title>
</svelte:head>

<div class="min-h-screen bg-canvas text-ink">
	<Navbar />

	<main class="mx-auto flex max-w-md flex-col justify-center px-4 py-14 sm:px-6">
		<div class="rounded-3xl border border-line bg-surface p-7 shadow-[var(--shadow-sm)] sm:p-8">
			<span class="inline-flex h-11 w-11 items-center justify-center rounded-2xl bg-accent-tint text-accent-ink">
				<Globe class="h-5 w-5" aria-hidden="true" />
			</span>
			<h1 class="mt-4 text-2xl font-semibold tracking-tight text-ink">Buat akun gratis</h1>
			<p class="mt-1 text-sm text-ink-secondary">Website yang sudah kamu coba sebagai tamu akan otomatis tersimpan di akun ini.</p>

			<form onsubmit={register} class="mt-6 space-y-4">
				<label class="block text-sm font-medium text-ink">
					Nama Lengkap
					<input
						type="text"
						required
						autocomplete="name"
						bind:value={name}
						placeholder="Contoh: Sari Rahma"
						class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-canvas px-4 text-sm text-ink"
					/>
				</label>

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
					Kata Sandi (min. 6 karakter)
					<div class="relative mt-1.5">
						<input
							type={showPassword ? 'text' : 'password'}
							required
							minlength={6}
							autocomplete="new-password"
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
					Daftar Sekarang
				</button>
			</form>

			<p class="mt-6 text-center text-sm text-ink-secondary">
				Sudah punya akun?
				<a href="/masuk" class="font-semibold text-accent-ink hover:underline">Masuk di sini</a>
			</p>
		</div>
	</main>
</div>
