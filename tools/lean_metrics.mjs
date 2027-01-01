// Подсчёт и вывод метрик Lean-спецификации, матрицы трассировки и тестовой базы репозитория.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const defaultRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');

const TEST_SUITES = ['rustUnit', 'rustBdd', 'mcpUnit', 'mcpBdd', 'vitest', 'frontendBdd', 'nodeUnit'];
const SPEC_DOMAINS = ['core', 'dictionary', 'progress', 'api', 'mcp', 'oauth', 'grammar', 'ui', 'ops'];

const CODE_PREFIX_TO_DOMAIN = [
  ['CORE-', 'core'],
  ['DICT-', 'dictionary'],
  ['PROG-', 'progress'],
  ['API-', 'api'],
  ['MCP-', 'mcp'],
  ['OAUTH-', 'oauth'],
  ['GRAM-', 'grammar'],
  ['UI-', 'ui'],
  ['OPS-', 'ops'],
];

function domainForCode(code) {
  const hit = CODE_PREFIX_TO_DOMAIN.find(([prefix]) => code.startsWith(prefix));
  return hit ? hit[1] : 'ops';
}

function listFiles(dir, predicate, skipDirs = new Set(['.lake', 'node_modules', 'target', 'dist', 'coverage', '.git'])) {
  if (!existsSync(dir)) return [];
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (skipDirs.has(entry.name)) continue;
      out.push(...listFiles(full, predicate, skipDirs));
    } else if (predicate(full, entry.name)) {
      out.push(full);
    }
  }
  return out.sort();
}

export function stripLeanCommentsAndStrings(source) {
  // Однопроходный лексер: учитывает строки `"..."`, `--` и вложенные `/- ... -/`.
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

function countMatches(text, re) {
  return [...text.matchAll(re)].length;
}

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

export function parseJsonLine(stdout, startsWithChar, label) {
  const line = stdout
    .split(/\r?\n/)
    .map((l) => l.trim())
    .reverse()
    .find((l) => l.startsWith(startsWithChar));
  if (!line) {
    throw new Error(`${label} не вернул JSON (${startsWithChar}...): ${stdout.slice(0, 200)}`);
  }
  return JSON.parse(line);
}

export function parseTraceabilityFallback(root) {
  const src = readFileSync(join(root, 'lean', 'EestiSpec', 'Traceability.lean'), 'utf8');
  const reqs = [];
  const blockRe = /\| \.\w+ =>\s*\{([\s\S]*?)\n\s*\]\s*\}/g;
  for (const match of src.matchAll(blockRe)) {
    const body = match[1];
    const code = body.match(/code\s*:=\s*"([^"]+)"/)?.[1];
    const leanModule = body.match(/leanModule\s*:=\s*"([^"]+)"/)?.[1];
    const leanSymbol = body.match(/leanSymbol\s*:=\s*"([^"]+)"/)?.[1];
    const summary = body.match(/summary\s*:=\s*"([^"]*)"/)?.[1] ?? '';
    const tests = [];
    const testRe = /\{\s*suite\s*:=\s*\.(\w+)\s*,\s*file\s*:=\s*"([^"]+)"\s*,\s*anchor\s*:=\s*"([^"]+)"\s*\}/g;
    for (const tm of body.matchAll(testRe)) {
      tests.push({ suite: tm[1], file: tm[2], anchor: tm[3] });
    }
    if (!code || !leanModule || !leanSymbol) {
      throw new Error(`Не удалось разобрать требование в Traceability.lean: ${body.slice(0, 80)}`);
    }
    reqs.push({ code, leanModule, leanSymbol, summary, tests });
  }
  return reqs;
}

