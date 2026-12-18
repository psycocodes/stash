import { defineConfig } from 'vite'

export default defineConfig({
  base: './',
  build: { target: 'es2020', assetsInlineLimit: 0, chunkSizeWarningLimit: 650 }, // three.js loads on its own, after the page
})
