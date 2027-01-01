import { describe, it } from 'vitest';

export interface ParsedStep {
  keyword: string;
  text: string;
  table: string[][];
}

export interface ParsedScenario {
  title: string;
  steps: ParsedStep[];
}

export interface ParsedFeature {
  title: string;
  background: ParsedStep[];
  scenarios: ParsedScenario[];
}

export type StepHandler<C> = (ctx: C, ...args: string[]) => void | Promise<void>;

export interface RegisteredStep<C> {
  pattern: RegExp;
  handler: (ctx: C, match: RegExpMatchArray, table: string[][]) => void | Promise<void>;
}

const STEP_RE = /^(Дано|Когда|Тогда|И|Но|Given|When|Then|And|But)\s+(.+)$/;

export function parseFeature(source: string): ParsedFeature {
  let title = '';
  const background: ParsedStep[] = [];
  const scenarios: ParsedScenario[] = [];
  let activeSteps: ParsedStep[] | null = null;
  let lastStep: ParsedStep | null = null;

  for (const [index, rawLine] of source.split(/\r?\n/).entries()) {
    const line = rawLine.trim();
    if (!line || line.startsWith('#')) continue;

    if (line.startsWith('Функция:') || line.startsWith('Feature:')) {
      title = line.replace(/^(?:Функция|Feature):/, '').trim();
      activeSteps = null;
      lastStep = null;
      continue;
    }

    if (line.startsWith('Предыстория:') || line.startsWith('Background:')) {
      activeSteps = background;
      lastStep = null;
      continue;
    }

    if (line.startsWith('Сценарий:') || line.startsWith('Scenario:')) {
      const scenarioTitle = line.replace(/^(?:Сценарий|Scenario):/, '').trim();
      const scenario: ParsedScenario = { title: scenarioTitle, steps: [] };
      scenarios.push(scenario);
      activeSteps = scenario.steps;
      lastStep = null;
      continue;
    }

    if (line.startsWith('|') && line.endsWith('|')) {
      if (!lastStep) {
        throw new SyntaxError(`Таблица без шага на строке ${index + 1}: ${line}`);
      }
      const cells = line
        .slice(1, -1)
        .split('|')
        .map((cell) => cell.trim());
      lastStep.table.push(cells);
      continue;
    }

    const stepMatch = line.match(STEP_RE);
    if (stepMatch) {
      if (!activeSteps) {
        throw new SyntaxError(`Шаг вне сценария на строке ${index + 1}: ${line}`);
      }
      const step: ParsedStep = { keyword: stepMatch[1], text: stepMatch[2], table: [] };
      activeSteps.push(step);
      lastStep = step;
      continue;
    }

    // Допускаем многострочное описание функции до первого Background / Scenario.
    if (title && !activeSteps && scenarios.length === 0 && background.length === 0) {
      continue;
    }

    throw new SyntaxError(`Неизвестная строка Gherkin #${index + 1}: ${line}`);
  }

  if (!title) {
    throw new SyntaxError('В feature-файле отсутствует заголовок Функция / Feature');
  }
  return { title, background, scenarios };
}

export class StepRegistry<C> {
  private steps: RegisteredStep<C>[] = [];

  define(pattern: RegExp, fn: StepHandler<C>, tableHandler?: (ctx: C, table: string[][], ...args: string[]) => void | Promise<void>) {
    this.steps.push({
      pattern,
      handler: (ctx, match, table) => {
        const groups = match.slice(1).map((item) => item ?? '');
        if (tableHandler) return tableHandler(ctx, table, ...groups);
        return fn(ctx, ...groups);
      },
    });
  }

  async runStep(ctx: C, step: ParsedStep) {
    const matches: { def: RegisteredStep<C>; match: RegExpMatchArray }[] = [];
    for (const def of this.steps) {
      const match = step.text.match(def.pattern);
      if (match) matches.push({ def, match });
    }
    if (matches.length === 0) {
      throw new Error(`Шаг Gherkin не реализован: "${step.keyword} ${step.text}"`);
    }
    if (matches.length > 1) {
      throw new Error(`Шаг Gherkin совпал с несколькими определениями: "${step.text}"`);
    }
    await matches[0].def.handler(ctx, matches[0].match, step.table);
  }
}

export function runFeature<C>(featureSource: string, createContext: () => C, registry: StepRegistry<C>) {
  const feature = parseFeature(featureSource);
  describe(feature.title, () => {
    for (const scenario of feature.scenarios) {
      it(scenario.title, async () => {
        const ctx = createContext();
        for (const step of [...feature.background, ...scenario.steps]) {
          await registry.runStep(ctx, step);
        }
      });
    }
  });
}
