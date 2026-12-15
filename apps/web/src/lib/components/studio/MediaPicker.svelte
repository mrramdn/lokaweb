<script lang="ts">
	import { Crop, ImagePlus, Loader2, Sparkles, Upload } from 'lucide-svelte';
	import { SHOWCASE_GALLERY_IMAGES, type CatalogStyle } from '$lib/types/site';
	import { toastStore } from '$lib/stores/toast.svelte';
	import { defaultCropBg, loadFileAsCropSource, recommendedCropRatio } from '$lib/utils/imageCrop';
	import ImageCropper from './ImageCropper.svelte';

	interface Props {
		siteId: string;
		target: 'hero' | 'product';
		currentUrl: string;
		defaultPrompt: string;
		layoutStyle?: string;
		catalogStyle?: CatalogStyle;
		onchange: (url: string) => void;
	}

	let {
		siteId,
		target,
		currentUrl,
		defaultPrompt,
		layoutStyle = 'editorial',
		catalogStyle,
		onchange
	}: Props = $props();
	let showGallery = $state(false);
	let showAi = $state(false);
	let aiSubject = $state('');
	let generating = $state(false);
	let uploading = $state(false);

	let cropping = $state(false);
	let cropSourceUrl = $state('');
	let rawSourceUrl = $state<string | null>(null);
	let lastEmittedUrl = $state<string | null>(null);
	let cropperRef = $state<{ commitCrop: () => Promise<string | null> } | undefined>(undefined);

	let recommendedRatio = $derived(recommendedCropRatio(target, layoutStyle, catalogStyle));
	let cropBg = $derived(defaultCropBg(layoutStyle));

	$effect(() => {
		if (currentUrl !== lastEmittedUrl) {
			rawSourceUrl = null;
			cropping = false;
			cropSourceUrl = '';
			lastEmittedUrl = currentUrl;
		}
	});

	async function handleUpload(e: Event) {
		const input = e.target as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		uploading = true;
		try {
			const src = await loadFileAsCropSource(file);
			rawSourceUrl = src;
			cropSourceUrl = src;
			cropping = true;
			showGallery = false;
			showAi = false;
			toastStore.show('Geser dan atur foto, lalu ketuk Terapkan Foto.', 'info');
		} catch (err) {
			toastStore.show(err instanceof Error ? err.message : 'Gagal unggah foto.', 'error');
		} finally {
			uploading = false;
			input.value = '';
		}
	}

	function openCropper() {
		const src = rawSourceUrl && currentUrl === lastEmittedUrl ? rawSourceUrl : currentUrl;
		if (!src) return;
		cropSourceUrl = src;
		cropping = true;
		showGallery = false;
		showAi = false;
	}

	export async function applyPendingCrop(): Promise<void> {
		if (!cropping || !cropperRef) return;
		const cropped = await cropperRef.commitCrop();
		if (cropped) {
			lastEmittedUrl = cropped;
			onchange(cropped);
			cropping = false;
		}
	}

	async function handleGenerateAi() {
		const subject = aiSubject.trim() || defaultPrompt.trim();
		if (subject.length < 3) {
			toastStore.show('Tulis deskripsi foto minimal 3 karakter.', 'error');
			return;
		}
		generating = true;
		try {
			const res = await fetch(`/api/sites/${siteId}/generate-image`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ subject, target, style: layoutStyle })
			});
			const data = await res.json().catch(() => null);
			if (!res.ok || !data?.imageUrl) {
				toastStore.show(data?.error || 'Foto belum berhasil dibuat.', 'error');
				return;
			}
			rawSourceUrl = null;
			lastEmittedUrl = data.imageUrl;
			onchange(data.imageUrl);
			showAi = false;
			toastStore.show('Foto baru selesai dibuat dengan Meta AI.', 'success');
		} catch {
			toastStore.show('Koneksi terputus saat membuat foto.', 'error');
		} finally {
			generating = false;
		}
	}
</script>

