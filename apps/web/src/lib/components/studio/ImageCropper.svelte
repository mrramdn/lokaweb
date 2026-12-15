<script lang="ts">
	import { Loader2, RotateCcw, RotateCw, ZoomIn, ZoomOut } from 'lucide-svelte';
	import {
		CROP_BG_SWATCHES,
		CROP_RATIOS,
		clampPan,
		computeBaseScale,
		computeCropMetrics,
		getCropRatioOption,
		renderCroppedDataUrl,
		type CropFitMode,
		type CropRatioId,
		type CropRotation
	} from '$lib/utils/imageCrop';
	import { toastStore } from '$lib/stores/toast.svelte';

	interface Props {
		sourceUrl: string;
		recommendedRatio: CropRatioId;
		defaultBg?: string;
		onapply: (croppedDataUrl: string) => void;
		oncancel: () => void;
	}

	let {
		sourceUrl,
		recommendedRatio,
		defaultBg = '#ffffff',
		onapply,
		oncancel
	}: Props = $props();

	let ratioId = $state<CropRatioId>('1:1');
	let fitMode = $state<CropFitMode>('cover');
	let zoom = $state(1);
	let panX = $state(0);
	let panY = $state(0);
	let rotation = $state<CropRotation>(0);
	let bgColor = $state('#ffffff');

	let natW = $state(0);
	let natH = $state(0);
	let loadError = $state('');
	let applying = $state(false);

	let stageW = $state(0);
	let stageH = $state(0);

	let dragging = $state(false);
	let startX = 0;
	let startY = 0;
	let startPanX = 0;
	let startPanY = 0;
	let initializedFor = '';

	const frameSizeClass: Record<CropRatioId, string> = {
		'4:5': 'aspect-[4/5] w-[176px] sm:w-[192px]',
		'1:1': 'aspect-square w-[200px] sm:w-[216px]',
		'3:2': 'aspect-[3/2] w-full max-w-[272px]',
		'16:9': 'aspect-video w-full max-w-[280px]'
	};

	let ratioOpt = $derived(getCropRatioOption(ratioId));
	let minZoom = $derived(fitMode === 'contain' ? 0.7 : 1);
	let metrics = $derived(
		computeCropMetrics(natW || 1, natH || 1, rotation, ratioOpt.ratio, fitMode, zoom)
	);
	let previewBaseScale = $derived(
		stageW > 0 && stageH > 0
			? computeBaseScale(metrics.rotW, metrics.rotH, stageW, stageH, fitMode)
			: 1
	);
	let imgStyle = $derived(
		`width: ${(natW || 1) * previewBaseScale * zoom}px; ` +
			`height: ${(natH || 1) * previewBaseScale * zoom}px; ` +
			`transform: translate(calc(-50% + ${panX * stageW}px), calc(-50% + ${panY * stageH}px)) rotate(${rotation}deg); ` +
			`transform-origin: center center;`
	);

	$effect(() => {
		if (sourceUrl && sourceUrl !== initializedFor) {
			initializedFor = sourceUrl;
			ratioId = recommendedRatio;
			fitMode = 'cover';
			zoom = 1;
			panX = 0;
			panY = 0;
			rotation = 0;
			bgColor = defaultBg;
			natW = 0;
			natH = 0;
			loadError = '';
		}
	});

	function reclamp(
		nextRatio: CropRatioId = ratioId,
		nextFit: CropFitMode = fitMode,
		nextZoom: number = zoom,
		nextRotation: CropRotation = rotation
	) {
		const nextMin = nextFit === 'contain' ? 0.7 : 1;
		const clampedZoom = Math.max(nextMin, Math.min(3, nextZoom));
		const nextMetrics = computeCropMetrics(
			natW || 1,
			natH || 1,
			nextRotation,
			getCropRatioOption(nextRatio).ratio,
			nextFit,
			clampedZoom
		);
		const clamped = clampPan(panX, panY, nextMetrics);
		zoom = clampedZoom;
		panX = clamped.panX;
		panY = clamped.panY;
	}

	function selectRatio(next: CropRatioId) {
		ratioId = next;
		reclamp(next, fitMode, zoom, rotation);
	}

	function selectFitMode(next: CropFitMode) {
		fitMode = next;
		const nextZoom = next === 'cover' ? Math.max(1, zoom) : 1;
		if (next === 'contain') {
			panX = 0;
			panY = 0;
		}
		reclamp(ratioId, next, nextZoom, rotation);
	}

	function handleRotate() {
		const next = ((rotation + 90) % 360) as CropRotation;
		rotation = next;
		reclamp(ratioId, fitMode, zoom, next);
	}

	function handleReset() {
		ratioId = recommendedRatio;
		fitMode = 'cover';
		zoom = 1;
		panX = 0;
		panY = 0;
		rotation = 0;
		bgColor = defaultBg;
	}

	function nudgeZoom(delta: number) {
		reclamp(ratioId, fitMode, Number((zoom + delta).toFixed(2)), rotation);
	}

	function handlePointerDown(e: PointerEvent) {
		if (e.button === 2 || loadError || natW === 0) return;
		dragging = true;
		startX = e.clientX;
		startY = e.clientY;
		startPanX = panX;
		startPanY = panY;
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
	}

	function handlePointerMove(e: PointerEvent) {
		if (!dragging || stageW <= 0 || stageH <= 0) return;
		const dx = (e.clientX - startX) / stageW;
		const dy = (e.clientY - startY) / stageH;
		const clamped = clampPan(startPanX + dx, startPanY + dy, metrics);
		panX = clamped.panX;
		panY = clamped.panY;
	}

	function handlePointerUp(e: PointerEvent) {
		if (!dragging) return;
		dragging = false;
		try {
			(e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
		} catch {
			// Ignore if pointer capture already released
		}
	}

	function handleWheel(e: WheelEvent) {
		if (loadError || natW === 0) return;
		e.preventDefault();
		const nextZoom = zoom - e.deltaY * 0.0015;
		reclamp(ratioId, fitMode, nextZoom, rotation);
	}

	function handleKeyDown(e: KeyboardEvent) {
		if (loadError || natW === 0) return;
		const step = 0.03;
		let nextX = panX;
		let nextY = panY;
		if (e.key === 'ArrowLeft') nextX -= step;
		else if (e.key === 'ArrowRight') nextX += step;
		else if (e.key === 'ArrowUp') nextY -= step;
		else if (e.key === 'ArrowDown') nextY += step;
		else return;
		e.preventDefault();
		const clamped = clampPan(nextX, nextY, metrics);
		panX = clamped.panX;
		panY = clamped.panY;
	}

	export async function commitCrop(): Promise<string | null> {
		if (loadError || natW === 0) return null;
		applying = true;
		try {
			return await renderCroppedDataUrl(sourceUrl, {
				ratioId,
				fitMode,
				zoom,
				panX,
				panY,
				rotation,
				bgColor
			});
		} catch (err) {
			toastStore.show(err instanceof Error ? err.message : 'Gagal memotong foto.', 'error');
			return null;
		} finally {
			applying = false;
		}
	}

	async function handleApplyClick() {
		const url = await commitCrop();
		if (url) onapply(url);
	}
</script>

<div class="space-y-3 rounded-xl border border-line bg-canvas p-3">
	<div class="flex items-center justify-between gap-2">
		<p class="text-xs font-semibold text-ink">Potong & Atur Foto</p>
		<div class="flex items-center gap-1.5">
			<button
				type="button"
				onclick={handleRotate}
				disabled={Boolean(loadError) || natW === 0}
				class="inline-flex min-h-[34px] items-center gap-1 rounded-lg border border-control bg-surface px-2.5 text-[11px] font-medium text-ink hover:bg-tonal disabled:opacity-50"
				aria-label="Putar foto 90 derajat"
			>
				<RotateCw class="h-3.5 w-3.5" aria-hidden="true" />Putar
			</button>
			<button
				type="button"
				onclick={handleReset}
				disabled={Boolean(loadError) || natW === 0}
				class="inline-flex min-h-[34px] items-center gap-1 rounded-lg border border-line bg-tonal px-2.5 text-[11px] font-medium text-ink-secondary hover:text-ink disabled:opacity-50"
				aria-label="Atur ulang posisi foto"
			>
				<RotateCcw class="h-3.5 w-3.5" aria-hidden="true" />Reset
			</button>
		</div>
	</div>

	<div class="flex items-center justify-center rounded-xl border border-line bg-[#111419] p-2.5">
		{#if loadError}
			<div class="px-3 py-8 text-center text-xs leading-relaxed text-[#f1f4f8]/80">
				{loadError}
			</div>
		{:else}
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
			<div
				role="application"
				tabindex="0"
				aria-label="Area atur posisi foto. Gunakan tombol panah untuk menggeser."
				bind:clientWidth={stageW}
				bind:clientHeight={stageH}
				onpointerdown={handlePointerDown}
				onpointermove={handlePointerMove}
				onpointerup={handlePointerUp}
				onpointercancel={handlePointerUp}
				onwheel={handleWheel}
				onkeydown={handleKeyDown}
				style="background: {fitMode === 'contain' ? bgColor : '#1b1f26'};"
				class="relative touch-none overflow-hidden rounded-lg border border-white/25 outline-none focus-visible:ring-2 focus-visible:ring-accent {frameSizeClass[ratioId]} {dragging
					? 'cursor-grabbing'
					: 'cursor-grab'}"
			>
				<img
					src={sourceUrl}
					alt="Atur bingkai foto"
					draggable={false}
					onload={(e) => {
						const el = e.currentTarget as HTMLImageElement;
						natW = el.naturalWidth || 1;
						natH = el.naturalHeight || 1;
						loadError = '';
						reclamp();
					}}
					onerror={() => {
						loadError =
							'Foto dari tautan luar tidak dapat dimuat di pemotong. Unggah ulang berkas foto dari perangkatmu.';
					}}
					style={imgStyle}
					class="pointer-events-none absolute left-1/2 top-1/2 max-h-none max-w-none select-none {natW === 0
						? 'opacity-0'
						: 'opacity-100'}"
				/>

				<!-- 3x3 rule-of-thirds overlay -->
				<div
					aria-hidden="true"
					class="pointer-events-none absolute inset-0 transition-opacity duration-150 {dragging
						? 'opacity-90'
						: 'opacity-35'}"
				>
					<div class="absolute inset-y-0 left-1/3 w-px bg-white/75"></div>
					<div class="absolute inset-y-0 left-2/3 w-px bg-white/75"></div>
					<div class="absolute inset-x-0 top-1/3 h-px bg-white/75"></div>
					<div class="absolute inset-x-0 top-2/3 h-px bg-white/75"></div>
				</div>

				{#if !dragging && natW > 0}
					<div
						aria-hidden="true"
						class="pointer-events-none absolute inset-x-2 bottom-2 flex justify-center"
					>
						<span class="rounded-full bg-[#111419]/75 px-2.5 py-0.5 text-[10px] font-medium text-white">
							Geser untuk atur posisi
						</span>
					</div>
				{/if}
			</div>
		{/if}
	</div>

	<div class="grid grid-cols-4 gap-1.5" role="group" aria-label="Pilih rasio bingkai foto">
		{#each CROP_RATIOS as r (r.id)}
			{@const active = ratioId === r.id}
			{@const isRec = recommendedRatio === r.id}
			<button
				type="button"
				onclick={() => selectRatio(r.id)}
				aria-pressed={active}
				title={isRec ? `${r.label} (disarankan untuk desain ini)` : r.label}
				class="inline-flex min-h-[34px] items-center justify-center gap-1 rounded-lg border px-1.5 text-[11px] font-semibold transition-colors {active
					? 'border-accent bg-accent text-white'
					: 'border-control bg-surface text-ink-secondary hover:text-ink'}"
			>
				<span>{r.shortLabel}</span>
				{#if isRec}
					<span
						aria-hidden="true"
						class="h-1.5 w-1.5 shrink-0 rounded-full {active ? 'bg-white' : 'bg-accent'}"
					></span>
				{/if}
			</button>
		{/each}
	</div>

	<div class="grid grid-cols-2 gap-1.5" role="group" aria-label="Pilih mode tampilan foto">
		<button
			type="button"
			onclick={() => selectFitMode('cover')}
			aria-pressed={fitMode === 'cover'}
			class="min-h-[34px] rounded-lg border px-2 text-[11px] font-semibold transition-colors {fitMode === 'cover'
				? 'border-accent bg-accent text-white'
				: 'border-control bg-surface text-ink-secondary hover:text-ink'}"
		>
			Isi Penuh
		</button>
		<button
			type="button"
			onclick={() => selectFitMode('contain')}
			aria-pressed={fitMode === 'contain'}
			class="min-h-[34px] rounded-lg border px-2 text-[11px] font-semibold transition-colors {fitMode === 'contain'
				? 'border-accent bg-accent text-white'
				: 'border-control bg-surface text-ink-secondary hover:text-ink'}"
		>
			Pas Utuh
		</button>
	</div>

	{#if fitMode === 'contain'}
		<div class="flex items-center justify-between gap-2 rounded-lg border border-line bg-surface px-2.5 py-1.5">
			<span class="text-[11px] font-medium text-ink-secondary">Latar</span>
			<div class="flex items-center gap-2" role="group" aria-label="Pilih warna latar bingkai">
				{#each CROP_BG_SWATCHES as sw (sw.id)}
					{@const activeBg = bgColor === sw.id}
					<button
						type="button"
						onclick={() => (bgColor = sw.id)}
						aria-label={`Latar ${sw.label}`}
						aria-pressed={activeBg}
						title={sw.label}
						style="background: {sw.id};"
						class="h-6 w-6 rounded-full border border-control transition-transform {activeBg
							? 'scale-105 ring-2 ring-accent ring-offset-2 ring-offset-surface'
							: 'hover:scale-105'}"
					></button>
				{/each}
			</div>
		</div>
	{/if}

	<div class="flex items-center gap-2">
		<button
			type="button"
			onclick={() => nudgeZoom(-0.1)}
			disabled={Boolean(loadError) || natW === 0 || zoom <= minZoom}
			aria-label="Perkecil foto"
			class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-control bg-surface text-ink hover:bg-tonal disabled:opacity-40"
		>
			<ZoomOut class="h-3.5 w-3.5" aria-hidden="true" />
		</button>
		<input
			type="range"
			min={minZoom}
			max="3"
			step="0.02"
			value={zoom}
			oninput={(e) => reclamp(ratioId, fitMode, Number(e.currentTarget.value), rotation)}
			disabled={Boolean(loadError) || natW === 0}
			aria-label="Perbesar foto"
			class="h-1.5 flex-1 cursor-pointer accent-[var(--accent)] disabled:opacity-40"
		/>
		<button
			type="button"
			onclick={() => nudgeZoom(0.1)}
			disabled={Boolean(loadError) || natW === 0 || zoom >= 3}
			aria-label="Perbesar foto"
			class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-control bg-surface text-ink hover:bg-tonal disabled:opacity-40"
		>
			<ZoomIn class="h-3.5 w-3.5" aria-hidden="true" />
		</button>
		<span class="tabular-nums w-10 shrink-0 text-right text-[11px] font-medium text-ink-secondary">
			{Math.round(zoom * 100)}%
		</span>
	</div>

	<div class="flex items-center justify-end gap-2 pt-0.5">
		<button
			type="button"
			onclick={oncancel}
			class="min-h-[40px] rounded-xl border border-control bg-surface px-3.5 text-xs font-medium text-ink hover:bg-tonal"
		>
			Batal
		</button>
		<button
			type="button"
			disabled={applying || Boolean(loadError) || natW === 0}
			onclick={handleApplyClick}
			class="inline-flex min-h-[40px] items-center justify-center gap-1.5 rounded-xl bg-accent px-4 text-xs font-semibold text-white hover:bg-accent-hover disabled:opacity-50"
		>
			{#if applying}
				<Loader2 class="h-3.5 w-3.5 animate-spin" aria-hidden="true" />Menerapkan...
			{:else}
				Terapkan Foto
			{/if}
		</button>
	</div>
</div>
