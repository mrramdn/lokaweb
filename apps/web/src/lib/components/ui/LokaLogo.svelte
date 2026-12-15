<script lang="ts">
	interface Props {
		size?: 'sm' | 'md' | 'lg';
		showText?: boolean;
		class?: string;
	}

	let { size = 'md', showText = true, class: className = '' }: Props = $props();

	const markSizes = {
		sm: 'h-8 w-8 rounded-[10px]',
		md: 'h-9 w-9 rounded-xl',
		lg: 'h-11 w-11 rounded-2xl'
	};

	const textSizes = {
		sm: 'text-[17px]',
		md: 'text-[18.5px]',
		lg: 'text-[22px]'
	};
</script>

<span class="inline-flex shrink-0 items-center gap-2.5 select-none {className}">
	<span
		class="relative inline-flex shrink-0 items-center justify-center overflow-hidden shadow-[var(--shadow-xs)] {markSizes[size]}"
		aria-hidden="true"
	>
		<svg viewBox="0 0 64 64" class="h-full w-full" fill="none">
			<rect width="64" height="64" rx="16" fill="#1E40AF" />
			<path
				d="M4 18C4 10.268 10.268 4 18 4H46C53.732 4 60 10.268 60 18V36C48 28 36 22 4 30V18Z"
				fill="#2563EB"
			/>
			<rect
				x="2"
				y="2"
				width="60"
				height="60"
				rx="14.5"
				stroke="#FFFFFF"
				stroke-opacity="0.2"
				stroke-width="1.5"
			/>
			<path
				d="M18 16.5V44C18 46.209 19.791 48 22 48H46"
				stroke="#FFFFFF"
				stroke-width="6"
				stroke-linecap="round"
				stroke-linejoin="round"
			/>
			<path
				d="M18 16.5H25"
				stroke="#FFFFFF"
				stroke-opacity="0.72"
				stroke-width="4"
				stroke-linecap="round"
			/>
			<path
				d="M40.5 14C41.7 21.6 43.4 23.3 51 24.5C43.4 25.7 41.7 27.4 40.5 35C39.3 27.4 37.6 25.7 30 24.5C37.6 23.3 39.3 21.6 40.5 14Z"
				fill="#FBBF24"
			/>
			<circle cx="40.5" cy="24.5" r="2.2" fill="#FEF3C7" />
		</svg>
	</span>
	{#if showText}
		<span class="leading-none tracking-[-0.025em] {textSizes[size]}">
			<span class="font-bold text-ink">Loka</span><span class="font-semibold text-accent-ink">Web</span>
		</span>
	{/if}
</span>
