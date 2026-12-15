<script lang="ts">
	import {
		FULFILLMENT_LABELS,
		LAYOUT_LABELS,
		MODE_LABELS,
		PAYMENT_LABELS,
		SITE_PALETTES,
		type BusinessMode,
		type FontPairing,
		type FulfillmentMethod,
		type LayoutId,
		type PaymentMethod,
		type SiteSpec
	} from '$lib/types/site';

	interface Props {
		spec: SiteSpec;
		onmutate: (fn: (draft: SiteSpec) => void, label?: string, saveVersion?: boolean) => void;
	}

	let { spec, onmutate }: Props = $props();

	function togglePay(m: PaymentMethod) {
		onmutate((d) => {
			if (d.business.payment.includes(m) && d.business.payment.length > 1) d.business.payment = d.business.payment.filter((x) => x !== m);
			else if (!d.business.payment.includes(m)) d.business.payment = [...d.business.payment, m];
		});
	}

	function toggleFulfill(f: FulfillmentMethod) {
		onmutate((d) => {
			if (d.business.fulfillment.includes(f) && d.business.fulfillment.length > 1) d.business.fulfillment = d.business.fulfillment.filter((x) => x !== f);
			else if (!d.business.fulfillment.includes(f)) d.business.fulfillment = [...d.business.fulfillment, f];
		});
	}
</script>

<div class="space-y-6">
	<div>
		<p class="mb-2 text-xs font-semibold uppercase tracking-wider text-ink-muted">Struktur Desain</p>
		<div class="grid grid-cols-2 gap-2">
			{#each Object.entries(LAYOUT_LABELS) as [id, label]}
				<button
					type="button"
					onclick={() => onmutate((d) => (d.design.layoutId = id as LayoutId), `Tata letak diubah ke ${label}`, true)}
					class="min-h-[44px] rounded-xl border px-3 py-2 text-left text-xs font-medium {spec.design.layoutId === id ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink hover:border-control'}"
				>
					{label}
				</button>
			{/each}
		</div>
	</div>

	<div>
		<p class="mb-2 text-xs font-semibold uppercase tracking-wider text-ink-muted">Palet Warna</p>
		<div class="space-y-2">
			{#each SITE_PALETTES as pal (pal.id)}
				<button
					type="button"
					onclick={() => onmutate((d) => (d.design.paletteId = pal.id), `Palet warna ${pal.name}`, true)}
					class="flex w-full items-center gap-3 rounded-xl border p-2.5 text-left {spec.design.paletteId === pal.id ? 'border-accent bg-accent-tint/50' : 'border-line bg-surface hover:border-control'}"
				>
					<div class="flex shrink-0 overflow-hidden rounded-lg border border-line">
						<span class="h-7 w-5" style="background: {pal.primary};"></span>
						<span class="h-7 w-4" style="background: {pal.accent};"></span>
						<span class="h-7 w-4" style="background: {pal.surfaceAlt};"></span>
					</div>
					<div class="min-w-0">
						<p class="text-xs font-semibold text-ink">{pal.name}</p>
						<p class="truncate text-[11px] text-ink-muted">{pal.desc}</p>
					</div>
				</button>
			{/each}
		</div>
	</div>

	<label class="block text-xs font-semibold uppercase tracking-wider text-ink-muted">Pasangan Huruf
		<select value={spec.design.fontPairing} onchange={(e) => onmutate((d) => (d.design.fontPairing = e.currentTarget.value as FontPairing))} class="mt-2 min-h-[44px] w-full rounded-xl border border-control bg-surface px-3 text-sm font-normal normal-case tracking-normal text-ink">
			<option value="editorial">Editorial (Newsreader + Plus Jakarta)</option>
			<option value="modern">Modern Bersih (DM Sans)</option>
			<option value="warm">Hangat (Fraunces + Plus Jakarta)</option>
		</select>
	</label>

	<label class="block border-t border-line pt-4 text-xs font-semibold uppercase tracking-wider text-ink-muted">Mode Website
		<select value={spec.business.mode} onchange={(e) => onmutate((d) => { const m = e.currentTarget.value as BusinessMode; d.business.mode = m; if (m === 'export_b2b') { d.business.bilingual = true; const r = d.sections.find((s) => s.type === 'rfq'); if (r) r.visible = true; } })} class="mt-2 min-h-[44px] w-full rounded-xl border border-control bg-surface px-3 text-sm font-normal normal-case tracking-normal text-ink">
			{#each Object.entries(MODE_LABELS) as [k, lbl]}<option value={k}>{lbl}</option>{/each}
		</select>
	</label>

	<label class="flex cursor-pointer items-center gap-2.5 rounded-xl border border-line bg-surface p-3 text-sm text-ink">
		<input type="checkbox" checked={spec.business.bilingual} onchange={(e) => onmutate((d) => (d.business.bilingual = e.currentTarget.checked))} class="h-4 w-4 accent-[var(--accent)]" />
		Aktifkan bahasa ID / EN
	</label>

	<div class="space-y-3 border-t border-line pt-4">
		<p class="text-xs font-semibold uppercase tracking-wider text-ink-muted">Pembayaran</p>
		<div class="flex flex-wrap gap-2">
			{#each Object.entries(PAYMENT_LABELS) as [k, lbl]}
				{@const pm = k as PaymentMethod}
				<label class="inline-flex min-h-[38px] cursor-pointer items-center gap-2 rounded-lg border px-3 text-xs font-medium {spec.business.payment.includes(pm) ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink'}">
					<input type="checkbox" checked={spec.business.payment.includes(pm)} onchange={() => togglePay(pm)} class="accent-[var(--accent)]" />{lbl}
				</label>
			{/each}
		</div>
		<p class="pt-1 text-xs font-semibold uppercase tracking-wider text-ink-muted">Pengiriman</p>
		<div class="flex flex-wrap gap-2">
			{#each Object.entries(FULFILLMENT_LABELS) as [k, lbl]}
				{@const fm = k as FulfillmentMethod}
				<label class="inline-flex min-h-[38px] cursor-pointer items-center gap-2 rounded-lg border px-3 text-xs font-medium {spec.business.fulfillment.includes(fm) ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink'}">
					<input type="checkbox" checked={spec.business.fulfillment.includes(fm)} onchange={() => toggleFulfill(fm)} class="accent-[var(--accent)]" />{lbl}
				</label>
			{/each}
		</div>
	</div>
</div>