function computeTraceabilityMetrics(requirements) {
  const totalRequirements = requirements.length;
  const coveredRequirements = requirements.filter((r) => r.tests.length > 0).length;
  const coveragePercent = totalRequirements === 0 ? 0 : Math.floor((100 * coveredRequirements) / totalRequirements);
  const totalTestRefs = requirements.reduce((acc, r) => acc + r.tests.length, 0);
  const uniqueTestFiles = new Set(requirements.flatMap((r) => r.tests.map((t) => t.file))).size;
  const modules = [];
  const seenModules = new Set();
  for (const r of requirements) {
    if (!seenModules.has(r.leanModule)) {
      seenModules.add(r.leanModule);
      modules.push(r.leanModule);
    }
  }

  const bySuite = Object.fromEntries(TEST_SUITES.map((s) => [s, 0]));
  const byDomain = Object.fromEntries(SPEC_DOMAINS.map((d) => [d, { requirements: 0, testRefs: 0 }]));
  const byModule = Object.fromEntries(modules.map((m) => [m, { requirements: 0, testRefs: 0 }]));

  let minTests = totalRequirements === 0 ? 0 : Infinity;
  let maxTests = 0;

  for (const req of requirements) {
    const count = req.tests.length;
    if (count < minTests) minTests = count;
    if (count > maxTests) maxTests = count;

    const domain = domainForCode(req.code);
    byDomain[domain].requirements += 1;
    byDomain[domain].testRefs += count;

    byModule[req.leanModule].requirements += 1;
    byModule[req.leanModule].testRefs += count;

    for (const ref of req.tests) {
      bySuite[ref.suite] = (bySuite[ref.suite] ?? 0) + 1;
    }
  }

  const avgTestsPerRequirementX100 = totalRequirements === 0
    ? 0
    : Math.floor((100 * totalTestRefs + Math.floor(totalRequirements / 2)) / totalRequirements);

  return {
    totalRequirements,
    coveredRequirements,
    coveragePercent,
    totalTestRefs,
    uniqueTestFiles,
    uniqueLeanModules: modules.length,
    minTestsPerRequirement: minTests,
    maxTestsPerRequirement: maxTests,
    avgTestsPerRequirementX100,
    bySuite,
    byDomain,
    byModule,
  };
}

function collectLeanSourceMetrics(root) {
  const leanDir = join(root, 'lean');
  const files = listFiles(leanDir, (_, name) => name.endsWith('.lean'));
  const perFile = [];
  const totals = {
    files: files.length,
    totalLines: 0,
    codeLines: 0,
    theorems: 0,
    defs: 0,
    structures: 0,
    inductives: 0,
    sorryCount: 0,
    axiomCount: 0,
    nativeDecideCount: 0,
  };

  for (const file of files) {
    const raw = readFileSync(file, 'utf8');
    const clean = stripLeanCommentsAndStrings(raw);
    const totalLines = raw.length === 0 ? 0 : raw.split(/\r?\n/).length;
    const codeLines = clean.split(/\r?\n/).filter((line) => line.trim().length > 0).length;
    const entry = {
      file: relative(root, file).replace(/\\/g, '/'),
      totalLines,
      codeLines,
      theorems: countMatches(clean, /^\s*(?:theorem|example)\b/gm),
      defs: countMatches(clean, /^\s*(?:def|abbrev)\b/gm),
      structures: countMatches(clean, /^\s*structure\b/gm),
      inductives: countMatches(clean, /^\s*inductive\b/gm),
      sorryCount: countMatches(clean, /\bsorry\b/g),
      axiomCount: countMatches(clean, /\baxiom\b/g),
      nativeDecideCount: countMatches(clean, /\bnative_decide\b/g),
    };
    perFile.push(entry);
    for (const key of [
      'totalLines',
      'codeLines',
      'theorems',
      'defs',
      'structures',
      'inductives',
      'sorryCount',
      'axiomCount',
      'nativeDecideCount',
    ]) {
      totals[key] += entry[key];
    }
  }

  return { perFile, totals };
}

export function collectVerificationMetrics(root, requirements) {
  const leanSpecDir = join(root, 'lean', 'EestiSpec');
  let verifiedLeanSymbols = 0;
  let totalLeanSymbols = 0;
  let verifiedTestRefs = 0;
  let totalTestRefs = 0;
  const missingSymbols = [];
  const missingAnchors = [];

  for (const req of requirements) {
    totalLeanSymbols += 1;
    const modPath = join(leanSpecDir, `${req.leanModule}.lean`);
    if (existsSync(modPath)) {
      const modSrc = stripLeanCommentsAndStrings(readFileSync(modPath, 'utf8'));
      const escaped = req.leanSymbol.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      const declRe = new RegExp(`\\b(def|theorem|structure|inductive|abbrev|example)\\s+${escaped}\\b`);
      if (declRe.test(modSrc)) {
        verifiedLeanSymbols += 1;
      } else {
        missingSymbols.push(`${req.code}: ${req.leanModule}.${req.leanSymbol}`);
      }
    } else {
      missingSymbols.push(`${req.code}: missing module ${req.leanModule}.lean`);
    }

    for (const ref of req.tests) {
      totalTestRefs += 1;
      const testPath = join(root, ref.file);
      if (existsSync(testPath) && readFileSync(testPath, 'utf8').includes(ref.anchor)) {
        verifiedTestRefs += 1;
      } else {
        missingAnchors.push(`${req.code}: ${ref.file} :: ${ref.anchor}`);
      }
    }
  }

  return {
    totalLeanSymbols,
    verifiedLeanSymbols,
    symbolVerificationPercent: totalLeanSymbols === 0 ? 0 : Math.floor((100 * verifiedLeanSymbols) / totalLeanSymbols),
    totalTestRefs,
    verifiedTestRefs,
    anchorVerificationPercent: totalTestRefs === 0 ? 0 : Math.floor((100 * verifiedTestRefs) / totalTestRefs),
    missingSymbols,
    missingAnchors,
  };
}

