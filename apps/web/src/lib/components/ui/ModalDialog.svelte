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
		if (!dialogEl || e.target !== dialogEl) return;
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
	class="w-[calc(100vw-24px)] sm:w-[calc(100vw-32px)] {sizeMap[size]} overflow-hidden rounded-2xl border border-line bg-surface p-0 text-ink shadow-[var(--shadow-lg)]"
>
	<!-- Pure block scroll container avoids iOS Safari flex-1 height collapse inside height:auto <dialog> -->
	<div class="max-h-[calc(100dvh-28px)] overflow-y-auto overscroll-contain [-webkit-overflow-scrolling:touch]">
		<header class="sticky top-0 z-10 flex items-start justify-between gap-3 border-b border-line bg-surface px-4 py-3.5 sm:gap-4 sm:px-6 sm:py-4">
			<div class="min-w-0">
				<h2 id={titleId} class="text-base font-semibold leading-snug text-ink sm:text-lg">{title}</h2>
				{#if subtitle}
					<p class="mt-0.5 text-xs text-ink-secondary sm:mt-1 sm:text-sm">{subtitle}</p>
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

		<div class="px-4 py-4 sm:px-6 sm:py-5">
			{@render children()}
		</div>

		{#if footer}
			<footer class="sticky bottom-0 z-10 flex flex-wrap items-center justify-end gap-2.5 border-t border-line bg-surface px-4 py-3.5 sm:gap-3 sm:px-6 sm:py-4">
				{@render footer()}
			</footer>
		{/if}
	</div>
</dialog>
