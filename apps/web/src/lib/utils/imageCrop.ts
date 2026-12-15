import { LAYOUT_DEFAULT_CATALOG, type CatalogStyle, type LayoutId } from '$lib/types/site';

export type CropRatioId = '4:5' | '1:1' | '3:2' | '16:9';
export type CropFitMode = 'cover' | 'contain';
export type CropRotation = 0 | 90 | 180 | 270;

export interface CropRatioOption {
	id: CropRatioId;
	label: string;
	shortLabel: string;
	ratio: number;
	outW: number;
	outH: number;
}

export interface CropState {
	ratioId: CropRatioId;
	fitMode: CropFitMode;
	zoom: number;
	panX: number;
	panY: number;
	rotation: CropRotation;
	bgColor: string;
}

export interface CropMetrics {
	rotW: number;
	rotH: number;
	relW: number;
	relH: number;
	maxPanX: number;
	maxPanY: number;
}

export const CROP_RATIOS: CropRatioOption[] = [
	{ id: '4:5', label: '4:5 Tegak', shortLabel: '4:5', ratio: 4 / 5, outW: 720, outH: 900 },
	{ id: '1:1', label: '1:1 Persegi', shortLabel: '1:1', ratio: 1, outW: 800, outH: 800 },
	{ id: '3:2', label: '3:2 Lebar', shortLabel: '3:2', ratio: 3 / 2, outW: 900, outH: 600 },
	{ id: '16:9', label: '16:9 Banner', shortLabel: '16:9', ratio: 16 / 9, outW: 960, outH: 540 }
];

export const CROP_BG_SWATCHES: Array<{ id: string; label: string }> = [
	{ id: '#ffffff', label: 'Putih' },
	{ id: '#f6f4ef', label: 'Krem' },
	{ id: '#f1f2f4', label: 'Abu Lembut' },
	{ id: '#16191d', label: 'Gelap' }
];

const MAX_UPLOAD_BYTES = 15 * 1024 * 1024;
const MAX_SOURCE_SIDE = 1600;
const MAX_DATA_URL_LENGTH = 360_000;

export function getCropRatioOption(id: CropRatioId): CropRatioOption {
	return CROP_RATIOS.find((item) => item.id === id) ?? CROP_RATIOS[1];
}

export function recommendedCropRatio(
	target: 'hero' | 'product',
	layoutStyle?: string,
	catalogStyle?: CatalogStyle
): CropRatioId {
	if (target === 'hero') {
		if (layoutStyle === 'gallery') return '4:5';
		if (layoutStyle === 'culinary' || layoutStyle === 'export') return '16:9';
		return '3:2';
	}

	const resolved =
		catalogStyle && catalogStyle !== 'auto'
			? catalogStyle
			: (LAYOUT_DEFAULT_CATALOG[layoutStyle as LayoutId] ?? 'grid');

	if (resolved === 'lookbook' || resolved === 'hud') return '4:5';
	if (resolved === 'grid') return '3:2';
	return '1:1';
}

export function defaultCropBg(layoutStyle?: string): string {
	return layoutStyle === 'gallery' ? '#16191d' : '#ffffff';
}

export function computeCropMetrics(
	natW: number,
	natH: number,
	rotation: CropRotation,
	targetAspect: number,
	fitMode: CropFitMode,
	zoom: number
): CropMetrics {
	const w = Math.max(1, natW);
	const h = Math.max(1, natH);
	const rotW = rotation % 180 === 0 ? w : h;
	const rotH = rotation % 180 === 0 ? h : w;
	const imgAspect = rotW / rotH;

	let relW: number;
	let relH: number;
	if (fitMode === 'cover') {
		relW = Math.max(1, imgAspect / targetAspect) * zoom;
		relH = Math.max(1, targetAspect / imgAspect) * zoom;
	} else if (imgAspect >= targetAspect) {
		relW = zoom;
		relH = zoom * (targetAspect / imgAspect);
	} else {
		relH = zoom;
		relW = zoom * (imgAspect / targetAspect);
	}

	return {
		rotW,
		rotH,
		relW,
		relH,
		maxPanX: Math.abs(relW - 1) / 2,
		maxPanY: Math.abs(relH - 1) / 2
	};
}

export function clampPan(
	panX: number,
	panY: number,
	metrics: CropMetrics
): { panX: number; panY: number } {
	return {
		panX: Math.max(-metrics.maxPanX, Math.min(metrics.maxPanX, panX)),
		panY: Math.max(-metrics.maxPanY, Math.min(metrics.maxPanY, panY))
	};
}

export function computeBaseScale(
	rotW: number,
	rotH: number,
	boxW: number,
	boxH: number,
	fitMode: CropFitMode
): number {
	const w = Math.max(1, rotW);
	const h = Math.max(1, rotH);
	return fitMode === 'cover' ? Math.max(boxW / w, boxH / h) : Math.min(boxW / w, boxH / h);
}

