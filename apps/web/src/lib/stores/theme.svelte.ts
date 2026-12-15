export type ThemePref = 'light' | 'dark' | 'system';

class ThemeStore {
	pref = $state<ThemePref>('light');
	resolved = $state<'light' | 'dark'>('light');

	init() {
		if (typeof window === 'undefined') return;
		try {
			const stored = localStorage.getItem('lokaweb-theme');
			if (stored === 'light' || stored === 'dark' || stored === 'system') {
				this.pref = stored;
			}
		} catch {
			// ignore storage failure
		}
		this.apply();

		window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
			if (this.pref === 'system') this.apply();
		});
	}

	set(next: ThemePref) {
		this.pref = next;
		if (typeof window !== 'undefined') {
			try {
				localStorage.setItem('lokaweb-theme', next);
			} catch {
				// ignore
			}
		}
		this.apply();
	}

	toggle() {
		this.set(this.resolved === 'dark' ? 'light' : 'dark');
	}

	private apply() {
		if (typeof window === 'undefined') return;
		const nextResolved: 'light' | 'dark' =
			this.pref === 'system'
				? window.matchMedia('(prefers-color-scheme: dark)').matches
					? 'dark'
					: 'light'
				: this.pref;
		this.resolved = nextResolved;
		document.documentElement.dataset.theme = nextResolved;
		const meta = document.querySelector('meta[name="color-scheme"]');
		if (meta) meta.setAttribute('content', nextResolved);
	}
}

export const themeStore = new ThemeStore();
