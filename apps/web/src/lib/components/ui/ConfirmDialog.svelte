<script lang="ts">
	import ModalDialog from './ModalDialog.svelte';

	interface Props {
		open: boolean;
		title: string;
		description: string;
		confirmLabel?: string;
		cancelLabel?: string;
		tone?: 'danger' | 'primary';
		loading?: boolean;
		onconfirm: () => void;
		onclose: () => void;
	}

	let {
		open,
		title,
		description,
		confirmLabel = 'Lanjutkan',
		cancelLabel = 'Batal',
		tone = 'danger',
		loading = false,
		onconfirm,
		onclose
	}: Props = $props();
</script>

<ModalDialog {open} {title} size="sm" {onclose}>
	<p class="text-sm leading-relaxed text-ink-secondary">{description}</p>
	{#snippet footer()}
		<!-- svelte-ignore a11y_autofocus -->
		<button
			type="button"
			autofocus
			onclick={onclose}
			disabled={loading}
			class="min-h-[44px] rounded-xl border border-control bg-surface px-4 text-sm font-medium text-ink hover:bg-tonal disabled:opacity-60"
		>
			{cancelLabel}
		</button>
		<button
			type="button"
			onclick={onconfirm}
			disabled={loading}
			class="min-h-[44px] rounded-xl px-4 text-sm font-semibold text-white transition-opacity hover:opacity-90 disabled:opacity-60 {tone === 'danger'
				? 'bg-danger'
				: 'bg-accent'}"
		>
			{loading ? 'Memproses...' : confirmLabel}
		</button>
	{/snippet}
</ModalDialog>
