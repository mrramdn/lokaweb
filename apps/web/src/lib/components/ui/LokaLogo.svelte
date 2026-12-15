<script lang="ts">
	interface Props {
		size?: 'sm' | 'md' | 'lg';
		showText?: boolean;
		class?: string;
	}

	let { size = 'md', showText = true, class: className = '' }: Props = $props();

	const uid = $props.id();
	const bgGradId = `loka-bg-${uid}`;
	const tileGradId = `loka-tile-${uid}`;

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
			<defs>
				<linearGradient id={bgGradId} x1="6" y1="4" x2="58" y2="62" gradientUnits="userSpaceOnUse">
					<stop offset="0" stop-color="#2563EB" />
					<stop offset="1" stop-color="#1D4ED8" />
				</linearGradient>
				<linearGradient id={tileGradId} x1="30" y1="14" x2="50" y2="34" gradientUnits="userSpaceOnUse">
					<stop offset="0" stop-color="#BFDBFE" />
					<stop offset="1" stop-color="#93C5FD" />
				</linearGradient>
			</defs>
			<rect width="64" height="64" rx="16" fill="url(#{bgGradId})" />
			<rect
				x="2"
				y="2"
				width="60"
				height="60"
				rx="14.5"
				stroke="#FFFFFF"
				stroke-opacity="0.16"
				stroke-width="1.5"
			/>
			<path
				d="M18.5 14 H21.5 A3.5 3.5 0 0 1 25 17.5 V36 A3 3 0 0 0 28 39 H46.5 A3.5 3.5 0 0 1 50 42.5 V45.5 A4.5 4.5 0 0 1 45.5 50 H18.5 A4.5 4.5 0 0 1 14 45.5 V18.5 A4.5 4.5 0 0 1 18.5 14 Z"
				fill="#FAF9F6"
			/>
			<path
				d="M33.5 14 H40 A10 10 0 0 1 50 24 V30.5 A3.5 3.5 0 0 1 46.5 34 H33.5 A3.5 3.5 0 0 1 30 30.5 V17.5 A3.5 3.5 0 0 1 33.5 14 Z"
				fill="url(#{tileGradId})"
			/>
		</svg>
	</span>
	{#if showText}
		<span class="inline-flex items-baseline leading-none tracking-[-0.025em] {textSizes[size]}">
			<span class="font-semibold text-ink">Loka</span><span class="pl-[1px] font-serif text-[1.08em] font-medium italic text-accent-ink">Web</span>
		</span>
	{/if}
</span>
