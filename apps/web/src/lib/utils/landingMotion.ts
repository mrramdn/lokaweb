/**
 * Initializes GSAP ScrollTrigger choreography for the LokaWeb landing page.
 * Dynamically imports GSAP only in the browser and gates animations inside
 * prefers-reduced-motion: no-preference so SSR and reduced-motion users remain clean.
 */
export async function initLandingMotion(root: HTMLElement): Promise<() => void> {
	if (typeof window === 'undefined') return () => {};

	const [{ default: gsap }, { ScrollTrigger }] = await Promise.all([
		import('gsap'),
		import('gsap/ScrollTrigger')
	]);

	gsap.registerPlugin(ScrollTrigger);

	const mm = gsap.matchMedia();

	mm.add(
		'(prefers-reduced-motion: no-preference)',
		() => {
			const progressEl = root.querySelector<HTMLElement>('[data-scroll-progress]');
			if (progressEl) {
				gsap.fromTo(
					progressEl,
					{ scaleX: 0 },
					{
						scaleX: 1,
						ease: 'none',
						scrollTrigger: {
							trigger: root,
							start: 'top top',
							end: 'bottom bottom',
							scrub: 0.2
						}
					}
				);
			}

			const heroStagger = root.querySelectorAll<HTMLElement>('[data-hero-stagger]');
			if (heroStagger.length > 0) {
				gsap.from(heroStagger, {
					y: 18,
					opacity: 0,
					duration: 0.52,
					stagger: 0.065,
					ease: 'power3.out',
					clearProps: 'transform,opacity'
				});
			}

			const heroCard = root.querySelectorAll<HTMLElement>('[data-hero-card]');
			if (heroCard.length > 0) {
				gsap.from(heroCard, {
					y: 22,
					scale: 0.985,
					opacity: 0,
					duration: 0.62,
					delay: 0.1,
					ease: 'power3.out',
					clearProps: 'transform,opacity'
				});
			}

			const heroFloats = root.querySelectorAll<HTMLElement>('[data-hero-float]');
			if (heroFloats.length > 0) {
				gsap.from(heroFloats, {
					y: 16,
					scale: 0.94,
					opacity: 0,
					duration: 0.48,
					delay: 0.3,
					stagger: 0.1,
					ease: 'back.out(1.4)',
					clearProps: 'opacity,scale'
				});
			}

			const waFloat = root.querySelector<HTMLElement>('[data-hero-float="wa"]');
			if (waFloat) {
				gsap.to(waFloat, {
					y: -6,
					duration: 2.9,
					delay: 0.9,
					repeat: -1,
					yoyo: true,
					ease: 'sine.inOut'
				});
			}

			const qrFloat = root.querySelector<HTMLElement>('[data-hero-float="qr"]');
			if (qrFloat) {
				gsap.to(qrFloat, {
					y: 5,
					duration: 3.4,
					delay: 1.05,
					repeat: -1,
					yoyo: true,
					ease: 'sine.inOut'
				});
			}

			root.querySelectorAll<HTMLElement>('[data-reveal-heading]').forEach((el) => {
				gsap.from(el, {
					y: 18,
					opacity: 0,
					duration: 0.5,
					ease: 'power3.out',
					clearProps: 'transform,opacity',
					scrollTrigger: {
						trigger: el,
						start: 'top 88%',
						once: true
					}
				});
			});

			root.querySelectorAll<HTMLElement>('[data-reveal-grid]').forEach((grid) => {
				const items = grid.querySelectorAll<HTMLElement>('[data-reveal-item]');
				if (items.length === 0) return;

				gsap.from(items, {
					y: 22,
					opacity: 0,
					scale: 0.985,
					duration: 0.52,
					stagger: { amount: 0.22, from: 'start' },
					ease: 'power3.out',
					clearProps: 'transform,opacity',
					scrollTrigger: {
						trigger: grid,
						start: 'top 86%',
						once: true
					}
				});
			});

			root.querySelectorAll<HTMLElement>('[data-illus-img]').forEach((img) => {
				gsap.from(img, {
					scale: 1.05,
					duration: 0.72,
					ease: 'power2.out',
					clearProps: 'transform',
					scrollTrigger: {
						trigger: img,
						start: 'top 88%',
						once: true
					}
				});
			});

			root.querySelectorAll<HTMLElement>('[data-reveal-panel]').forEach((panel) => {
				gsap.from(panel, {
					y: 20,
					opacity: 0,
					scale: 0.985,
					duration: 0.55,
					ease: 'power3.out',
					clearProps: 'transform,opacity',
					scrollTrigger: {
						trigger: panel,
						start: 'top 88%',
						once: true
					}
				});
			});
		},
		root
	);

	mm.add(
		'(prefers-reduced-motion: no-preference) and (min-width: 1024px)',
		() => {
			root.querySelectorAll<HTMLElement>('[data-parallax-soft]').forEach((el) => {
				gsap.to(el, {
					y: -16,
					ease: 'none',
					scrollTrigger: {
						trigger: el.closest('section') ?? el,
						start: 'top top',
						end: 'bottom top',
						scrub: 0.7
					}
				});
			});
		},
		root
	);

	const rafId = window.requestAnimationFrame(() => {
		ScrollTrigger.refresh();
	});

	return () => {
		window.cancelAnimationFrame(rafId);
		mm.revert();
	};
}

/**
 * Applies a quick, smooth fade-and-settle transition when switching showcase sites or viewports.
 */
export async function animateShowcaseSwap(el: HTMLElement | null): Promise<void> {
	if (!el || typeof window === 'undefined') return;
	if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;

	const { default: gsap } = await import('gsap');
	gsap.fromTo(
		el,
		{ opacity: 0.68, y: 8 },
		{
			opacity: 1,
			y: 0,
			duration: 0.3,
			ease: 'power2.out',
			overwrite: 'auto',
			clearProps: 'transform,opacity'
		}
	);
}
