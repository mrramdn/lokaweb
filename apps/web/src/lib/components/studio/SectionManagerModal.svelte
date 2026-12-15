<script lang="ts">
	import { ArrowDown, ArrowUp, Eye, EyeOff, Pencil } from 'lucide-svelte';
	import { SECTION_LABELS, type SectionType, type SiteSpec } from '$lib/types/site';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';

	interface Props {
		open: boolean;
		spec: SiteSpec;
		onclose: () => void;
		oneditsection: (type: SectionType) => void;
		onmutate: (fn: (draft: SiteSpec) => void, label?: string, saveVersion?: boolean) => void;
	}

	let { open, spec, onclose, oneditsection, onmutate }: Props = $props();

	const OPTIONAL_TYPES: SectionType[] = ['highlights', 'trust', 'testimonials', 'faq', 'rfq'];

	function moveSection(idx: number, delta: -1 | 1) {
		const target = idx + delta;
		if (target < 0 || target >= spec.sections.length) return;
		onmutate(
			(d) => {
				const next = [...d.sections];
				const [moved] = next.splice(idx, 1);
				next.splice(target, 0, moved);
				d.sections = next;
			},
			'Urutan bagian diubah',
			true
		);
	}
</script>

<ModalDialog
	{open}
	title="Atur Bagian Halaman"
	subtitle="Nyalakan bagian tambahan yang dibutuhkan, atur urutan, atau langsung ubah isinya."
	size="md"
	{onclose}
>
	<ul class="space-y-2">
		{#each spec.sections as sec, idx (sec.id)}
			{@const isOptional = OPTIONAL_TYPES.includes(sec.type)}
			<li class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-line bg-canvas px-3 py-2.5 sm:flex-nowrap">
				<div class="flex min-w-0 flex-1 items-center gap-2">
					<span class="truncate text-sm font-medium {sec.visible ? 'text-ink' : 'text-ink-muted line-through'}">
						{SECTION_LABELS[sec.type]}
					</span>
					{#if !isOptional}
						<span class="shrink-0 rounded-full bg-tonal px-2 py-0.5 text-[10px] font-semibold text-ink-secondary">
							Utama
						</span>
					{/if}
				</div>

				<div class="flex shrink-0 items-center gap-1">
					<button
						type="button"
						disabled={idx === 0}
						onclick={() => moveSection(idx, -1)}
						aria-label="Pindahkan {SECTION_LABELS[sec.type]} ke atas"
						title="Naikkan"
						class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line bg-surface text-ink-muted hover:text-ink disabled:opacity-30"
					>
						<ArrowUp class="h-3.5 w-3.5" aria-hidden="true" />
					</button>
					<button
						type="button"
						disabled={idx === spec.sections.length - 1}
						onclick={() => moveSection(idx, 1)}
						aria-label="Pindahkan {SECTION_LABELS[sec.type]} ke bawah"
						title="Turunkan"
						class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line bg-surface text-ink-muted hover:text-ink disabled:opacity-30"
					>
						<ArrowDown class="h-3.5 w-3.5" aria-hidden="true" />
					</button>
					{#if isOptional}
						<button
							type="button"
							onclick={() =>
								onmutate(
									(d) => {
										d.sections[idx].visible = !d.sections[idx].visible;
									},
									sec.visible ? `Bagian ${SECTION_LABELS[sec.type]} disembunyikan` : `Bagian ${SECTION_LABELS[sec.type]} ditampilkan`,
									true
								)}
							aria-pressed={sec.visible}
							aria-label={sec.visible ? `Sembunyikan ${SECTION_LABELS[sec.type]}` : `Tampilkan ${SECTION_LABELS[sec.type]}`}
							class="inline-flex h-9 items-center gap-1 rounded-lg px-2.5 text-xs font-medium {sec.visible ? 'bg-success-bg text-success' : 'border border-line bg-surface text-ink-muted'}"
						>
							{#if sec.visible}
								<Eye class="h-3.5 w-3.5" aria-hidden="true" />Tampil
							{:else}
								<EyeOff class="h-3.5 w-3.5" aria-hidden="true" />Mati
							{/if}
						</button>
					{/if}
					<button
						type="button"
						onclick={() => {
							onclose();
							oneditsection(sec.type);
						}}
						aria-label="Ubah {SECTION_LABELS[sec.type]}"
						class="inline-flex h-9 items-center gap-1.5 rounded-lg border border-control bg-surface px-3 text-xs font-semibold text-ink hover:bg-tonal"
					>
						<Pencil class="h-3.5 w-3.5" aria-hidden="true" />Ubah
					</button>
				</div>
			</li>
		{/each}
	</ul>

	{#snippet footer()}
		<button
			type="button"
			onclick={onclose}
			class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white hover:bg-accent-hover"
		>
			Selesai
		</button>
	{/snippet}
</ModalDialog>
