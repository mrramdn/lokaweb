<script lang="ts">
	import { CheckCircle2, AlertCircle, Info, X } from 'lucide-svelte';
	import { toastStore } from '$lib/stores/toast.svelte';
</script>

<div
	aria-live="polite"
	aria-atomic="false"
	class="pointer-events-none fixed right-4 bottom-4 z-50 flex max-w-sm flex-col gap-2"
>
	{#each toastStore.items as toast (toast.id)}
		<div
			role="status"
			class="pointer-events-auto flex items-start gap-2.5 rounded-2xl border border-line bg-surface px-4 py-3 text-sm text-ink shadow-[var(--shadow-md)]"
		>
			{#if toast.tone === 'success'}
				<CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden="true" />
			{:else if toast.tone === 'error'}
				<AlertCircle class="mt-0.5 h-4 w-4 shrink-0 text-danger" aria-hidden="true" />
			{:else}
				<Info class="mt-0.5 h-4 w-4 shrink-0 text-accent-ink" aria-hidden="true" />
			{/if}
			<span class="flex-1 leading-snug">{toast.message}</span>
			<button
				type="button"
				onclick={() => toastStore.dismiss(toast.id)}
				aria-label="Tutup pemberitahuan"
				class="rounded p-0.5 text-ink-muted hover:text-ink"
			>
				<X class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>
	{/each}
</div>
