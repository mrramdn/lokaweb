<script lang="ts">
	import '../app.css';
	import { themeStore } from '$lib/stores/theme.svelte';
	import ToastHost from '$lib/components/ui/ToastHost.svelte';

	let { children } = $props();

	$effect(() => {
		themeStore.init();
	});
</script>

{@render children()}
<ToastHost />
