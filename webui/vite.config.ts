import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  base: './',
  build: {
    outDir: '../webroot',
    emptyOutDir: true,
    target: 'chrome96',
    cssTarget: 'chrome96',
    sourcemap: false,
  },
});
