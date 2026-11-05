import { describe, expect, it } from 'vitest';
import { compile } from 'svelte/compiler';
import { convert } from 'ast-v8-to-istanbul';
import { TraceMap, originalPositionFor } from '@jridgewell/trace-mapping';
import { walk } from 'estree-walker';
import { parseAst } from 'vite';
import type { LogicalExpression, Node, VariableDeclarator } from 'estree';
import { markGeneratedTextFallbacks, GENERATED_EMPTY_TEXT, isGeneratedTextFallback } from './coverage/svelte';

const filename = '/fixtures/Counter.svelte';

function fixture(source: string) {
  const compiled = compile(source, { filename });
  const marked = markGeneratedTextFallbacks(compiled.js.code, compiled.js.map, filename);
  return { source, compiled, marked, code: marked?.code ?? compiled.js.code };
}

function logicalExpressions(code: string): LogicalExpression[] {
  const nodes: LogicalExpression[] = [];
  walk(parseAst(code) as Node, {
    enter(node) {
      if (node.type === 'LogicalExpression') nodes.push(node);
    },
  });
  return nodes;
}

function positionAt(code: string, offset: number) {
  const before = code.slice(0, offset).split('\n');
  return { line: before.length, column: before.at(-1)!.length };
}

async function branches(code: string, ignoreGenerated: boolean) {
  const coverage = await convert({
    code,
    ast: parseAst(code),
    coverage: { url: `file://${filename}`, functions: [] },
    ignoreNode: ignoreGenerated ? isGeneratedTextFallback : undefined,
  });
  return Object.values(coverage).flatMap((file) => Object.values(file.branchMap));
}

it('отмечает только добавленные компилятором подстановки пустого текста', () => {
  const source = '<script>export let count = 0;</script>\n<p>Count: {count}</p>';
  expect(fixture(source).marked?.code).toContain(GENERATED_EMPTY_TEXT);
});

describe('авторские логические выражения сохраняются в branchMap', () => {
  it.each([
    '<script>export let value; const actual = value ?? \'\';</script>\n<p>Value: {value}</p>',
    `<script>
      export let value;
      const actual = value
        ?? '';
    </script>
    <p>Value: {value}</p>`,
  ])('не исключает авторский ?? в script: %s', async (source) => {
    const { code } = fixture(source);
    const expressions = logicalExpressions(code);
    const authored = expressions.filter((node) => !isGeneratedTextFallback(node, 'branch'));
    expect(authored).toHaveLength(1);
    expect(authored[0].operator).toBe('??');
    expect(expressions.some((node) => isGeneratedTextFallback(node, 'branch'))).toBe(true);

    const retained = await branches(code, true);
    const raw = await branches(code, false);
    expect(retained).toHaveLength(1);
    expect(raw.length).toBeGreaterThan(retained.length);
    expect(retained[0].type).toBe('binary-expr');
    expect(retained[0].locations).toHaveLength(2);
    expect(retained[0].loc.start).toEqual(positionAt(code, (authored[0] as LogicalExpression & { start: number }).start));
  });

  it.each([
    ['nullish', "value ?? ''", '??'],
    ['multiline nullish', "value\n  ?? ''", '??'],
    ['OR', "value || 'fallback'", '||'],
    ['AND', "value && 'yes'", '&&'],
    ['nested OR', "(value || other) || 'fallback'", '||'],
    ['nested AND', "(value && other) && 'yes'", '&&'],
    ['nested nullish', "(value ?? other) ?? ''", '??'],
  ])('сохраняет %s внутри интерполяции при схлопывании V8', async (_, expression, operator) => {
    const { code } = fixture(`<script>export let value; export let other;</script>\n<p>Value: {${expression}}</p>`);
    const expressions = logicalExpressions(code);
    expect(expressions.some((node) => node.operator === operator)).toBe(true);
    expect(expressions.every((node) => !isGeneratedTextFallback(node, 'branch'))).toBe(true);

    const raw = await branches(code, false);
    const retained = await branches(code, true);
    expect(retained).toEqual(raw);
    expect(retained.length).toBeGreaterThan(0);
    expect(retained.every((branch) => branch.type === 'binary-expr')).toBe(true);
    expect(retained.flatMap((branch) => branch.locations).length).toBeGreaterThanOrEqual(2);
  });

  it('не исключает авторские ??, && или || при прямом вызове фильтра', () => {
    for (const code of ["value ?? ''", "value && ''", "value || ''"]) {
      expect(isGeneratedTextFallback(logicalExpressions(code)[0], 'branch')).toBe(false);
    }
    const generated = logicalExpressions(`value ?? ${GENERATED_EMPTY_TEXT}`)[0];
    expect(isGeneratedTextFallback(generated, 'branch')).toBe(true);
    expect(isGeneratedTextFallback(generated, 'statement')).toBe(false);
    expect(isGeneratedTextFallback(generated, 'function')).toBe(false);
  });
});

