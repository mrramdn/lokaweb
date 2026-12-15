<script lang="ts">
	import type { LayoutId } from '$lib/types/site';

	interface Props {
		layoutId: LayoutId;
		showCatalog?: boolean;
		class?: string;
	}

	let { layoutId, showCatalog = false, class: className = '' }: Props = $props();
</script>

<div
	aria-hidden="true"
	class="flex w-full flex-col overflow-hidden rounded-lg border {layoutId === 'gallery'
		? 'border-[#2b3038] bg-[#16191d]'
		: layoutId === 'pantry'
			? 'border-[#dfcbb4] bg-[#f7ece0]'
			: 'border-line bg-surface'} {showCatalog ? 'h-[92px]' : 'h-12'} {className}"
>
	<!-- Hero Wireframe -->
	<div class="flex flex-1 flex-col justify-center gap-1 p-1.5">
		{#if layoutId === 'culinary'}
			<div class="h-5 w-full rounded bg-accent/25"></div>
			<div class="grid grid-cols-2 gap-1">
				<div class="h-2 rounded bg-ink/20"></div>
				<div class="h-2 rounded bg-accent/50"></div>
			</div>
		{:else if layoutId === 'gallery'}
			<div class="flex flex-1 items-center gap-1.5">
				<div class="flex flex-1 flex-col gap-1">
					<div class="h-1.5 w-full rounded bg-[#f5f5f4]/85"></div>
					<div class="h-1 w-2/3 rounded bg-[#d4a373]"></div>
				</div>
				<div class="h-7 w-7 shrink-0 rounded-sm bg-[#f4f4f1] p-0.5">
					<div class="h-full w-full bg-[#16191d]/25"></div>
				</div>
			</div>
		{:else if layoutId === 'pantry'}
			<div class="flex flex-1 flex-col gap-1">
				<div class="flex h-5 w-full items-start justify-between rounded bg-[#466323]/25 p-0.5">
					<span class="h-1.5 w-5 rounded-full bg-[#466323]"></span>
					<span class="h-1.5 w-4 rounded-full bg-[#fff8f1]"></span>
				</div>
				<div class="h-2.5 w-3/4 rounded-full bg-[#466323]/75"></div>
			</div>
		{:else if layoutId === 'minimal'}
			<div class="relative flex flex-1 items-center rounded border border-ink/20 bg-ink/10 p-1">
				<div class="h-6 w-2/3 rounded-sm border border-ink/25 bg-surface/95 p-0.5">
					<div class="h-1 w-full bg-ink/35"></div>
					<div class="mt-0.5 h-1 w-1/2 bg-accent/70"></div>
				</div>
			</div>
		{:else if layoutId === 'boutique'}
			<div class="mx-auto h-1.5 w-1/2 rounded bg-ink/25"></div>
			<div class="h-3 w-full rounded bg-accent/25"></div>
			<div class="grid grid-cols-2 gap-1">
				<div class="h-2.5 rounded bg-ink/20"></div>
				<div class="h-2.5 rounded bg-ink/20"></div>
			</div>
		{:else if layoutId === 'export'}
			<div class="flex flex-1 gap-1 rounded bg-accent/20 p-1">
				<div class="flex flex-1 flex-col justify-center gap-0.5">
					<div class="h-1.5 w-full rounded bg-accent/70"></div>
					<div class="h-1 w-2/3 rounded bg-ink/30"></div>
				</div>
				<div class="w-8 shrink-0 rounded bg-surface"></div>
			</div>
			<div class="grid grid-cols-4 gap-1">
				<div class="h-1.5 rounded bg-ink/20"></div>
				<div class="h-1.5 rounded bg-ink/20"></div>
				<div class="h-1.5 rounded bg-ink/20"></div>
				<div class="h-1.5 rounded bg-ink/20"></div>
			</div>
		{:else if layoutId === 'artisan'}
			<div class="flex flex-1 items-center gap-1.5">
				<div class="flex h-7 w-9 shrink-0 items-center justify-center rounded border border-accent/30 bg-surface p-0.5">
					<div class="h-full w-full rounded-sm bg-accent/25"></div>
				</div>
				<div class="flex flex-1 flex-col gap-1">
					<div class="h-1.5 w-full rounded bg-ink/25"></div>
					<div class="h-1 w-4/5 rounded bg-ink/15"></div>
				</div>
			</div>
		{:else if layoutId === 'service'}
			<div class="flex flex-1 items-center gap-1.5">
				<div class="flex flex-1 flex-col gap-1">
					<div class="h-1.5 w-3/4 rounded bg-ink/25"></div>
					<div class="h-1 w-full rounded bg-ink/15"></div>
					<div class="h-1 w-full rounded bg-ink/15"></div>
				</div>
				<div class="h-7 w-8 shrink-0 rounded bg-accent/25"></div>
			</div>
		{:else}
			<div class="flex flex-1 items-center gap-1.5">
				<div class="flex flex-1 flex-col gap-1">
					<div class="h-1.5 w-full rounded bg-ink/25"></div>
					<div class="h-1.5 w-1/2 rounded bg-accent/60"></div>
				</div>
				<div class="h-7 w-9 shrink-0 rounded bg-accent/25"></div>
			</div>
		{/if}
	</div>

	{#if showCatalog}
		<!-- Mini Catalog Wireframe -->
		<div
			class="shrink-0 border-t px-1.5 py-1.5 {layoutId === 'gallery'
				? 'border-[#2b3038] bg-[#111315]'
				: layoutId === 'pantry'
					? 'border-[#dfcbb4] bg-[#fff8f1]'
					: 'border-line bg-canvas'}"
		>
			{#if layoutId === 'boutique'}
				<div class="grid h-6 grid-cols-2 gap-1.5">
					<div class="rounded-sm bg-accent/25"></div>
					<div class="rounded-sm bg-ink/15"></div>
				</div>
			{:else if layoutId === 'gallery'}
				<div class="grid h-6 grid-cols-3 gap-1">
					<div class="flex flex-col justify-between rounded-[2px] border border-[#2b3038] bg-[#191c20] p-0.5">
						<div class="h-3 w-full bg-[#f4f4f1]"></div>
						<div class="h-0.5 w-2/3 bg-[#d4a373]"></div>
					</div>
					<div class="flex flex-col justify-between rounded-[2px] border border-[#2b3038] bg-[#191c20] p-0.5">
						<div class="h-3 w-full bg-[#f4f4f1]"></div>
						<div class="h-0.5 w-2/3 bg-[#d4a373]"></div>
					</div>
					<div class="flex flex-col justify-between rounded-[2px] border border-[#2b3038] bg-[#191c20] p-0.5">
						<div class="h-3 w-full bg-[#f4f4f1]"></div>
						<div class="h-0.5 w-2/3 bg-[#d4a373]"></div>
					</div>
				</div>
			{:else if layoutId === 'minimal'}
				<div class="grid h-6 grid-cols-3 gap-1">
					<div class="rounded-[2px] border border-ink/20 bg-surface p-0.5">
						<div class="h-full w-full bg-ink/15"></div>
					</div>
					<div class="rounded-[2px] border border-ink/20 bg-surface p-0.5">
						<div class="h-full w-full bg-ink/15"></div>
					</div>
					<div class="rounded-[2px] border border-ink/20 bg-surface p-0.5">
						<div class="h-full w-full bg-ink/15"></div>
					</div>
				</div>
			{:else if layoutId === 'pantry'}
				<div class="grid h-6 grid-cols-2 gap-1.5">
					<div class="flex items-start justify-between rounded bg-[#466323]/20 p-0.5">
						<span class="h-1.5 w-4 rounded-full bg-[#fff8f1]"></span>
						<span class="h-1.5 w-3 rounded-full bg-[#466323]"></span>
					</div>
					<div class="flex items-start justify-between rounded bg-[#c25e00]/20 p-0.5">
						<span class="h-1.5 w-4 rounded-full bg-[#fff8f1]"></span>
						<span class="h-1.5 w-3 rounded-full bg-[#466323]"></span>
					</div>
				</div>
			{:else if layoutId === 'export'}
				<div class="flex h-6 flex-col gap-0.5">
					<div class="grid grid-cols-4 gap-0.5">
						<div class="h-1.5 rounded-sm bg-accent/65"></div>
						<div class="h-1.5 rounded-sm bg-ink/15"></div>
						<div class="h-1.5 rounded-sm bg-ink/15"></div>
						<div class="h-1.5 rounded-sm bg-ink/15"></div>
					</div>
					<div class="grid flex-1 grid-cols-2 gap-1">
						<div class="rounded-sm bg-accent/25"></div>
						<div class="rounded-sm bg-ink/15"></div>
					</div>
				</div>
			{:else if layoutId === 'artisan'}
				<div class="flex h-6 gap-1 overflow-hidden">
					<div class="w-1/3 shrink-0 rounded-sm bg-accent/30"></div>
					<div class="w-1/3 shrink-0 rounded-sm bg-accent/20"></div>
					<div class="w-1/3 shrink-0 rounded-sm bg-accent/15"></div>
				</div>
			{:else if layoutId === 'culinary'}
				<div class="grid h-6 grid-cols-2 gap-1">
					<div class="flex items-center gap-1 rounded-sm bg-surface p-0.5">
						<div class="h-4 w-4 shrink-0 rounded-sm bg-accent/35"></div>
						<div class="h-1.5 flex-1 rounded bg-ink/20"></div>
					</div>
					<div class="flex items-center gap-1 rounded-sm bg-surface p-0.5">
						<div class="h-4 w-4 shrink-0 rounded-sm bg-accent/35"></div>
						<div class="h-1.5 flex-1 rounded bg-ink/20"></div>
					</div>
				</div>
			{:else if layoutId === 'service'}
				<div class="flex h-6 flex-col justify-between gap-0.5">
					<div class="h-1.5 w-full rounded-sm bg-ink/20"></div>
					<div class="h-1.5 w-full rounded-sm bg-ink/15"></div>
					<div class="h-1.5 w-full rounded-sm bg-ink/15"></div>
				</div>
			{:else}
				<div class="grid h-6 grid-cols-3 gap-1">
					<div class="col-span-2 rounded-sm bg-accent/30"></div>
					<div class="rounded-sm bg-accent/15"></div>
				</div>
			{/if}
		</div>
	{/if}
</div>