<div class="space-y-3">
	{#if cropping && cropSourceUrl}
		<ImageCropper
			bind:this={cropperRef}
			sourceUrl={cropSourceUrl}
			{recommendedRatio}
			defaultBg={cropBg}
			onapply={(url) => {
				lastEmittedUrl = url;
				onchange(url);
				cropping = false;
				toastStore.show('Foto berhasil diatur dan diterapkan.', 'success');
			}}
			oncancel={() => {
				cropping = false;
			}}
		/>
	{:else}
		{#if currentUrl}
			<div class="relative flex min-h-[156px] max-h-[224px] items-center justify-center overflow-hidden rounded-xl border border-line bg-tonal">
				<img src={currentUrl} alt="Pratinjau foto" class="max-h-[224px] w-full object-contain" />
				<button
					type="button"
					onclick={openCropper}
					class="absolute bottom-2 right-2 inline-flex min-h-[34px] items-center gap-1.5 rounded-lg bg-[#111419]/85 px-2.5 text-[11px] font-semibold text-white shadow-sm backdrop-blur-sm hover:bg-[#111419]"
				>
					<Crop class="h-3.5 w-3.5" aria-hidden="true" />Potong & Atur
				</button>
			</div>
		{:else}
			<div class="flex aspect-[16/10] max-h-[190px] items-center justify-center rounded-xl border border-dashed border-control bg-tonal text-xs text-ink-muted sm:aspect-[3/2] sm:max-h-none">Belum ada foto</div>
		{/if}

		{#if currentUrl}
			<div class="grid grid-cols-2 gap-2">
				<label class="inline-flex min-h-[40px] cursor-pointer items-center justify-center gap-1.5 rounded-xl border border-control bg-surface px-3 text-xs font-medium text-ink hover:bg-tonal">
					<Upload class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
					<span class="truncate">{uploading ? 'Memproses...' : 'Unggah Foto'}</span>
					<input type="file" accept="image/jpeg,image/png,image/webp" onchange={handleUpload} class="sr-only" />
				</label>

				<button
					type="button"
					onclick={openCropper}
					class="inline-flex min-h-[40px] items-center justify-center gap-1.5 rounded-xl border border-control bg-surface px-3 text-xs font-medium text-ink hover:bg-tonal"
				>
					<Crop class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />Potong & Atur
				</button>

				<button
					type="button"
					onclick={() => {
						showGallery = !showGallery;
						showAi = false;
					}}
					class="inline-flex min-h-[40px] items-center justify-center gap-1.5 rounded-xl border border-line bg-tonal px-3 text-xs font-medium text-ink hover:border-control"
				>
					<ImagePlus class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />Contoh Foto
				</button>

				<button
					type="button"
					onclick={() => {
						aiSubject = defaultPrompt;
						showAi = !showAi;
						showGallery = false;
					}}
					class="inline-flex min-h-[40px] items-center justify-center gap-1.5 rounded-xl border border-accent/40 bg-accent-tint px-3 text-xs font-semibold text-accent-ink hover:border-accent"
				>
					<Sparkles class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />Buat Foto AI
				</button>
			</div>
		{:else}
			<div class="grid grid-cols-2 gap-2">
				<label class="inline-flex min-h-[40px] cursor-pointer items-center justify-center gap-1.5 rounded-xl border border-control bg-surface px-3 text-xs font-medium text-ink hover:bg-tonal">
					<Upload class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
					<span class="truncate">{uploading ? 'Memproses...' : 'Unggah Foto'}</span>
					<input type="file" accept="image/jpeg,image/png,image/webp" onchange={handleUpload} class="sr-only" />
				</label>

				<button
					type="button"
					onclick={() => {
						showGallery = !showGallery;
						showAi = false;
					}}
					class="inline-flex min-h-[40px] items-center justify-center gap-1.5 rounded-xl border border-line bg-tonal px-3 text-xs font-medium text-ink hover:border-control"
				>
					<ImagePlus class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />Contoh Foto
				</button>

				<button
					type="button"
					onclick={() => {
						aiSubject = defaultPrompt;
						showAi = !showAi;
						showGallery = false;
					}}
					class="col-span-2 inline-flex min-h-[40px] w-full items-center justify-center gap-1.5 rounded-xl border border-accent/40 bg-accent-tint px-3 text-xs font-semibold text-accent-ink hover:border-accent"
				>
					<Sparkles class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />Buat Foto dengan AI
				</button>
			</div>
		{/if}

		{#if showAi}
			<div class="space-y-2.5 rounded-xl border border-accent/30 bg-accent-tint/50 p-3">
				<label class="block text-xs font-medium text-ink">
					Deskripsikan foto yang diinginkan
					<input
						type="text"
						bind:value={aiSubject}
						placeholder="Mis. kopi arabika dalam gelas kaca di meja kayu"
						class="mt-1.5 min-h-[40px] w-full rounded-lg border border-control bg-surface px-3 text-xs text-ink"
					/>
				</label>
				<p class="text-[11px] leading-relaxed text-ink-secondary">
					Ilustrasi awal dibuat AI. Disarankan diganti dengan foto asli usahamu sebelum tayang.
				</p>
				<div class="flex justify-end gap-2">
					<button type="button" onclick={() => (showAi = false)} class="min-h-[34px] rounded-lg px-3 text-xs text-ink-secondary">Tutup</button>
					<button type="button" disabled={generating} onclick={handleGenerateAi} class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg bg-accent px-3.5 text-xs font-semibold text-white disabled:opacity-60">
						{#if generating}<Loader2 class="h-3.5 w-3.5 animate-spin" aria-hidden="true" />Membuat...{:else}<Sparkles class="h-3.5 w-3.5" aria-hidden="true" />Buat Foto{/if}
					</button>
				</div>
			</div>
		{/if}

		{#if showGallery}
			<div class="grid grid-cols-2 gap-2 rounded-xl border border-line bg-canvas p-2.5">
				{#each SHOWCASE_GALLERY_IMAGES as img (img.url)}
					<button
						type="button"
						onclick={() => {
							rawSourceUrl = null;
							lastEmittedUrl = img.url;
							onchange(img.url);
							showGallery = false;
						}}
						class="overflow-hidden rounded-lg border text-left {currentUrl === img.url ? 'border-accent ring-2 ring-accent/30' : 'border-line hover:border-control'}"
					>
						<img src={img.url} alt={img.label} class="aspect-[3/2] w-full object-cover" />
						<span class="block truncate px-2 py-1 text-[11px] font-medium text-ink">{img.label}</span>
					</button>
				{/each}
			</div>
		{/if}
	{/if}
</div>
