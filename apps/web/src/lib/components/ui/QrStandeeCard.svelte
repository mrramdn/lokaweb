<script lang="ts">
	import QRCode from 'qrcode';
	import { Printer, Copy, Check } from 'lucide-svelte';

	interface Props {
		businessName: string;
		city?: string;
		url: string;
		showCopyButton?: boolean;
	}

	let { businessName, city = '', url, showCopyButton = true }: Props = $props();
	let qrDataUrl = $state('');
	let copied = $state(false);

	$effect(() => {
		const targetUrl = url;
		QRCode.toDataURL(targetUrl, {
			errorCorrectionLevel: 'M',
			margin: 1,
			width: 320,
			color: { dark: '#1F2328', light: '#FFFFFF' }
		})
			.then((res) => (qrDataUrl = res))
			.catch(() => (qrDataUrl = ''));
	});

	async function copyUrl() {
		try {
			await navigator.clipboard.writeText(url);
			copied = true;
			setTimeout(() => (copied = false), 2000);
		} catch {
			copied = false;
		}
	}
</script>

<div class="space-y-4">
	<div class="print-qr-standee mx-auto max-w-[300px] rounded-2xl border-2 border-[#1f2328] bg-white p-6 text-center text-[#1f2328] shadow-[var(--shadow-xs)]">
		<p class="text-[11px] font-semibold uppercase tracking-wider text-[#1d4ed8]">Katalog Resmi Online</p>
		<h3 class="mt-1.5 text-xl font-semibold leading-tight text-[#1f2328]">{businessName}</h3>
		{#if city}
			<p class="mt-1 text-xs text-[#525866]">{city}</p>
		{/if}
		<div class="my-5 flex items-center justify-center rounded-xl border border-[#e5e4de] bg-white p-3">
			{#if qrDataUrl}
				<img src={qrDataUrl} alt="Kode QR untuk {businessName}" class="aspect-square w-44" />
			{:else}
				<div class="flex aspect-square w-44 items-center justify-center bg-[#f3f2ee] text-xs text-[#525866]">
					Menyiapkan QR...
				</div>
			{/if}
		</div>
		<p class="text-sm font-medium text-[#1f2328]">Pindai untuk lihat katalog &amp; pesan via WhatsApp</p>
		<p class="mt-2 break-all text-xs text-[#525866]">{url.replace(/^https?:\/\//, '')}</p>
		<p class="mt-4 border-t border-[#e5e4de] pt-2 text-[11px] text-[#656d7c]">Dibuat dengan LokaWeb</p>
	</div>

	<div class="flex flex-wrap justify-center gap-2 print:hidden">
		<button
			type="button"
			onclick={() => window.print()}
			class="inline-flex min-h-[44px] items-center gap-2 rounded-xl bg-accent px-4 text-sm font-semibold text-white hover:bg-accent-hover"
		>
			<Printer class="h-4 w-4" aria-hidden="true" />
			Cetak Kartu A6
		</button>
		{#if showCopyButton}
			<button
				type="button"
				onclick={copyUrl}
				class="inline-flex min-h-[44px] items-center gap-2 rounded-xl border border-control bg-surface px-4 text-sm font-medium text-ink hover:bg-tonal"
			>
				{#if copied}
					<Check class="h-4 w-4 text-success" aria-hidden="true" />
					Tersalin
				{:else}
					<Copy class="h-4 w-4" aria-hidden="true" />
					Salin Tautan
				{/if}
			</button>
		{/if}
	</div>
</div>
