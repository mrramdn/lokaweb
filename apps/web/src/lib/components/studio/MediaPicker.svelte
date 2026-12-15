<script lang="ts">
	import { ImagePlus, Loader2, Sparkles, Upload } from 'lucide-svelte';
	import { SHOWCASE_GALLERY_IMAGES } from '$lib/types/site';
	import { toastStore } from '$lib/stores/toast.svelte';

	interface Props {
		siteId: string;
		target: 'hero' | 'product';
		currentUrl: string;
		defaultPrompt: string;
		layoutStyle?: string;
		onchange: (url: string) => void;
	}

	let { siteId, target, currentUrl, defaultPrompt, layoutStyle = 'editorial', onchange }: Props = $props();
	let showGallery = $state(false);
	let showAi = $state(false);
	let aiSubject = $state('');
	let generating = $state(false);
	let uploading = $state(false);

	function compressImage(file: File): Promise<string> {
		return new Promise((resolve, reject) => {
			const reader = new FileReader();
			reader.onerror = () => reject(new Error('Gagal membaca berkas.'));
			reader.onload = () => {
				const img = new Image();
				img.onerror = () => reject(new Error('Berkas bukan gambar valid.'));
				img.onload = () => {
					const maxW = 800;
					const scale = img.width > maxW ? maxW / img.width : 1;
					const canvas = document.createElement('canvas');
					canvas.width = Math.round(img.width * scale);
					canvas.height = Math.round(img.height * scale);
					const ctx = canvas.getContext('2d');
					if (!ctx) return reject(new Error('Gagal memproses gambar.'));
					ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
					const webp = canvas.toDataURL('image/webp', 0.78);
					resolve(webp.startsWith('data:image/webp') ? webp : canvas.toDataURL('image/jpeg', 0.78));
				};
				img.src = String(reader.result);
			};
			reader.readAsDataURL(file);
		});
	}

	async function handleUpload(e: Event) {
		const input = e.target as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		uploading = true;
		try {
			const url = await compressImage(file);
			onchange(url);
			toastStore.show('Foto berhasil diunggah & dioptimalkan.', 'success');
		} catch (err) {
			toastStore.show(err instanceof Error ? err.message : 'Gagal unggah foto.', 'error');
		} finally {
			uploading = false;
			input.value = '';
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
	{#if currentUrl}
		<div class="overflow-hidden rounded-xl border border-line bg-tonal">
			<img src={currentUrl} alt="Pratinjau foto" class="aspect-[16/10] max-h-[190px] w-full object-cover sm:aspect-[3/2] sm:max-h-none" />
		</div>
	{:else}
		<div class="flex aspect-[16/10] max-h-[190px] items-center justify-center rounded-xl border border-dashed border-control bg-tonal text-xs text-ink-muted sm:aspect-[3/2] sm:max-h-none">Belum ada foto</div>
	{/if}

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
</div>
