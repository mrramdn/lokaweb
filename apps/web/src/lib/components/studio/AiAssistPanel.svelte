<script lang="ts">
	import { AlignLeft, FileQuestion, Globe, History, Loader2, RotateCcw, Send, Sparkles, Wand2 } from 'lucide-svelte';
	import type { SiteSpec, VersionRecord } from '$lib/types/site';
	import { toastStore } from '$lib/stores/toast.svelte';

	interface Props {
		siteId: string;
		versions: VersionRecord[];
		onreplaced: (spec: SiteSpec) => void;
		onrestore: (versionId: string) => void;
	}

	let { siteId, versions, onreplaced, onrestore }: Props = $props();
	let instruction = $state('');
	let busy = $state(false);
	let lastReply = $state('');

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
				toastStore.show(data?.error || 'Bantuan gagal dijalankan.', 'error');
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
	<div>
		<p class="mb-2 text-xs font-semibold uppercase tracking-wider text-ink-muted">Tombol Cepat Sekali Klik</p>
		<div class="grid gap-2">
			<button type="button" disabled={busy} onclick={() => run('polish_copy')} class="flex min-h-[44px] items-center gap-2.5 rounded-xl border border-line bg-surface px-3.5 text-left text-sm font-medium text-ink hover:border-accent disabled:opacity-60"><Wand2 class="h-4 w-4 text-accent-ink" aria-hidden="true" />Rapikan bahasa &amp; judul</button>
			<button type="button" disabled={busy} onclick={() => run('translate_en')} class="flex min-h-[44px] items-center gap-2.5 rounded-xl border border-line bg-surface px-3.5 text-left text-sm font-medium text-ink hover:border-accent disabled:opacity-60"><Globe class="h-4 w-4 text-accent-ink" aria-hidden="true" />Aktifkan dwibahasa ID / EN</button>
			<button type="button" disabled={busy} onclick={() => run('generate_faq')} class="flex min-h-[44px] items-center gap-2.5 rounded-xl border border-line bg-surface px-3.5 text-left text-sm font-medium text-ink hover:border-accent disabled:opacity-60"><FileQuestion class="h-4 w-4 text-accent-ink" aria-hidden="true" />Buat FAQ otomatis</button>
			<button type="button" disabled={busy} onclick={() => run('enrich_descriptions')} class="flex min-h-[44px] items-center gap-2.5 rounded-xl border border-line bg-surface px-3.5 text-left text-sm font-medium text-ink hover:border-accent disabled:opacity-60"><AlignLeft class="h-4 w-4 text-accent-ink" aria-hidden="true" />Lengkapi deskripsi produk</button>
		</div>
	</div>

	<form onsubmit={(e) => { e.preventDefault(); if (instruction.trim()) run('custom', instruction.trim()); }} class="space-y-2.5 border-t border-line pt-5">
		<label class="block text-xs font-semibold uppercase tracking-wider text-ink-muted">Minta Perubahan Bahasa Biasa
			<textarea rows={2} bind:value={instruction} placeholder="Mis. tambah es kopi susu 18rb atau ganti warna hijau" class="mt-2 w-full rounded-xl border border-control bg-surface p-3 text-sm font-normal normal-case tracking-normal text-ink"></textarea>
		</label>
		<button type="submit" disabled={busy || !instruction.trim()} class="inline-flex min-h-[44px] w-full items-center justify-center gap-2 rounded-xl bg-accent px-4 text-sm font-semibold text-white disabled:opacity-50">
			{#if busy}<Loader2 class="h-4 w-4 animate-spin" aria-hidden="true" />{:else}<Send class="h-4 w-4" aria-hidden="true" />{/if}Terapkan Permintaan
		</button>
		{#if lastReply}
			<div class="flex items-start gap-2 rounded-xl border border-accent/25 bg-accent-tint/50 p-3 text-xs text-ink">
				<Sparkles class="mt-0.5 h-3.5 w-3.5 shrink-0 text-accent-ink" aria-hidden="true" />
				<p>{lastReply}</p>
			</div>
		{/if}
	</form>

	{#if versions.length > 0}
		<div class="border-t border-line pt-5">
			<p class="mb-2 flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wider text-ink-muted"><History class="h-3.5 w-3.5" aria-hidden="true" />Riwayat Versi</p>
			<ul class="space-y-1.5">
				{#each versions.slice(0, 8) as v (v.id)}
					<li class="flex items-center justify-between gap-2 rounded-lg border border-line bg-surface px-3 py-2 text-xs">
						<span class="truncate font-medium text-ink">{v.label}</span>
						<button type="button" onclick={() => onrestore(v.id)} class="inline-flex min-h-[30px] shrink-0 items-center gap-1 rounded-md border border-line px-2 text-[11px] font-medium text-ink hover:bg-tonal"><RotateCcw class="h-3 w-3" aria-hidden="true" />Pulihkan</button>
					</li>
				{/each}
			</ul>
		</div>
	{/if}
</div>