function collectRepoTestCounts(root) {
  const rustFiles = listFiles(join(root, 'backend'), (_, name) => name.endsWith('.rs'));
  const rustTests = rustFiles.reduce((acc, file) => {
    const src = readFileSync(file, 'utf8');
    return acc + countMatches(src, /#\[(?:tokio::|actix_web::)?test\]/g);
  }, 0);

  const featureFiles = [
    ...listFiles(join(root, 'backend'), (_, name) => name.endsWith('.feature')),
    ...listFiles(join(root, 'frontend', 'tests', 'features'), (_, name) => name.endsWith('.feature')),
  ];
  const gherkinScenarios = featureFiles.reduce((acc, file) => {
    const src = readFileSync(file, 'utf8');
    return acc + countMatches(src, /^\s*Сценарий:/gm);
  }, 0);

  const jsTestFiles = [
    ...listFiles(join(root, 'frontend', 'tests'), (_, name) => /\.(?:test|spec)\.(?:ts|mjs|js)$/.test(name)),
    ...listFiles(join(root, 'tools'), (_, name) => /^test_.*\.(?:mjs|ts|js)$/.test(name)),
  ];
  const jsTests = jsTestFiles.reduce((acc, file) => {
    const src = readFileSync(file, 'utf8');
    return acc + countMatches(src, /^\s*(?:it|test)(?:\.(?:each|fails|only|skip))?\s*\(/gm);
  }, 0);

  const pyTestFiles = listFiles(join(root, 'tools'), (_, name) => /^test_.*\.py$/.test(name));
  const pythonTests = pyTestFiles.reduce((acc, file) => {
    const src = readFileSync(file, 'utf8');
    return acc + countMatches(src, /^\s*def test_/gm);
  }, 0);

  return {
    rustTests,
    gherkinScenarios,
    jsTests,
    pythonTests,
    total: rustTests + gherkinScenarios + jsTests + pythonTests,
  };
}

export function collectLeanMetrics({ root = defaultRoot, runLake = true } = {}) {
  const leanDir = join(root, 'lean');
  const lakeBin = runLake ? findLakeBinary() : null;
  let requirements;
  let leanMetrics = null;
  let source = 'fallback';

  if (lakeBin) {
    const reqStdout = execFileSync(lakeBin, ['exe', '-q', 'eesti-spec-check', '--json'], {
      cwd: leanDir,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'inherit'],
    });
    requirements = parseJsonLine(reqStdout, '[', 'eesti-spec-check --json');

    const metStdout = execFileSync(lakeBin, ['exe', '-q', 'eesti-spec-check', '--metrics-json'], {
      cwd: leanDir,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'inherit'],
    });
    leanMetrics = parseJsonLine(metStdout, '{', 'eesti-spec-check --metrics-json');
    source = 'lake';
  } else {
    requirements = parseTraceabilityFallback(root);
  }

  const traceability = computeTraceabilityMetrics(requirements);
  const leanSources = collectLeanSourceMetrics(root);
  const verification = collectVerificationMetrics(root, requirements);
  const repoTests = collectRepoTestCounts(root);

  return {
    source,
    traceability,
    leanMetrics,
    leanSources,
    verification,
    repoTests,
  };
}

function fmtAvg(x100) {
  return (x100 / 100).toFixed(2);
}

