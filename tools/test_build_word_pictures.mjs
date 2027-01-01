import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const script = join(root, 'tools/build_word_pictures.mjs');
const symbols = [...readFileSync(join(root, 'frontend/public/word-illustrations.svg'), 'utf8')
  .matchAll(/<symbol\b[^>]*\bid="([^"]+)"/g)].map((match) => match[1]);

test('не создаёт картинки при неполном или противоречивом манифесте', async (context) => {
  assert.ok(existsSync(script), 'Нужен скрипт сборки учебных иллюстраций');
  const { buildWordPictures } = await import('./build_word_pictures.mjs');
  const temporary = mkdtempSync(join(tmpdir(), 'ee-artwork-invalid-'));
  context.after(() => rmSync(temporary, { recursive: true, force: true }));
  const destination = join(temporary, 'pictures');
  const side = Math.ceil(Math.sqrt(symbols.length + 1));
  const manifest = {
    tileSize: 256,
    sources: [{
      file: 'frontend/src/assets/wordcards-atlas.png', columns: side, rows: side,
      cells: [...symbols, ...Array(side * side - symbols.length).fill(null)],
    }],
  };

  for (const corrupt of [
    (copy) => { copy.sources[0].cells[1] = symbols[0]; },
    (copy) => { copy.sources[0].cells[0] = '../unknown'; },
    (copy) => { copy.sources[0].cells[0] = null; },
    (copy) => { copy.sources[0].columns = 0; },
    (copy) => { copy.sources[0].cells.pop(); },
    (copy) => { copy.sources[0].file = '   '; },
    (copy) => { copy.tileSize = 0; },
  ]) {
    const copy = structuredClone(manifest);
    corrupt(copy);
    assert.throws(() => buildWordPictures(copy, destination));
    assert.equal(existsSync(destination), false);
  }
});

test('нарезает нечётную сетку без соседних цветов и сохраняет пропорции', async (context) => {
  assert.ok(existsSync(script), 'Нужен скрипт сборки учебных иллюстраций');
  const { buildWordPictures } = await import('./build_word_pictures.mjs');
  const temporary = mkdtempSync(join(tmpdir(), 'ee-artwork-crop-'));
  context.after(() => rmSync(temporary, { recursive: true, force: true }));
  const source = join(temporary, 'atlas.png');
  execFileSync('magick', [
    '-size', '1254x1000', 'xc:#fffaf2',
    '-fill', 'red', '-draw', 'rectangle 0,0 313,999',
    '-fill', 'blue', '-draw', 'rectangle 314,0 626,999',
    '-fill', 'lime', '-draw', 'rectangle 627,0 940,999',
    '-fill', 'yellow', '-draw', 'rectangle 941,0 1253,999', source,
  ]);
  const sourceHash = createHash('sha256').update(readFileSync(source)).digest('hex');
  const destination = join(temporary, 'pictures');
  const rest = symbols.slice(16);
  const restRows = Math.ceil(rest.length / 4);
  const manifest = {
    tileSize: 256,
    sources: [
      { file: source, columns: 4, rows: 4, cells: symbols.slice(0, 16) },
      { file: source, columns: 4, rows: restRows, cells: [...rest, ...Array(restRows * 4 - rest.length).fill(null)] },
    ],
  };
  assert.equal(buildWordPictures(manifest, destination), symbols.length);
  assert.equal(readdirSync(destination).length, symbols.length);
  assert.equal(createHash('sha256').update(readFileSync(source)).digest('hex'), sourceHash);

  for (const [index, expected] of [[0, [255, 0, 0]], [1, [0, 0, 255]], [2, [0, 255, 0]], [3, [255, 255, 0]]]) {
    const picture = join(destination, `${symbols[index]}.webp`);
    assert.equal(execFileSync('magick', ['identify', '-format', '%m %w %h', picture], { encoding: 'utf8' }), 'WEBP 256 256');
    const edge = execFileSync('magick', [picture, '-crop', '1x1+0+128', '-depth', '8', 'rgb:-']);
    const corner = execFileSync('magick', [picture, '-crop', '1x1+0+0', '-depth', '8', 'rgb:-']);
    expected.forEach((channel, position) => assert.ok(Math.abs(edge[position] - channel) < 20));
    [255, 250, 242].forEach((channel, position) => assert.ok(Math.abs(corner[position] - channel) < 15));
  }
});

test('отклоняет маленький атлас, перезапись источника и проверяет CLI', async (context) => {
  const { buildWordPictures } = await import('./build_word_pictures.mjs');
  const temporary = mkdtempSync(join(tmpdir(), 'ee-artwork-edge-'));
  context.after(() => rmSync(temporary, { recursive: true, force: true }));

  const tiny = join(temporary, 'tiny.png');
  execFileSync('magick', ['-size', '2x2', 'xc:#fffaf2', tiny]);
  const side = Math.ceil(Math.sqrt(symbols.length + 1));
  assert.throws(() => buildWordPictures({
    tileSize: 256,
    sources: [{ file: tiny, columns: side, rows: side, cells: [...symbols, ...Array(side * side - symbols.length).fill(null)] }],
  }, join(temporary, 'out-tiny')), /меньше его сетки/);

  const collisionDir = join(temporary, 'collide');
  execFileSync('magick', ['-size', '16x16', 'xc:#fffaf2', join(temporary, `${symbols[0]}.webp`)]);
  assert.throws(() => buildWordPictures({
    tileSize: 256,
    sources: [{
      file: join(temporary, `${symbols[0]}.webp`),
      columns: side,
      rows: side,
      cells: [...symbols, ...Array(side * side - symbols.length).fill(null)],
    }],
  }, temporary), /перезапишет исходный атлас/);
  assert.equal(existsSync(collisionDir), false);

  const badCli = execFileSync(process.execPath, ['-e', `
    const { spawnSync } = require('node:child_process');
    const r = spawnSync(process.execPath, [${JSON.stringify(script)}, 'a', 'b'], { encoding: 'utf8' });
    process.stdout.write(JSON.stringify({ status: r.status, stderr: r.stderr }));
  `], { encoding: 'utf8' });
  const parsed = JSON.parse(badCli);
  assert.equal(parsed.status, 1);
  assert.match(parsed.stderr, /Использование:/);

  const cliOut = join(temporary, 'cli-out');
  const okCli = execFileSync(process.execPath, [script, cliOut], { cwd: root, encoding: 'utf8' });
  assert.match(okCli, new RegExp(`^${symbols.length} рисунков WebP`));
  assert.equal(readdirSync(cliOut).length, symbols.length);
});
