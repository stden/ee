// Проверка соответствия формальной спецификации Lean 4 реальным тестам и коду проекта.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const leanDir = join(root, 'lean');
const leanSpecDir = join(leanDir, 'EestiSpec');

function readText(relPath) {
  return readFileSync(join(root, relPath), 'utf8');
}

function listLeanFiles(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === '.lake') continue;
      out.push(...listLeanFiles(full));
    } else if (entry.name.endsWith('.lean')) {
      out.push(full);
    }
  }
  return out.sort();
}

function findLakeBinary() {
  const candidates = [
    join(homedir(), '.elan', 'bin', 'lake'),
    'lake',
  ];
  for (const bin of candidates) {
    try {
      execFileSync(bin, ['--version'], { stdio: 'ignore' });
      return bin;
    } catch {
      // пробуем следующий путь
    }
  }
  return null;
}

function stripLeanCommentsAndStrings(source) {
  // Однопроходный лексер: учитывает строки, `--` и вложенные блочные комментарии `/- ... -/`.
  let out = '';
  let i = 0;
  let commentDepth = 0;
  let inString = false;
  while (i < source.length) {
    const ch = source[i];
    const next = source[i + 1];
    if (commentDepth > 0) {
      if (ch === '/' && next === '-') {
        commentDepth += 1;
        i += 2;
      } else if (ch === '-' && next === '/') {
        commentDepth -= 1;
        i += 2;
        if (commentDepth === 0) out += ' ';
      } else {
        if (ch === '\n') out += '\n';
        i += 1;
      }
      continue;
    }
    if (inString) {
      if (ch === '\\') {
        i += 2;
      } else if (ch === '"') {
        inString = false;
        out += '"';
        i += 1;
      } else {
        i += 1;
      }
      continue;
    }
    if (ch === '/' && next === '-') {
      commentDepth = 1;
      i += 2;
    } else if (ch === '-' && next === '-') {
      while (i < source.length && source[i] !== '\n') i += 1;
    } else if (ch === '"') {
      inString = true;
      out += '"';
      i += 1;
    } else {
      out += ch;
      i += 1;
    }
  }
  return out;
}

function parseTraceabilityFallback() {
  const src = readText('lean/EestiSpec/Traceability.lean');
  const reqs = [];
  const blockRe = /\| \.\w+ =>\s*\{([\s\S]*?)\n\s*\]\s*\}/g;
  for (const match of src.matchAll(blockRe)) {
    const body = match[1];
    const code = body.match(/code\s*:=\s*"([^"]+)"/)?.[1];
    const leanModule = body.match(/leanModule\s*:=\s*"([^"]+)"/)?.[1];
    const leanSymbol = body.match(/leanSymbol\s*:=\s*"([^"]+)"/)?.[1];
    const tests = [];
    const testRe = /\{\s*suite\s*:=\s*\.(\w+)\s*,\s*file\s*:=\s*"([^"]+)"\s*,\s*anchor\s*:=\s*"([^"]+)"\s*\}/g;
    for (const tm of body.matchAll(testRe)) {
      tests.push({ suite: tm[1], file: tm[2], anchor: tm[3] });
    }
    assert.ok(code && leanModule && leanSymbol, `Не удалось разобрать требование: ${body.slice(0, 80)}`);
    reqs.push({ code, leanModule, leanSymbol, tests });
  }
  assert.ok(reqs.length > 0, 'Fallback-парсер Traceability.lean не нашёл ни одного требования');
  return reqs;
}