export function formatMetricsText(m) {
  const t = m.traceability;
  const s = m.leanSources.totals;
  const v = m.verification;
  const r = m.repoTests;
  const lines = [
    `Lean specification metrics (source: ${m.source})`,
    `  Requirements: ${t.coveredRequirements}/${t.totalRequirements} covered (${t.coveragePercent}%)`,
    `  Test references: ${t.totalTestRefs} across ${t.uniqueTestFiles} files (min=${t.minTestsPerRequirement}, avg=${fmtAvg(t.avgTestsPerRequirementX100)}, max=${t.maxTestsPerRequirement})`,
    `  Verification: Lean symbols ${v.verifiedLeanSymbols}/${v.totalLeanSymbols} (${v.symbolVerificationPercent}%), test anchors ${v.verifiedTestRefs}/${v.totalTestRefs} (${v.anchorVerificationPercent}%)`,
    `  Lean sources: ${s.files} files, ${s.codeLines}/${s.totalLines} code/total lines, ${s.theorems} theorems/examples, ${s.defs} defs/abbrevs, ${s.structures} structures, ${s.inductives} inductives`,
    `  Forbidden tokens: sorry=${s.sorryCount}, axiom=${s.axiomCount}, native_decide=${s.nativeDecideCount}`,
    `  Repository tests detected: ${r.total} (Rust=${r.rustTests}, Gherkin=${r.gherkinScenarios}, JS/TS=${r.jsTests}, Python=${r.pythonTests})`,
    '  By test suite:',
    ...Object.entries(t.bySuite).map(([suite, count]) => `    - ${suite}: ${count}`),
    '  By domain (reqs / test refs):',
    ...Object.entries(t.byDomain).map(([domain, val]) => `    - ${domain}: ${val.requirements} / ${val.testRefs}`),
    '  By Lean module (reqs / test refs):',
    ...Object.entries(t.byModule).map(([mod, val]) => `    - ${mod}: ${val.requirements} / ${val.testRefs}`),
  ];
  return lines.join('\n');
}

export function formatMetricsMarkdown(m) {
  const t = m.traceability;
  const s = m.leanSources.totals;
  const v = m.verification;
  const r = m.repoTests;
  const lines = [
    '## Lean specification metrics',
    '',
    '| Metric | Value |',
    '|---|---|',
    `| Source | \`${m.source}\` |`,
    `| Requirements covered | ${t.coveredRequirements} / ${t.totalRequirements} (${t.coveragePercent}%) |`,
    `| Test references | ${t.totalTestRefs} (${t.uniqueTestFiles} unique files) |`,
    `| Tests per requirement | min ${t.minTestsPerRequirement} / avg ${fmtAvg(t.avgTestsPerRequirementX100)} / max ${t.maxTestsPerRequirement} |`,
    `| Verified Lean symbols | ${v.verifiedLeanSymbols} / ${v.totalLeanSymbols} (${v.symbolVerificationPercent}%) |`,
    `| Verified test anchors | ${v.verifiedTestRefs} / ${v.totalTestRefs} (${v.anchorVerificationPercent}%) |`,
    `| Lean files / code lines | ${s.files} files / ${s.codeLines} code (${s.totalLines} total) |`,
    `| Declarations | ${s.theorems} theorems/examples, ${s.defs} defs/abbrevs, ${s.structures} structures, ${s.inductives} inductives |`,
    `| Forbidden tokens | sorry=${s.sorryCount}, axiom=${s.axiomCount}, native_decide=${s.nativeDecideCount} |`,
    `| Repo tests detected | ${r.total} (Rust ${r.rustTests}, Gherkin ${r.gherkinScenarios}, JS/TS ${r.jsTests}, Python ${r.pythonTests}) |`,
    '',
    '### By domain',
    '',
    '| Domain | Requirements | Test refs |',
    '|---|---:|---:|',
    ...Object.entries(t.byDomain).map(([domain, val]) => `| \`${domain}\` | ${val.requirements} | ${val.testRefs} |`),
    '',
    '### By test suite',
    '',
    '| Suite | Test refs |',
    '|---|---:|',
    ...Object.entries(t.bySuite).map(([suite, count]) => `| \`${suite}\` | ${count} |`),
    '',
    '### By Lean module',
    '',
    '| Module | Requirements | Test refs |',
    '|---|---:|---:|',
    ...Object.entries(t.byModule).map(([mod, val]) => `| \`${mod}\` | ${val.requirements} | ${val.testRefs} |`),
    '',
  ];
  return lines.join('\n');
}

const isMain = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  const args = new Set(process.argv.slice(2));
  const metrics = collectLeanMetrics();
  if (args.has('--json')) {
    console.log(JSON.stringify(metrics, null, 2));
  } else if (args.has('--markdown')) {
    console.log(formatMetricsMarkdown(metrics));
  } else {
    console.log(formatMetricsText(metrics));
  }
}
