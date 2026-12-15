<script lang="ts">
	import { Globe } from 'lucide-svelte';
</script>

<footer class="border-t border-line bg-surface">
	<div class="mx-auto max-w-6xl px-4 py-14 sm:px-6">
		<div class="grid grid-cols-1 gap-10 md:grid-cols-4">
			<div class="md:col-span-2">
				<span class="inline-flex items-center gap-2.5 text-ink">
					<span class="inline-flex h-8 w-8 items-center justify-center rounded-xl bg-accent text-white">
						<Globe class="h-4 w-4" aria-hidden="true" />
					</span>
					<span class="text-lg font-semibold tracking-tight">LokaWeb</span>
				</span>
				<p class="mt-3 max-w-md text-[15px] leading-relaxed text-ink-secondary">
					Website profesional yang mudah digunakan untuk UMKM, penyedia jasa, dan eksportir Indonesia. Tanpa coding, tanpa ribet teknis.
				</p>
				<p class="mt-4 text-xs text-ink-muted">
					Web Application Competition Techcomfest 2027 · Sub-Tema 2: Economy &amp; Digital Empowerment (SDG 8). Dibangun dengan Rust (Axum + SQLx PostgreSQL) dan SvelteKit 2 (Svelte 5).
				</p>
			</div>

			<div>
				<h3 class="text-sm font-semibold text-ink">Menu</h3>
				<ul class="mt-3 space-y-2.5 text-sm text-ink-secondary">
					<li><a href="/mulai" class="hover:text-ink">Buat Website Gratis</a></li>
					<li><a href="/desain" class="hover:text-ink">Koleksi Desain</a></li>
					<li><a href="/dashboard" class="hover:text-ink">Dasbor &amp; Pesanan</a></li>
					<li><a href="/#harga" class="hover:text-ink">Paket Biaya</a></li>
				</ul>
			</div>

			<div>
				<h3 class="text-sm font-semibold text-ink">Contoh Situs Live</h3>
				<ul class="mt-3 space-y-2.5 text-sm text-ink-secondary">
					<li><a href="/s/kopi-gayo-nusantara" class="hover:text-ink">Kopi Gayo Nusantara</a></li>
					<li><a href="/s/rempah-maluku-jaya" class="hover:text-ink">Nusantara Spice Export</a></li>
					<li><a href="/s/dapur-kue-sari" class="hover:text-ink">Dapur Kue Sari</a></li>
					<li><a href="/s/kilau-shoe-care" class="hover:text-ink">Kilau Shoe Care</a></li>
				</ul>
			</div>
		</div>

		<div class="mt-10 flex flex-col items-start justify-between gap-3 border-t border-line pt-6 text-xs text-ink-muted sm:flex-row sm:items-center">
			<p>&copy; 2026 LokaWeb. Seluruh contoh usaha demo bersifat ilustratif.</p>
			<p>Nomor WhatsApp dan alamat tidak pernah dikirim ke layanan AI eksternal.</p>
		</div>
	</div>
</footer>
