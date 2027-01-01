import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  escapeHtml,
  generateSeoPages,
  GUIDES,
  INDEXNOW_KEY,
  renderGuidePage,
} from '../scripts/generate-seo-pages.mjs';

const scriptPath = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../scripts/generate-seo-pages.mjs');

test('escapeHtml экранирует специальные символы HTML', () => {
  assert.equal(escapeHtml('&<>"'), '&amp;&lt;&gt;&quot;');
  assert.equal(escapeHtml('plain'), 'plain');
});

test('generateSeoPages падает, если каталог dist не существует', () => {
  const missing = path.join(tmpdir(), `ee-seo-missing-${Date.now()}`);
  assert.throws(() => generateSeoPages(missing), /dist directory not found/);
});

test('generateSeoPages создаёт все гайды, sitemap, robots, llms и ключ IndexNow', () => {
  const outDir = mkdtempSync(path.join(tmpdir(), 'ee-seo-test-'));
  try {
    const count = generateSeoPages(outDir);
    assert.equal(count, GUIDES.length + 1);

    for (const guide of GUIDES) {
      const htmlPath = path.join(outDir, guide.slug, 'index.html');
      assert.ok(existsSync(htmlPath), `Отсутствует ${guide.slug}/index.html`);
      const html = readFileSync(htmlPath, 'utf8');
      assert.ok(html.includes(`<title>${escapeHtml(guide.title)}</title>`));
      assert.match(html, new RegExp(`<link rel="canonical" href="https://ee\\.hara\\.center/${guide.slug}/" />`));
      assert.match(html, /"@type":"BreadcrumbList"/);
      assert.match(html, /"@type":"FAQPage"/);
      assert.ok(!html.includes(`href="/${guide.slug}/"`), 'Текущий гайд не должен ссылаться сам на себя в футере');
      for (const other of GUIDES.filter((g) => g.slug !== guide.slug)) {
        assert.ok(html.includes(`href="/${other.slug}/"`), `Нет перекрёстной ссылки на ${other.slug}`);
      }
    }

    const customHtml = renderGuidePage({
      ...GUIDES[0],
      title: 'A < B & "C"',
      description: 'desc',
      shortTitle: 'Short <T>',
      faq: [{ q: 'Q <1>?', a: 'A & 2' }],
    });
    assert.ok(customHtml.includes('&lt; B &amp; &quot;C&quot;'));
    assert.ok(customHtml.includes('Q \\u003c1>?'));

    const sitemap = readFileSync(path.join(outDir, 'sitemap.xml'), 'utf8');
    assert.equal((sitemap.match(/<url>/g) ?? []).length, GUIDES.length + 1);
    assert.ok(sitemap.includes('<priority>1.0</priority>'));
    assert.ok(sitemap.includes('<priority>0.8</priority>'));

    const robots = readFileSync(path.join(outDir, 'robots.txt'), 'utf8');
    assert.ok(robots.includes('Disallow: /api/'));
    assert.ok(robots.includes('Disallow: /mcp'));
    assert.ok(robots.includes('Sitemap: https://ee.hara.center/sitemap.xml'));

    const llms = readFileSync(path.join(outDir, 'llms.txt'), 'utf8');
    assert.ok(llms.includes('# Eesti keele treener'));

    const key = readFileSync(path.join(outDir, `${INDEXNOW_KEY}.txt`), 'utf8');
    assert.equal(key, `${INDEXNOW_KEY}\n`);

    const cliOut = execFileSync(process.execPath, [scriptPath, outDir], { encoding: 'utf8' });
    assert.match(cliOut, /Generated 5 URLs in sitemap\.xml/);
  } finally {
    rmSync(outDir, { recursive: true, force: true });
  }
});
