import MagicString from 'magic-string';
import { TraceMap, originalPositionFor, sourceContentFor } from '@jridgewell/trace-mapping';
import { walk } from 'estree-walker';
import { parseAst, type Plugin } from 'vite';
import type { Node } from 'estree';

export const GENERATED_EMPTY_TEXT = '__svelte_generated_empty_text__';

type PositionedNode = Node & { start: number; end: number };

function positionAt(code: string, offset: number) {
  const lines = code.slice(0, offset).split('\n');
  return { line: lines.length, column: lines.at(-1)!.length };
}

function containsLogicalExpression(node: Node): boolean {
  let found = false;
  walk(node, { enter(child) { if (child.type === 'LogicalExpression') found = true; } });
  return found;
}

// Svelte добавляет `?? ''` к интерполяциям даже гарантированных строк и чисел.
// Отмечаем только такие ветки в шаблоне; написанные вручную ветки остаются.
export function markGeneratedTextFallbacks(code: string, map: ConstructorParameters<typeof TraceMap>[0], filename: string) {
  if (code.includes(GENERATED_EMPTY_TEXT)) throw new Error(`Reserved coverage marker in ${filename}`);
  const trace = new TraceMap(map);
  const output = new MagicString(code);
  let changed = false;

  walk(parseAst(code) as Node, {
    enter(node) {
      if (node.type !== 'LogicalExpression' || node.operator !== '??'
        || node.right.type !== 'Literal' || node.right.value !== ''
        || containsLogicalExpression(node.left)) return;

      const located = node as PositionedNode;
      const start = originalPositionFor(trace, positionAt(code, (node.right as PositionedNode).start));
      const end = originalPositionFor(trace, positionAt(code, located.end - 1));
      if (!start.source?.endsWith('.svelte') || start.source !== end.source || start.line === null || end.line === null) return;
      const source = sourceContentFor(trace, start.source);
      if (source === null) return;
      const scriptEnd = source.lastIndexOf('</script>');
      const markupStart = scriptEnd < 0 ? 0 : scriptEnd + '</script>'.length;
      // У начала сгенерированного выражения mapping может отсутствовать.
      // Проверяем именно пустую подстановку; авторский ?? в шаблоне запрещает фильтр.
      const offset = source.split('\n').slice(0, end.line - 1).join('\n').length
        + (end.line > 1 ? 1 : 0) + (end.column ?? 0);
      if (offset < markupStart || source.slice(markupStart).includes('??')) return;
      const right = node.right as PositionedNode;
      output.overwrite(right.start, right.end, GENERATED_EMPTY_TEXT);
      changed = true;
    },
  });

  if (!changed) return;
  output.prepend(`const ${GENERATED_EMPTY_TEXT} = '';\n`);
  return { code: output.toString(), map: output.generateMap({ hires: true, source: filename, includeContent: true }) };
}

// ignoreNode касается только отмеченной ветки. Вложенная авторская логика
// не фильтруется (и не отмечается выше из-за схлопывания веток в V8 remapper).
export function isGeneratedTextFallback(node: { type: string; operator?: string; right?: { type: string; name?: unknown } }, type: string): boolean {
  return type === 'branch' && node.type === 'LogicalExpression' && node.operator === '??'
    && node.right?.type === 'Identifier' && node.right.name === GENERATED_EMPTY_TEXT;
}

export function svelteSourceCoverage(): Plugin {
  return {
    name: 'svelte-source-coverage',
    enforce: 'post',
    apply: 'serve',
    transform(code, id) {
      if (id.includes('/src/') && code.includes(GENERATED_EMPTY_TEXT)) throw new Error(`Reserved coverage marker in ${id}`);
      if (!process.env.VITEST || process.env.RAW_SVELTE_COVERAGE || !id.endsWith('.svelte')) return;
      return markGeneratedTextFallbacks(code, JSON.stringify(this.getCombinedSourcemap()), id);
    },
  };
}