function loadRequirements() {
  const fallback = parseTraceabilityFallback();
  const lakeBin = findLakeBinary();
  if (!lakeBin) {
    return fallback;
  }
  const stdout = execFileSync(lakeBin, ['exe', '-q', 'eesti-spec-check', '--json'], {
    cwd: leanDir,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const jsonLine = stdout
    .split(/\r?\n/)
    .map((line) => line.trim())
    .reverse()
    .find((line) => line.startsWith('['));
  assert.ok(jsonLine, `eesti-spec-check --json не вернул JSON-массив: ${stdout.slice(0, 200)}`);
  const parsed = JSON.parse(jsonLine);
  assert.equal(
    parsed.length,
    fallback.length,
    'Вывод eesti-spec-check --json расходится с числом записей в Traceability.lean',
  );
  assert.deepEqual(
    parsed.map((r) => r.code),
    fallback.map((r) => r.code),
    'Коды требований из JSON и Traceability.lean расходятся',
  );
  return parsed;
}

function extractLeanNatConst(fileRel, name) {
  const src = readText(fileRel);
  const re = new RegExp(`def\\s+${name}\\s*:\\s*Nat\\s*:=\\s*(\\d+)`);
  const match = src.match(re);
  assert.ok(match, `Константа ${name} не найдена в ${fileRel}`);
  return Number(match[1]);
}

function extractRustConst(fileRel, name) {
  const src = readText(fileRel);
  const re = new RegExp(`const\\s+${name}\\s*:[^=]+=\\s*(\\d+)`);
  const match = src.match(re);
  assert.ok(match, `Константа ${name} не найдена в ${fileRel}`);
  return Number(match[1]);
}

test('rejects sorry, axiom, and native_decide in all Lean files', () => {
  const files = listLeanFiles(leanDir);
  assert.ok(files.length >= 8, `Ожидалось не меньше 8 .lean файлов, найдено ${files.length}`);
  const forbidden = [/\bsorry\b/, /\baxiom\b/, /\bnative_decide\b/];
  for (const file of files) {
    const clean = stripLeanCommentsAndStrings(readFileSync(file, 'utf8'));
    for (const pattern of forbidden) {
      assert.equal(
        pattern.test(clean),
        false,
        `В ${file} обнаружена запрещённая конструкция ${pattern}`,
      );
    }
  }
});

test('verifies every requirement maps to existing Lean symbols and real test anchors', () => {
  const requirements = loadRequirements();
  const seenCodes = new Set();
  for (const req of requirements) {
    assert.equal(seenCodes.has(req.code), false, `Дубликат кода требования: ${req.code}`);
    seenCodes.add(req.code);

    const modPath = join(leanSpecDir, `${req.leanModule}.lean`);
    assert.equal(existsSync(modPath), true, `Нет Lean-модуля ${modPath} для ${req.code}`);
    const modSource = readFileSync(modPath, 'utf8');
    const escapedSymbol = req.leanSymbol.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const declRe = new RegExp(`\\b(def|theorem|structure|inductive|abbrev|example)\\s+${escapedSymbol}\\b`);
    assert.equal(
      declRe.test(modSource),
      true,
      `Символ ${req.leanSymbol} не найден в lean/EestiSpec/${req.leanModule}.lean (${req.code})`,
    );

    assert.ok(req.tests.length > 0, `У требования ${req.code} нет привязанных тестов`);
    for (const ref of req.tests) {
      const testPath = join(root, ref.file);
      assert.equal(existsSync(testPath), true, `Нет тестового файла ${ref.file} (${req.code})`);
      const testSource = readFileSync(testPath, 'utf8');
      assert.equal(
        testSource.includes(ref.anchor),
        true,
        `Якорь "${ref.anchor}" не найден в ${ref.file} (${req.code})`,
      );
    }
  }
});

test('keeps Lean constants synchronized with Rust and TypeScript code', () => {
  const rustLearned = extractRustConst('backend/core/src/lib.rs', 'LEARNED_STREAK');
  const leanLearned = extractLeanNatConst('lean/EestiSpec/Core.lean', 'LEARNED_STREAK');
  const tsLearnedMatch = readText('frontend/src/lib/quiz.ts').match(/export const LEARNED_STREAK = (\d+);/);
  assert.ok(tsLearnedMatch, 'LEARNED_STREAK не найден в frontend/src/lib/quiz.ts');
  assert.equal(leanLearned, rustLearned);
  assert.equal(leanLearned, Number(tsLearnedMatch[1]));

  for (const name of ['MAX_WORD_CHARS', 'MAX_ANSWER_CHARS']) {
    assert.equal(
      extractLeanNatConst('lean/EestiSpec/Core.lean', name),
      extractRustConst('backend/eesti-trainer-backend/src/main.rs', name),
      `Расхождение константы ${name}`,
    );
  }

  for (const name of ['CODE_TTL_SECS', 'ACCESS_TTL_SECS', 'MAX_REDIRECT_URIS', 'MAX_DCR_CLIENTS']) {
    assert.equal(
      extractLeanNatConst('lean/EestiSpec/ApiAndOAuth.lean', name),
      extractRustConst('backend/eesti-trainer-mcp/src/http.rs', name),
      `Расхождение OAuth-константы ${name}`,
    );
  }

  // Шесть таблиц словаря должны совпадать с schema.rs
  const schemaSrc = readText('backend/core/src/schema.rs');
  const dictLean = readText('lean/EestiSpec/Dictionary.lean');
  for (const table of ['exercises', 'colors', 'verbs', 'gradation', 'b1_themes', 'b1_words']) {
    assert.ok(schemaSrc.includes(`name: "${table}"`), `Таблица ${table} отсутствует в schema.rs`);
    assert.ok(
      new RegExp(`\\.${table}\\s+=>`).test(dictLean),
      `Таблица ${table} отсутствует в Dictionary.lean`,
    );
  }

  // Алфавит (32 буквы) из gen_verb_reference.py и 6 особых букв из LetterButtons.svelte
  const genVerbRefSrc = readText('tools/gen_verb_reference.py');
  const letterButtonsSrc = readText('frontend/src/lib/LetterButtons.svelte');
  const phonologyLean = readText('lean/EestiSpec/Grammar/Phonology.lean');
  const pyAlphabetMatch = genVerbRefSrc.match(/ESTONIAN_ALPHABET\s*=\s*'([^']+)'/);
  assert.ok(pyAlphabetMatch, 'ESTONIAN_ALPHABET не найден в tools/gen_verb_reference.py');
  assert.ok(
    phonologyLean.includes(`def ESTONIAN_ALPHABET : String := "${pyAlphabetMatch[1]}"`),
    'ESTONIAN_ALPHABET в Phonology.lean расходится с tools/gen_verb_reference.py',
  );
  const specialMatch = letterButtonsSrc.match(/const letters = \[([^\]]+)\]/);
  assert.ok(specialMatch, 'letters не найден в LetterButtons.svelte');
  for (const m of specialMatch[1].matchAll(/'([^']+)'/g)) {
    assert.ok(
      phonologyLean.includes(`'${m[1]}'`),
      `Особая буква ${m[1]} отсутствует в Phonology.lean`,
    );
  }

  // Девять падежей kaanded.ts и шесть лиц lihtminevik.ts должны входить в Grammar/*.lean
  const kaandedSrc = readText('frontend/src/lib/kaanded.ts');
  const lihtminevikSrc = readText('frontend/src/lib/lihtminevik.ts');
  const nominalsLean = readText('lean/EestiSpec/Grammar/Nominals.lean');
  const pronounsLean = readText('lean/EestiSpec/Grammar/PronounsAndNumerals.lean');

  const casesMatch = kaandedSrc.match(/export type CaseName = ([^;]+);/);
  assert.ok(casesMatch, 'CaseName не найден в kaanded.ts');
  for (const m of casesMatch[1].matchAll(/'([a-z]+)'/g)) {
    assert.ok(nominalsLean.includes(m[1]), `Падеж ${m[1]} отсутствует в Nominals.lean`);
  }

  const personsMatch = lihtminevikSrc.match(/export const persons = \[([^\]]+)\]/);
  assert.ok(personsMatch, 'persons не найден в lihtminevik.ts');
  for (const m of personsMatch[1].matchAll(/'([a-z]+)'/g)) {
    assert.ok(pronounsLean.includes(`.${m[1]}`), `Лицо ${m[1]} отсутствует в PronounsAndNumerals.lean`);
  }
});

