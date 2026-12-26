import { svelte } from '@sveltejs/vite-plugin-svelte'
import { svelteTesting } from '@testing-library/svelte/vite'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  clearScreen: false,
  // Inlined files would be data: addresses, which the content policy blocks.
  build: { assetsInlineLimit: 0 },
  server: { port: 5173, strictPort: true, watch: { ignored: ['**/src-tauri/**', '**/target/**'] } },
  test: { environment: 'jsdom', setupFiles: ['tests/ui/setup-env.ts'], include: ['tests/ui/**/*.test.ts'] },
})
