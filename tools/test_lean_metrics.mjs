// Тесты подсчёта и согласованности метрик Lean-спецификации и матрицы трассировки.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  collectLeanMetrics,
  collectVerificationMetrics,
  parseJsonLine,
  parseTraceabilityFallback,
  stripLeanCommentsAndStrings,
} from './lean_metrics.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const leanDir = join(root, 'lean');
const metricsScript = join(root, 'tools', 'lean_metrics.mjs');

function findLakeBinary() {
  for (const bin of [join(homedir(), '.elan', 'bin', 'lake'), 'lake']) {
    try {
      execFileSync(bin, ['--version'], { stdio: 'ignore' });
      return bin;
    } catch {
      // пробуем следующий путь
    }
  }
  return null;
}

test('matches Lean eesti-spec-check --metrics-json totals and breakdowns', () => {
  const metrics = collectLeanMetrics({ root });
  const t = metrics.traceability;
  if (metrics.leanMetrics) {
    for (const key of [
      'totalRequirements',
      'coveredRequirements',
      'coveragePercent',
      'totalTestRefs',
      'uniqueTestFiles',
      'uniqueLeanModules',
      'minTestsPerRequirement',
      'maxTestsPerRequirement',
      'avgTestsPerRequirementX100',
    ]) {
      assert.equal(t[key], metrics.leanMetrics[key], `Расхождение метрики ${key} между Lean и JS`);
    }
    assert.deepEqual(t.bySuite, metrics.leanMetrics.bySuite, 'Расхождение разбивки bySuite');
    assert.deepEqual(t.byDomain, metrics.leanMetrics.byDomain, 'Расхождение разбивки byDomain');
    assert.deepEqual(t.byModule, metrics.leanMetrics.byModule, 'Расхождение разбивки byModule');
  } else {
    assert.equal(metrics.source, 'fallback');
    assert.ok(t.totalRequirements >= 37);
  }
});

test('enforces metric conservation laws and 100% anchor/symbol verification', () => {
  const metrics = collectLeanMetrics({ root });
  const t = metrics.traceability;
  const s = metrics.leanSources;
  const v = metrics.verification;

  assert.equal(s.totals.sorryCount, 0, 'Обнаружен sorry');
  assert.equal(s.totals.axiomCount, 0, 'Обнаружен axiom');
  assert.equal(s.totals.nativeDecideCount, 0, 'Обнаружен native_decide');

  assert.equal(t.coveragePercent, 100, 'Покрытие требований должно быть 100%');
  assert.equal(v.symbolVerificationPercent, 100, `Не найдены символы: ${v.missingSymbols.join('; ')}`);
  assert.equal(v.anchorVerificationPercent, 100, `Не найдены якоря: ${v.missingAnchors.join('; ')}`);

  const suiteSum = Object.values(t.bySuite).reduce((acc, n) => acc + n, 0);
  assert.equal(suiteSum, t.totalTestRefs, 'Сумма bySuite != totalTestRefs');

  const domainReqSum = Object.values(t.byDomain).reduce((acc, d) => acc + d.requirements, 0);
  const domainRefSum = Object.values(t.byDomain).reduce((acc, d) => acc + d.testRefs, 0);
  assert.equal(domainReqSum, t.totalRequirements, 'Сумма требований byDomain != totalRequirements');
  assert.equal(domainRefSum, t.totalTestRefs, 'Сумма ссылок byDomain != totalTestRefs');

  const moduleReqSum = Object.values(t.byModule).reduce((acc, m) => acc + m.requirements, 0);
  const moduleRefSum = Object.values(t.byModule).reduce((acc, m) => acc + m.testRefs, 0);
  assert.equal(moduleReqSum, t.totalRequirements, 'Сумма требований byModule != totalRequirements');
  assert.equal(moduleRefSum, t.totalTestRefs, 'Сумма ссылок byModule != totalTestRefs');

  for (const field of ['totalLines', 'codeLines', 'theorems', 'defs', 'structures', 'inductives']) {
    const fileSum = s.perFile.reduce((acc, f) => acc + f[field], 0);
    assert.equal(fileSum, s.totals[field], `Сумма ${field} по файлам != totals.${field}`);
  }

  assert.ok(s.totals.theorems >= 40, `Ожидалось >= 40 теорем/примеров, получено ${s.totals.theorems}`);
  assert.ok(metrics.repoTests.total > 0, 'Не найдены тесты репозитория');
});

