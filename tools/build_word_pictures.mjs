// Механическая нарезка готовых рисунков; исходные атласы не изменяются.
// Из корня проекта: node tools/build_word_pictures.mjs [папка-результатов]
// Нужен ImageMagick 7 (magick). Манифест: tools/data/watercolor_artwork.json.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const manifestPath = join(root, 'tools/data/watercolor_artwork.json');
const defaultDestination = join(root, 'frontend/public/word-pictures');
const symbols = new Set([...readFileSync(join(root, 'frontend/public/word-illustrations.svg'), 'utf8')
  .matchAll(/<symbol\b[^>]*\bid="([^"]+)"/g)].map((match) => match[1]));

function validateArtwork(manifest) {
  if (manifest?.tileSize !== 256 || !Array.isArray(manifest.sources) || !manifest.sources.length) {
    throw new Error('Нужны tileSize: 256 и непустой список sources');
  }
  const seen = new Set();
  for (const source of manifest.sources) {
    if (!source || typeof source.file !== 'string' || !source.file.trim()) {
      throw new Error('Для каждого атласа нужен путь file');
    }
    if (![source.columns, source.rows].every((value) => Number.isInteger(value) && value > 0)) {
      throw new Error(`Некорректная сетка атласа ${source.file}`);
    }
    if (!Array.isArray(source.cells) || source.cells.length !== source.columns * source.rows) {
      throw new Error(`Число cells не совпадает с сеткой атласа ${source.file}`);
    }
    for (const id of source.cells) {
      if (id === null) continue;
      if (!symbols.has(id)) throw new Error(`Неизвестная сцена: ${id}`);
      if (seen.has(id)) throw new Error(`Повтор сцены: ${id}`);
      seen.add(id);
    }
  }
  const missing = [...symbols].filter((id) => !seen.has(id));
  if (!symbols.size || missing.length) throw new Error(`Не хватает сцен: ${missing.join(', ')}`);
}

export function buildWordPictures(manifest, destination = defaultDestination) {
  validateArtwork(manifest);
  const output = resolve(destination);
  // Все источники проверяются до первой записи, чтобы ошибка манифеста
  // или отсутствующий атлас не оставляли частично собранный набор.
  const sources = manifest.sources.map((source) => {
    const file = resolve(root, source.file);
    const [width, height] = execFileSync('magick', ['identify', '-format', '%w %h', file], { encoding: 'utf8' })
      .trim().split(/\s+/).map(Number);
    if (![width, height].every((value) => Number.isInteger(value) && value > 0)
      || width < source.columns || height < source.rows) {
      throw new Error(`Размеры атласа меньше его сетки: ${source.file}`);
    }
    return { ...source, file, width, height };
  });
  const sourceFiles = new Set(sources.map((source) => source.file));
  for (const id of symbols) {
    if (sourceFiles.has(join(output, `${id}.webp`))) {
      throw new Error(`Результат перезапишет исходный атлас: ${id}`);
    }
  }

  mkdirSync(output, { recursive: true });
  const square = `${manifest.tileSize}x${manifest.tileSize}`;
  for (const source of sources) {
    for (const [index, id] of source.cells.entries()) {
      if (id === null) continue;
      const column = index % source.columns;
      const row = Math.floor(index / source.columns);
      // Общая округлённая граница не теряет пиксели у сеток вроде 1254 / 4.
      const x = Math.round(column * source.width / source.columns);
      const y = Math.round(row * source.height / source.rows);
      const width = Math.round((column + 1) * source.width / source.columns) - x;
      const height = Math.round((row + 1) * source.height / source.rows) - y;
      execFileSync('magick', [
        source.file, '-crop', `${width}x${height}+${x}+${y}`, '+repage',
        '-resize', square, '-background', '#fffaf2', '-gravity', 'center', '-extent', square,
        '-alpha', 'remove', '-alpha', 'off', '-quality', '88', '-strip',
        join(output, `${id}.webp`),
      ]);
    }
  }
  return symbols.size;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    if (process.argv.length > 3) throw new Error('Использование: node tools/build_word_pictures.mjs [папка-результатов]');
    const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
    const destination = process.argv[2] ?? defaultDestination;
    const count = buildWordPictures(manifest, destination);
    console.log(`${count} рисунков WebP 256×256 → ${resolve(destination)}`);
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
