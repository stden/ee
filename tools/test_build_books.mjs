import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { requirePicture } from './prepare_minu_sonad.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const buildScript = join(root, 'build-books.sh');

const expectedPdfs = [
  'eesti-sonastik.pdf',
  'minu-sonad.pdf',
  'minu-grammatika-1.pdf',
  'minu-tekstid.pdf',
  'kusitlus.pdf',
  'varvid-ja-mustrid.pdf',
  'omadussonad-ja-varvid.pdf',
  'estonian-trainer.pdf',
];

test('prepare_dictionary иллюстрирует каждую запись словаря существующей картинкой или цветом', () => {
  const raw = execFileSync(process.execPath, ['tools/prepare_dictionary.mjs'], {
    cwd: root,
    encoding: 'utf8',
    maxBuffer: 16 * 1024 * 1024,
  });
  const entries = JSON.parse(raw);
  assert.ok(Array.isArray(entries) && entries.length > 0, 'Ожидался непустой словарь');

  for (const entry of entries) {
    if (entry.swatch) {
      assert.match(entry.swatch, /^#[0-9a-fA-F]{6}$/, `Некорректный цвет у ${entry.word}`);
    } else {
      assert.ok(entry.picture, `У слова "${entry.word}" нет ни swatch, ни picture`);
      assert.ok(entry.picture.startsWith('/frontend/public/word-pictures/'), `Неожиданный путь: ${entry.picture}`);
      const file = join(root, entry.picture.slice(1));
      assert.ok(existsSync(file), `Отсутствует файл иллюстрации ${entry.picture} для "${entry.word}"`);
    }
  }
});

test('build-books.sh отклоняет неизвестную цель с кодом 2', () => {
  const res = spawnSync(buildScript, ['unknown-book'], { cwd: root, encoding: 'utf8' });
  assert.equal(res.status, 2);
});

test('build-books.sh собирает все 8 непустых PDF во внешний каталог', () => {
  const outDir = mkdtempSync(join(tmpdir(), 'ee-books-test-'));
  try {
    execFileSync(buildScript, ['--skip-pictures', '--out-dir', outDir], {
      cwd: root,
      stdio: 'pipe',
    });
    for (const name of expectedPdfs) {
      const pdfPath = join(outDir, name);
      assert.ok(existsSync(pdfPath), `Не создан PDF ${name}`);
      const size = statSync(pdfPath).size;
      assert.ok(size > 5 * 1024, `PDF ${name} слишком маленький: ${size} байт`);
      const header = readFileSync(pdfPath).subarray(0, 5).toString('ascii');
      assert.equal(header, '%PDF-', `Неверная сигнатура PDF в ${name}`);
    }
  } finally {
    rmSync(outDir, { recursive: true, force: true });
  }
});

test('prepare_minu_sonad проверяет наличие иллюстрации и выводит JSON при запуске как CLI', () => {
  assert.deepEqual(requirePicture('õun', { icon: 'apple' }, new Set(['apple.webp'])), { icon: 'apple' });
  assert.throws(() => requirePicture('tundmatu', undefined, new Set()), /Missing illustration for tundmatu/);
  assert.throws(() => requirePicture('puuduv', { icon: 'ghost' }, new Set(['apple.webp'])), /Missing illustration for puuduv/);

  const raw = execFileSync(process.execPath, ['tools/prepare_minu_sonad.mjs'], {
    cwd: root,
    encoding: 'utf8',
    maxBuffer: 8 * 1024 * 1024,
  });
  const data = JSON.parse(raw);
  assert.ok(data.themes && Object.keys(data.themes).length > 0);
  assert.ok(data.worksheets && Object.keys(data.worksheets).length > 0);
});