test('formats CLI text, JSON, and Markdown reports cleanly', () => {
  const jsonOut = execFileSync(process.execPath, [metricsScript, '--json'], { cwd: root, encoding: 'utf8' });
  const parsed = JSON.parse(jsonOut);
  assert.equal(parsed.traceability.coveragePercent, 100);

  const mdOut = execFileSync(process.execPath, [metricsScript, '--markdown'], { cwd: root, encoding: 'utf8' });
  assert.ok(mdOut.includes('## Lean specification metrics'));
  assert.ok(mdOut.includes('### By domain'));
  assert.ok(mdOut.includes('### By Lean module'));

  const textOut = execFileSync(process.execPath, [metricsScript], { cwd: root, encoding: 'utf8' });
  assert.ok(textOut.includes('Lean specification metrics'));
  assert.ok(textOut.includes('Forbidden tokens: sorry=0, axiom=0, native_decide=0'));

  const lakeBin = findLakeBinary();
  if (lakeBin) {
    const lakeReport = execFileSync(lakeBin, ['exe', '-q', 'eesti-spec-check', '--metrics'], {
      cwd: leanDir,
      encoding: 'utf8',
    });
    assert.ok(lakeReport.includes('eesti-spec-check: OK'));
    assert.ok(lakeReport.includes('by domain'));
    assert.ok(lakeReport.includes('by Lean module'));
  }
});

test('handles nested Lean comments, escaped strings, JSON parsing errors, and verification gaps', () => {
  const cleaned = stripLeanCommentsAndStrings('def a := 1 /- outer /- nested -/\nstill comment -/ -- line\ndef b := "x\\"y"');
  assert.ok(cleaned.includes('def a := 1'));
  assert.ok(cleaned.includes('def b := ""'));
  assert.ok(!cleaned.includes('nested'));
  assert.ok(!cleaned.includes('still comment'));

  assert.deepEqual(parseJsonLine('log\n  {"ok":true}\n', '{', 'test'), { ok: true });
  assert.throws(() => parseJsonLine('no json here', '[', 'test'), /не вернул JSON/);

  const fallbackReqs = parseTraceabilityFallback(root);
  const full = collectLeanMetrics({ root });
  assert.equal(fallbackReqs.length, full.traceability.totalRequirements);

  const emptyHome = mkdtempSync(join(tmpdir(), 'ee-lean-no-lake-'));
  try {
    const out = execFileSync(process.execPath, ['-e', `
      import { collectLeanMetrics } from ${JSON.stringify(metricsScript)};
      const m = collectLeanMetrics({ root: ${JSON.stringify(root)} });
      console.log(JSON.stringify({ source: m.source, count: m.traceability.totalRequirements }));
    `], {
      cwd: root,
      encoding: 'utf8',
      env: { ...process.env, PATH: '', HOME: emptyHome },
    });
    const parsed = JSON.parse(out.trim());
    assert.equal(parsed.source, 'fallback');
    assert.equal(parsed.count, full.traceability.totalRequirements);

    const specDir = join(emptyHome, 'lean', 'EestiSpec');
    mkdirSync(specDir, { recursive: true });
    writeFileSync(join(specDir, 'Sample.lean'), 'def existing := 1\n', 'utf8');
    const ver = collectVerificationMetrics(emptyHome, [
      { code: 'T-1', leanModule: 'Missing', leanSymbol: 'foo', tests: [{ file: 'no.ts', anchor: 'x' }] },
      { code: 'T-2', leanModule: 'Sample', leanSymbol: 'absent', tests: [] },
      { code: 'T-3', leanModule: 'Sample', leanSymbol: 'existing', tests: [] },
    ]);
    assert.equal(ver.verifiedLeanSymbols, 1);
    assert.equal(ver.totalLeanSymbols, 3);
    assert.equal(ver.missingSymbols.length, 2);
    assert.equal(ver.missingAnchors.length, 1);
    assert.ok(existsSync(specDir));
  } finally {
    rmSync(emptyHome, { recursive: true, force: true });
  }
});
