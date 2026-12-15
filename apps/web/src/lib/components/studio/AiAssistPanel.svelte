<script lang="ts">
	import { AlignLeft, FileQuestion, Globe, Loader2, Send, Sparkles, Wand2 } from 'lucide-svelte';
	import type { SiteSpec } from '$lib/types/site';
	import { toastStore } from '$lib/stores/toast.svelte';

	interface Props {
		siteId: string;
		onreplaced: (spec: SiteSpec) => void;
	}

	let { siteId, onreplaced }: Props = $props();
	let instruction = $state('');
	let busy = $state(false);
	let lastReply = $state('');

	const EXAMPLE_PROMPTS = [
		'Tambah es kopi susu 18rb',
		'Rapikan kalimat jadi lebih ramah',
		'Ganti suasana warna hangat'
	];

	const QUICK_ACTIONS = [
		{ id: 'polish_copy', title: 'Rapikan tulisan agar lebih meyakinkan', desc: 'Haluskan judul dan penjelasan utama tanpa mengubah fakta usaha.', icon: Wand2 },
		{ id: 'enrich_descriptions', title: 'Lengkapi deskripsi semua produk', desc: 'Buat penjelasan singkat yang jelas untuk setiap item katalog.', icon: AlignLeft },
		{ id: 'generate_faq', title: 'Buatkan tanya jawab (FAQ) pembeli', desc: 'Susun jawaban otomatis untuk pertanyaan jam buka dan pengiriman.', icon: FileQuestion },
		{ id: 'translate_en', title: 'Tambahkan terjemahan Bahasa Inggris', desc: 'Aktifkan tombol ID / EN untuk buyer luar negeri.', icon: Globe }
	];

	async function run(action: string, custom?: string) {
		busy = true;
		try {
			const res = await fetch(`/api/sites/${siteId}/ai-assist`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ action, instruction: custom })
			});
			const data = await res.json().catch(() => null);
			if (!res.ok || !data?.site?.spec) {
				toastStore.show(data?.error || 'Bantuan belum berhasil dijalankan.', 'error');
				return;
			}
			onreplaced(data.site.spec);
			lastReply = data.reply || 'Berhasil diperbarui.';
			if (action === 'custom') instruction = '';
			toastStore.show('Perubahan berhasil diterapkan.', 'success');
		} finally {
			busy = false;
		}
	}
</script>

<div class="space-y-6">
	<!-- Conversational Request Box at Top -->
	<form
		onsubmit={(e) => {
			e.preventDefault();
			if (instruction.trim()) run('custom', instruction.trim());
		}}
		class="space-y-3 rounded-2xl border border-line bg-canvas p-4"
	>
		<div>
			<h2 class="text-sm font-semibold text-ink">Minta bantuan dengan bahasa sehari-hari</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Tulis saja seperti mengirim pesan WhatsApp, lalu kami perbarui websitemu.</p>
		</div>

		<textarea
			rows={3}
			bind:value={instruction}
			aria-label="Tulis permintaan perubahan website"
			placeholder="Mis. tambah es kopi susu gula aren 18rb"
			class="w-full resize-none rounded-xl border border-control bg-surface p-3 text-sm text-ink"
		></textarea>

		<div class="space-y-1.5">
			<p class="text-[11px] font-medium text-ink-muted">Atau coba contoh ini:</p>
			<div class="flex flex-wrap gap-1.5">
				{#each EXAMPLE_PROMPTS as ex}
					<button
						type="button"
						disabled={busy}
						onclick={() => (instruction = ex)}
						class="min-h-[32px] rounded-full border border-line bg-surface px-3 text-[11px] font-medium text-ink hover:border-accent hover:text-accent-ink disabled:opacity-50"
					>
						{ex}
					</button>
				{/each}
			</div>
		</div>

		<button
			type="submit"
			disabled={busy || !instruction.trim()}
			class="inline-flex min-h-[44px] w-full items-center justify-center gap-2 rounded-xl bg-accent px-4 text-sm font-semibold text-white hover:bg-accent-hover disabled:opacity-50"
		>
			{#if busy}
				<Loader2 class="h-4 w-4 animate-spin" aria-hidden="true" />Sedang memproses...
			{:else}
				<Send class="h-4 w-4" aria-hidden="true" />Terapkan Permintaan
			{/if}
		</button>

		{#if lastReply}
			<div class="flex items-start gap-2 rounded-xl border border-accent/25 bg-accent-tint/50 p-3 text-xs text-ink">
				<Sparkles class="mt-0.5 h-3.5 w-3.5 shrink-0 text-accent-ink" aria-hidden="true" />
				<p>{lastReply}</p>
			</div>
		{/if}
	</form>

	<!-- 1-Click Quick Helpers -->
	<section class="space-y-2.5">
		<div>
			<h2 class="text-sm font-semibold text-ink">Bantuan Cepat Sekali Klik</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Tidak perlu mengetik. Pilih satu yang sedang kamu butuhkan.</p>
		</div>
		<div class="grid gap-2">
			{#each QUICK_ACTIONS as qa (qa.id)}
				<button
					type="button"
					disabled={busy}
					onclick={() => run(qa.id)}
					class="flex w-full items-start gap-3 rounded-xl border border-line bg-surface p-3 text-left transition-colors hover:border-accent disabled:opacity-60"
				>
					<span class="mt-0.5 inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-accent-tint text-accent-ink">
						<qa.icon class="h-4 w-4" aria-hidden="true" />
					</span>
					<span class="min-w-0">
						<span class="block text-xs font-semibold text-ink">{qa.title}</span>
						<span class="mt-0.5 block text-[11px] leading-relaxed text-ink-muted">{qa.desc}</span>
					</span>
				</button>
			{/each}
		</div>
	</section>

	<p class="text-[11px] leading-relaxed text-ink-muted">
		Tenang, kamu selalu bisa menekan <strong>Urungkan</strong> di atas atau membuka <strong>Lainnya &gt; Riwayat versi</strong> untuk kembali ke tampilan sebelumnya.
	</p>
</div>
