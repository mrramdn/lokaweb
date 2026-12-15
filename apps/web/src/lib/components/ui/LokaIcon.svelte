<script lang="ts">
	export type LokaIconName =
		| 'storefront'
		| 'canvas'
		| 'catalog'
		| 'palette'
		| 'layers'
		| 'spark'
		| 'whatsapp'
		| 'qr'
		| 'globe-export'
		| 'rocket'
		| 'story'
		| 'templates'
		| 'shield'
		| 'inbox'
		| 'clock'
		| 'html-export';

	interface Props {
		name: LokaIconName;
		class?: string;
	}

	let { name, class: className = 'h-5 w-5' }: Props = $props();
</script>

<svg
	viewBox="0 0 24 24"
	fill="none"
	stroke="currentColor"
	stroke-width="1.85"
	stroke-linecap="round"
	stroke-linejoin="round"
	class={className}
	aria-hidden="true"
>
	{#if name === 'storefront'}
		<path d="M4 9.5V20H20V9.5" fill="currentColor" fill-opacity="0.14" stroke="none" />
		<path d="M3 9L4.6 4H19.4L21 9" />
		<path d="M3 9C3 10.65 4.35 12 6 12C7.65 12 9 10.65 9 9C9 10.65 10.35 12 12 12C13.65 12 15 10.65 15 9C15 10.65 16.35 12 18 12C19.65 12 21 10.65 21 9" />
		<path d="M5 12V20H19V12" />
		<path d="M9.5 20V15.5C9.5 14.67 10.17 14 11 14H13C13.83 14 14.5 14.67 14.5 15.5V20" />
	{:else if name === 'canvas'}
		<rect x="3" y="4" width="18" height="15" rx="3" fill="currentColor" fill-opacity="0.14" stroke="none" />
		<rect x="3" y="4" width="18" height="15" rx="3" />
		<path d="M3 8.5H21" />
		<path d="M13.5 12.2L19 15.3L16.3 16.3L15.1 19L13.5 12.2Z" fill="currentColor" fill-opacity="0.28" />
		<path d="M7.5 12.5H10.5M7.5 15.2H9.5" />
	{:else if name === 'catalog'}
		<rect x="3.5" y="3.5" width="7" height="8" rx="2" fill="currentColor" fill-opacity="0.16" />
		<rect x="13.5" y="3.5" width="7" height="5.5" rx="1.8" />
		<rect x="13.5" y="12" width="7" height="8.5" rx="2" fill="currentColor" fill-opacity="0.16" />
		<rect x="3.5" y="14.5" width="7" height="6" rx="1.8" />
	{:else if name === 'palette'}
		<path d="M12 3.2C7.03 3.2 3 7.05 3 11.8C3 15.42 5.45 18 8.7 18H10.2C11.15 18 11.75 18.88 11.35 19.75C11.08 20.34 11.52 21 12.16 21C16.95 21 21 17.02 21 12C21 7.14 16.97 3.2 12 3.2Z" fill="currentColor" fill-opacity="0.14" />
		<circle cx="8" cy="10.5" r="1.2" fill="currentColor" />
		<circle cx="11.5" cy="7.8" r="1.2" fill="currentColor" />
		<circle cx="15.8" cy="9.5" r="1.2" fill="currentColor" />
		<circle cx="16.2" cy="13.8" r="1.2" fill="currentColor" />
	{:else if name === 'layers'}
		<path d="M12 3L20.5 7.5L12 12L3.5 7.5L12 3Z" fill="currentColor" fill-opacity="0.18" />
		<path d="M12 3L20.5 7.5L12 12L3.5 7.5L12 3Z" />
		<path d="M3.5 12L12 16.5L20.5 12" />
		<path d="M3.5 16.5L12 21L20.5 16.5" />
	{:else if name === 'spark'}
		<path d="M12 3C12.7 8.4 13.6 9.3 19 10C13.6 10.7 12.7 11.6 12 17C11.3 11.6 10.4 10.7 5 10C10.4 9.3 11.3 8.4 12 3Z" fill="currentColor" fill-opacity="0.18" />
		<path d="M12 3C12.7 8.4 13.6 9.3 19 10C13.6 10.7 12.7 11.6 12 17C11.3 11.6 10.4 10.7 5 10C10.4 9.3 11.3 8.4 12 3Z" />
		<path d="M18.5 15.5V20.5M16 18H21" />
	{:else if name === 'whatsapp'}
		<path d="M20.5 11.5C20.5 16.19 16.69 20 12 20C10.45 20 9 19.58 7.75 18.85L3.5 20L4.65 15.9C3.92 14.62 3.5 13.11 3.5 11.5C3.5 6.81 7.31 3 12 3C16.69 3 20.5 6.81 20.5 11.5Z" fill="currentColor" fill-opacity="0.14" />
		<path d="M20.5 11.5C20.5 16.19 16.69 20 12 20C10.45 20 9 19.58 7.75 18.85L3.5 20L4.65 15.9C3.92 14.62 3.5 13.11 3.5 11.5C3.5 6.81 7.31 3 12 3C16.69 3 20.5 6.81 20.5 11.5Z" />
		<path d="M8.8 9.2C9.1 11.5 11.5 14 14.2 14.5L15.3 13.4C15.6 13.1 16 13.1 16.3 13.3L17.2 14" />
	{:else if name === 'qr'}
		<rect x="4" y="4" width="6.5" height="6.5" rx="1.5" fill="currentColor" fill-opacity="0.16" />
		<rect x="4" y="4" width="6.5" height="6.5" rx="1.5" />
		<rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5" />
		<rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5" />
		<path d="M14 14H16.5V16.5H14V14ZM18.5 14V20M14 19.5H17" />
	{:else if name === 'globe-export'}
		<circle cx="11.5" cy="12.5" r="8" fill="currentColor" fill-opacity="0.12" />
		<circle cx="11.5" cy="12.5" r="8" />
		<ellipse cx="11.5" cy="12.5" rx="3.6" ry="8" />
		<path d="M3.8 12.5H19.2" />
		<path d="M16 4.5H20.5V9M20.2 4.8L14.5 10.5" />
	{:else if name === 'rocket'}
		<path d="M14.5 4.2C17.8 3.6 20 4.5 20 4.5C20 4.5 20.8 6.8 19.8 10C18.8 13.3 15.8 16.2 12.8 17.2L7 11.4C8 8.4 10.9 5.3 14.5 4.2Z" fill="currentColor" fill-opacity="0.16" />
		<path d="M14.5 4.2C17.8 3.6 20 4.5 20 4.5C20 4.5 20.8 6.8 19.8 10C18.8 13.3 15.8 16.2 12.8 17.2L7 11.4C8 8.4 10.9 5.3 14.5 4.2Z" />
		<circle cx="14.5" cy="9.5" r="1.4" fill="currentColor" />
		<path d="M6.5 14.5L4 19.5L9.2 17.2" />
	{:else if name === 'story'}
		<rect x="3.5" y="4.5" width="17" height="13.5" rx="3.2" fill="currentColor" fill-opacity="0.14" />
		<rect x="3.5" y="4.5" width="17" height="13.5" rx="3.2" />
		<path d="M8 9.2H16M8 12.8H13M8 18L6 20.8V18" />
	{:else if name === 'templates'}
		<rect x="3.5" y="4" width="7.2" height="16" rx="2" fill="currentColor" fill-opacity="0.16" />
		<rect x="3.5" y="4" width="7.2" height="16" rx="2" />
		<rect x="13.3" y="4" width="7.2" height="7" rx="1.8" />
		<rect x="13.3" y="13" width="7.2" height="7" rx="1.8" fill="currentColor" fill-opacity="0.16" />
		<rect x="13.3" y="13" width="7.2" height="7" rx="1.8" />
	{:else if name === 'shield'}
		<path d="M12 3L19.2 5.8V11.3C19.2 15.9 16.1 19.3 12 21C7.9 19.3 4.8 15.9 4.8 11.3V5.8L12 3Z" fill="currentColor" fill-opacity="0.15" />
		<path d="M12 3L19.2 5.8V11.3C19.2 15.9 16.1 19.3 12 21C7.9 19.3 4.8 15.9 4.8 11.3V5.8L12 3Z" />
		<path d="M9.2 12.2L11.2 14.2L15.2 10" />
	{:else if name === 'inbox'}
		<path d="M4.5 13L6.2 5.5C6.4 4.6 7.2 4 8.1 4H15.9C16.8 4 17.6 4.6 17.8 5.5L19.5 13V18C19.5 19.1 18.6 20 17.5 20H6.5C5.4 20 4.5 19.1 4.5 18V13Z" fill="currentColor" fill-opacity="0.14" />
		<path d="M4.5 13H8.5L10 15.2H14L15.5 13H19.5" />
		<path d="M4.5 13L6.2 5.5C6.4 4.6 7.2 4 8.1 4H15.9C16.8 4 17.6 4.6 17.8 5.5L19.5 13V18C19.5 19.1 18.6 20 17.5 20H6.5C5.4 20 4.5 19.1 4.5 18V13Z" />
		<path d="M12 7.5V11.5M9.8 9.8L12 11.8L14.2 9.8" />
	{:else if name === 'clock'}
		<circle cx="12" cy="12" r="8.5" fill="currentColor" fill-opacity="0.14" />
		<circle cx="12" cy="12" r="8.5" />
		<path d="M12 7.5V12L15 14" />
	{:else}
		<path d="M6.5 3.5H14.5L18.5 7.5V19.5C18.5 20.3 17.8 21 17 21H6.5C5.7 21 5 20.3 5 19.5V5C5 4.2 5.7 3.5 6.5 3.5Z" fill="currentColor" fill-opacity="0.14" />
		<path d="M6.5 3.5H14.5L18.5 7.5V19.5C18.5 20.3 17.8 21 17 21H6.5C5.7 21 5 20.3 5 19.5V5C5 4.2 5.7 3.5 6.5 3.5Z" />
		<path d="M10 12.2L8.2 14L10 15.8M14 12.2L15.8 14L14 15.8" />
	{/if}
</svg>