it('объявляет маркер как ту же пустую строку, что и исходная правая часть ??', () => {
  const { code } = fixture('<script>export let value;</script>\n<p>Value: {value}</p>');
  const declarations: VariableDeclarator[] = [];
  const declarationKinds: string[] = [];
  walk(parseAst(code) as Node, {
    enter(node, parent) {
      if (node.type === 'VariableDeclarator' && node.id.type === 'Identifier' && node.id.name === GENERATED_EMPTY_TEXT) {
        declarations.push(node);
        if (parent?.type === 'VariableDeclaration') declarationKinds.push(parent.kind);
      }
    },
  });
  expect(declarations).toHaveLength(1);
  expect(declarationKinds).toEqual(['const']);
  expect(declarations[0].init).toMatchObject({ type: 'Literal', value: '' });
  expect(logicalExpressions(code).filter((node) => isGeneratedTextFallback(node, 'branch'))).toHaveLength(1);
});

it.each([
  '<script>export let value;</script>\n<p>Value: {value}</p>',
  '{#each [1,2] as value}<p>Count: {value}</p>{/each}',
])('сохраняет цепочку source map до исходного Svelte: %s', (source) => {
  const { code, compiled, marked } = fixture(source);
  expect(marked).toBeDefined();
  const transformedMap = new TraceMap(marked!.map);
  const originalMap = new TraceMap(compiled.js.map);
  const marker = logicalExpressions(code).find((node) => isGeneratedTextFallback(node, 'branch'))!;
  const left = marker.left as Node & { start: number };
  const compiledPosition = originalPositionFor(transformedMap, positionAt(code, left.start));
  expect(compiledPosition.source).toBe(filename);
  expect(compiledPosition.line).not.toBeNull();
  expect(marked!.map.sourcesContent).toEqual([compiled.js.code]);
  const originalPosition = originalPositionFor(originalMap, { line: compiledPosition.line!, column: compiledPosition.column! });
  expect(originalPosition.source).toBe('Counter.svelte');
  expect(originalPosition.line).not.toBeNull();
  const originalLine = source.split('\n')[originalPosition.line! - 1];
  expect(originalLine.slice(originalPosition.column!)).toMatch(/^value/);
});

it('не меняет выражения, для которых компилятор не добавил подстановок', () => {
  expect(fixture('<p>{Math.random()} calls</p>').marked).toBeUndefined();
  expect(fixture('<p>Static text</p>').marked).toBeUndefined();
});

it('требует исходный Svelte-файл и его содержимое в source map', () => {
  const { compiled } = fixture('<script>export let value;</script>\n<p>Value: {value}</p>');
  expect(markGeneratedTextFallbacks(compiled.js.code, { ...compiled.js.map, sources: ['Counter.js'] }, filename)).toBeUndefined();
  expect(markGeneratedTextFallbacks(compiled.js.code, { ...compiled.js.map, sourcesContent: [null] }, filename)).toBeUndefined();
});

it('отклоняет конфликт с зарезервированным маркером вместо исключения авторской ветки', () => {
  const source = `<script>export let value; const ${GENERATED_EMPTY_TEXT} = ''; const actual = value ?? ${GENERATED_EMPTY_TEXT};</script><p>Value: {value}</p>`;
  expect(() => fixture(source)).toThrow(`Reserved coverage marker in ${filename}`);
});
