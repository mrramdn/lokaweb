import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [tailwindcss(), sveltekit()],
	server: {
		port: 5173,
		proxy: {
			'/api': {
				target: process.env.API_INTERNAL_URL || 'http://127.0.0.1:8080',
				changeOrigin: false
			},
			'/uploads': {
				target: process.env.API_INTERNAL_URL || 'http://127.0.0.1:8080',
				changeOrigin: false
			}
		}
	}
});
