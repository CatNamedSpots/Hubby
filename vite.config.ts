import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  resolve: { conditions: ['browser'] },
  build: { rollupOptions: { output: { entryFileNames: 'app.js' } } },
});
