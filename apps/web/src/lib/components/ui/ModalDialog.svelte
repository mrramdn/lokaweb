<script lang="ts">
	import { X } from 'lucide-svelte';

	interface Props {
		open: boolean;
		title: string;
		subtitle?: string;
		size?: 'sm' | 'md' | 'lg' | 'xl';
		onclose: () => void;
		children: import('svelte').Snippet;
		footer?: import('svelte').Snippet;
	}

	let { open, title, subtitle = '', size = 'md', onclose, children, footer }: Props = $props();
	let dialogEl: HTMLDialogElement | undefined = $state();
	const titleId = `dlg-${Math.random().toString(36).slice(2, 9)}`;

	const sizeMap: Record<string, string> = {
		sm: 'max-w-md',
		md: 'max-w-lg',
		lg: 'max-w-2xl',
		xl: 'max-w-5xl'
	};

	$effect(() => {
		if (!dialogEl) return;
		if (open && !dialogEl.open) dialogEl.showModal();
		else if (!open && dialogEl.open) dialogEl.close();
	});

	function handleBackdropClick(e: MouseEvent) {
		if (!dialogEl) return;
		const r = dialogEl.getBoundingClientRect();
		const outside = e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
		if (outside) dialogEl.close();
	}
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
<dialog
	bind:this={dialogEl}
	aria-labelledby={titleId}
	onclick={handleBackdropClick}
	onclose={() => {
		if (dialogEl) dialogEl.returnValue = '';
		onclose();
	}}
	class="m-auto w-[calc(100vw-24px)] {sizeMap[size]} rounded-2xl border border-line bg-surface p-0 text-ink shadow-[var(--shadow-lg)] open:flex open:max-h-[90dvh] open:flex-col"
>
	<header class="flex shrink-0 items-start justify-between gap-4 border-b border-line px-5 py-4 sm:px-6">
		<div class="min-w-0">
			<h2 id={titleId} class="text-lg font-semibold leading-snug text-ink">{title}</h2>
			{#if subtitle}
				<p class="mt-1 text-sm text-ink-secondary">{subtitle}</p>
			{/if}
		</div>
		<button
			type="button"
			onclick={() => dialogEl?.close()}
			aria-label="Tutup dialog"
			class="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-xl text-ink-secondary transition-colors hover:bg-tonal hover:text-ink"
		>
			<X class="h-5 w-5" aria-hidden="true" />
		</button>
	</header>

	<div class="min-h-0 flex-1 overflow-y-auto px-5 py-5 sm:px-6">
		{@render children()}
	</div>

	{#if footer}
		<footer class="flex shrink-0 flex-wrap items-center justify-end gap-3 border-t border-line bg-surface px-5 py-4 sm:px-6">
			{@render footer()}
		</footer>
	{/if}
</dialog>