test('verifies all 10 gradation catalog pairs match Phonology.lean', () => {
  const backendSrc = readText('backend/eesti-trainer-backend/src/main.rs');
  const phonologyLean = readText('lean/EestiSpec/Grammar/Phonology.lean');
  const gradationBlock = backendSrc.match(/const GRADATION: &\[GradationRow\] = &\[([\s\S]*?)\n\];/);
  assert.ok(gradationBlock, 'Таблица GRADATION не найдена в backend/eesti-trainer-backend/src/main.rs');

  const pairRe = /"([A-Z\[\]]+)",\s*"([A-Z\[\]]+)"/g;
  const pairs = [...gradationBlock[1].matchAll(pairRe)].map((m) => ({
    sg: m[1].replace(/[\[\]]/g, '').toLowerCase(),
    pl: m[2].replace(/[\[\]]/g, '').toLowerCase(),
  }));
  assert.equal(pairs.length, 10, `Ожидалось 10 пар чередования ступеней, найдено ${pairs.length}`);

  for (const { sg, pl } of pairs) {
    assert.equal(
      phonologyLean.includes(`"${sg}"`) && phonologyLean.includes(`"${pl}"`),
      true,
      `Пара чередования ${sg} → ${pl} не проверена в Phonology.lean`,
    );
  }
});