export function loadFileAsCropSource(file: File): Promise<string> {
	return new Promise((resolve, reject) => {
		if (!file.type.startsWith('image/')) {
			reject(new Error('Berkas harus berupa gambar (JPG, PNG, atau WebP).'));
			return;
		}
		if (file.size > MAX_UPLOAD_BYTES) {
			reject(new Error('Ukuran berkas maksimal 15 MB.'));
			return;
		}

		const objUrl = URL.createObjectURL(file);
		const img = new Image();
		img.onerror = () => {
			URL.revokeObjectURL(objUrl);
			reject(new Error('Berkas bukan gambar valid.'));
		};
		img.onload = () => {
			URL.revokeObjectURL(objUrl);
			const longest = Math.max(img.naturalWidth || 1, img.naturalHeight || 1);
			const scale = longest > MAX_SOURCE_SIDE ? MAX_SOURCE_SIDE / longest : 1;
			const canvas = document.createElement('canvas');
			canvas.width = Math.max(1, Math.round(img.naturalWidth * scale));
			canvas.height = Math.max(1, Math.round(img.naturalHeight * scale));
			const ctx = canvas.getContext('2d');
			if (!ctx) {
				reject(new Error('Gagal memproses gambar.'));
				return;
			}
			ctx.imageSmoothingEnabled = true;
			ctx.imageSmoothingQuality = 'high';
			ctx.drawImage(img, 0, 0, canvas.width, canvas.height);

			const webp = canvas.toDataURL('image/webp', 0.9);
			if (webp.startsWith('data:image/webp')) {
				resolve(webp);
				return;
			}
			if (file.type === 'image/png') {
				resolve(canvas.toDataURL('image/png'));
				return;
			}
			resolve(canvas.toDataURL('image/jpeg', 0.9));
		};
		img.src = objUrl;
	});
}

function loadImageElement(sourceUrl: string): Promise<HTMLImageElement> {
	return new Promise((resolve, reject) => {
		const img = new Image();
		if (/^https?:\/\//i.test(sourceUrl)) {
			img.crossOrigin = 'anonymous';
		}
		img.onerror = () =>
			reject(new Error('Foto tidak dapat dimuat untuk dipotong. Unggah ulang dari perangkatmu.'));
		img.onload = () => resolve(img);
		img.src = sourceUrl;
	});
}

export async function renderCroppedDataUrl(sourceUrl: string, state: CropState): Promise<string> {
	const img = await loadImageElement(sourceUrl);
	const { outW, outH, ratio } = getCropRatioOption(state.ratioId);
	const metrics = computeCropMetrics(
		img.naturalWidth,
		img.naturalHeight,
		state.rotation,
		ratio,
		state.fitMode,
		state.zoom
	);
	const { panX, panY } = clampPan(state.panX, state.panY, metrics);
	const baseScale = computeBaseScale(metrics.rotW, metrics.rotH, outW, outH, state.fitMode);

	const canvas = document.createElement('canvas');
	canvas.width = outW;
	canvas.height = outH;
	const ctx = canvas.getContext('2d');
	if (!ctx) {
		throw new Error('Gagal menyiapkan kanvas pemotongan foto.');
	}

	// Fill backdrop before drawing so transparent cutouts stay clean on JPEG fallback
	ctx.fillStyle = state.fitMode === 'contain' ? state.bgColor : '#ffffff';
	ctx.fillRect(0, 0, outW, outH);

	ctx.save();
	ctx.translate(outW / 2 + panX * outW, outH / 2 + panY * outH);
	ctx.rotate((state.rotation * Math.PI) / 180);
	const drawW = img.naturalWidth * baseScale * state.zoom;
	const drawH = img.naturalHeight * baseScale * state.zoom;
	ctx.imageSmoothingEnabled = true;
	ctx.imageSmoothingQuality = 'high';
	ctx.drawImage(img, -drawW / 2, -drawH / 2, drawW, drawH);
	ctx.restore();

	const mimes: Array<'image/webp' | 'image/jpeg'> = ['image/webp', 'image/jpeg'];
	const qualities = [0.82, 0.72, 0.62, 0.5];

	try {
		for (const mime of mimes) {
			for (const quality of qualities) {
				const out = canvas.toDataURL(mime, quality);
				if (out.startsWith(`data:${mime}`) && out.length <= MAX_DATA_URL_LENGTH) {
					return out;
				}
			}
		}
		throw new Error('Ukuran hasil potongan terlalu besar. Perkecil foto atau coba ulang.');
	} catch (err) {
		if (err instanceof DOMException && err.name === 'SecurityError') {
			throw new Error(
				'Foto dari tautan luar tidak dapat dipotong langsung. Unggah ulang berkas foto dari perangkatmu.'
			);
		}
		throw err;
	}
}
