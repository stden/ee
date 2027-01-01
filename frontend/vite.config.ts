import { execFileSync } from 'node:child_process'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig, searchForWorkspaceRoot, type Plugin } from 'vite'

const seoGeneratorPath = fileURLToPath(new URL('./scripts/generate-seo-pages.mjs', import.meta.url))

// После `vite build` кладёт SEO-гайды, sitemap, robots.txt, llms.txt и ключ IndexNow
// в фактический outDir, в том числе заданный через `--outDir`.
function seoPages(): Plugin {
  let outDir = ''
  return {
    name: 'seo-pages',
    apply: 'build',
    configResolved(config) {
      outDir = resolve(config.root, config.build.outDir)
    },
    writeBundle() {
      execFileSync(process.execPath, [seoGeneratorPath, outDir], { stdio: 'inherit' })
    },
  }
}

// https://vite.dev/config/
export default defineConfig({
  plugins: [svelte(), seoPages()],
  server: {
    fs: {
      allow: [
        searchForWorkspaceRoot(import.meta.dirname),
        fileURLToPath(new URL('../content/vocabulary', import.meta.url)),
      ],
    },
  },
})
