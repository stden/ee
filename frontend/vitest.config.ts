import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig, mergeConfig } from 'vitest/config';
import { isGeneratedTextFallback, svelteSourceCoverage } from './tests/coverage/svelte.ts';
import viteConfig from './vite.config.ts';

const rawSvelteCoverage = process.env.RAW_SVELTE_COVERAGE === '1';

export default mergeConfig(viteConfig, defineConfig({
  plugins: [svelteTesting(), ...(rawSvelteCoverage ? [] : [svelteSourceCoverage()])],
  test: {
    environment: 'jsdom',
    include: ['tests/**/*.test.ts'],
    testTimeout: 15000,
    restoreMocks: true,
    unstubGlobals: true,
    coverage: {
      provider: 'v8',
      ignoreNode: rawSvelteCoverage ? undefined : isGeneratedTextFallback,
      include: ['src/**/*.{ts,js,svelte}'],
      reporter: ['text', 'html', 'json', 'json-summary'],
      thresholds: { lines: 100, statements: 100, functions: 100, branches: 100 },
    },
  },
}));
