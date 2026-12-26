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
    restoreMocks: true,
    unstubGlobals: true,
    coverage: {
      provider: 'v8',
      ignoreNode: rawSvelteCoverage ? undefined : isGeneratedTextFallback,
      include: [
        'src/lib/MaDaTrainer.svelte',
        'src/lib/MaDaPictureTrainer.svelte',
        'src/lib/MaDaInfographic.svelte',
        'src/lib/VerbFormRecall.svelte',
        'src/lib/QuizTrainer.svelte',
        'src/lib/LetterButtons.svelte',
        'src/lib/SonaveebLink.svelte',
        'src/lib/quiz.ts',
        'src/lib/sources.ts',
        'src/lib/maDaPictureItems.ts',
        'src/lib/meeldibItems.ts',
        'src/lib/lihtminevik.ts',
        'src/lib/lihtminevikForms.ts',
        'src/lib/LihtminevikTrainer.svelte',
        'src/lib/kaanded.ts',
        'src/lib/KaandedTrainer.svelte',
        'src/lib/Accuracy.svelte',
        'src/lib/ColorTrainer.svelte',
        'src/lib/NumberTrainer.svelte',
        'src/lib/externalCasePronouns.ts',
        'src/lib/numbers.ts',
        'src/lib/pastSentences.ts',
      ],
      reporter: ['text', 'html', 'json', 'json-summary'],
      thresholds: { lines: 100, statements: 100, functions: 100, branches: 100 },
    },
  },
}));
