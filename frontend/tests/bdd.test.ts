import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterAll, afterEach, beforeEach, expect, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within, type RenderResult } from '@testing-library/svelte';
import ExternalCaseTrainer from '../src/lib/ExternalCaseTrainer.svelte';
import HomeworkPage from '../src/lib/HomeworkPage.svelte';
import LihtminevikTrainer from '../src/lib/LihtminevikTrainer.svelte';
import VerbFormRecall from '../src/lib/VerbFormRecall.svelte';
import VerbForms from '../src/lib/VerbForms.svelte';
import VerbTable from '../src/lib/VerbTable.svelte';
import { externalCaseQuestions } from '../src/lib/externalCaseQuestions';
import { HOMEWORK_STORAGE_KEY, patternWords } from '../src/lib/homework';
import { lihtminevikVerbs } from '../src/lib/lihtminevikForms';
import { progressStore } from '../src/lib/quiz';
import type { Verb } from '../src/lib/sources';
import { StepRegistry, runFeature } from './bdd/gherkin';

interface PostedProgress {
  word: string;
  correct: boolean;
  answer: string;
}

interface BddContext {
  view?: RenderResult<any>;
  verbs: Verb[];
  postedProgress: PostedProgress[];
  submitPrevented: boolean;
}

const here = dirname(fileURLToPath(import.meta.url));

function readFeature(name: string): string {
  return readFileSync(resolve(here, 'features', name), 'utf8');
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function jsonResponse(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), { status, headers: { 'Content-Type': 'application/json' } });
}

function findButton(label: string): HTMLButtonElement {
  const exact = screen.queryByRole('button', { name: label }) as HTMLButtonElement | null;
  if (exact) return exact;
  return screen.getByRole('button', { name: new RegExp(escapeRegExp(label)) }) as HTMLButtonElement;
}

function installFetchMock(ctx: BddContext) {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = typeof input === 'string' ? input : input.toString();
      if (url === '/api/verbs') return jsonResponse(ctx.verbs);
      if (url === '/api/progress' && init?.method === 'POST') {
        const body = JSON.parse(String(init.body ?? '{}')) as PostedProgress;
        ctx.postedProgress.push(body);
        return jsonResponse({
          word: body.word.toLowerCase(),
          correct_count: body.correct ? 1 : 0,
          wrong_count: body.correct ? 0 : 1,
          streak: body.correct ? 1 : 0,
          last_correct_at: body.correct ? '2026-11-25T00:00:00Z' : null,
          last_answered_at: '2026-11-25T00:00:00Z',
        });
      }
      if (url === '/api/progress' || url.startsWith('/api/answers?')) return jsonResponse([]);
      return jsonResponse([]);
    }),
  );
}

let activeContext: BddContext | null = null;

beforeEach(() => {
  localStorage.clear();
  progressStore.set(new Map());
  activeContext = { verbs: [], postedProgress: [], submitPrevented: false };
  installFetchMock(activeContext);
});

afterEach(() => {
  cleanup();
  localStorage.clear();
  activeContext = null;
});

function createContext(): BddContext {
  return activeContext!;
}

const steps = new StepRegistry<BddContext>();

// ---------- Общие шаги UI ----------

steps.define(/^пользователь нажимает кнопку "([^"]+)"$/, async (_ctx, label) => {
  await fireEvent.click(findButton(label));
});

steps.define(/^на экране виден текст "([^"]+)"$/, (_ctx, text) => {
  const matches = screen.queryAllByText((content) => content.includes(text));
  expect(matches.length, `Текст "${text}" не найден`).toBeGreaterThan(0);
});

steps.define(/^пользователь нажимает фильтр уровня "([^"]+)"$/, async (_ctx, level) => {
  await fireEvent.click(screen.getByRole('button', { name: level, exact: true }));
});

steps.define(/^отображается счётчик "([^"]+)"$/, (_ctx, text) => {
  expect(screen.getByText(text)).toBeTruthy();
});

// ---------- Сценарии #le-l-lt ----------

steps.define(/^открыт тренажёр падежей "-le, -l, -lt"$/, (ctx) => {
  ctx.view = render(ExternalCaseTrainer);
});

steps.define(/^пользователь выбирает окончание "([^"]+)"$/, async (_ctx, ending) => {
  await fireEvent.click(screen.getByRole('radio', { name: ending, exact: true }));
});

steps.define(/^в области статуса виден текст "([^"]+)"$/, (_ctx, text) => {
  expect(screen.getByRole('status').textContent).toContain(text);
});

steps.define(/^пользователь проходит до предложения с двумя пропусками$/, async () => {
  for (let step = 0; step < externalCaseQuestions.length; step++) {
    if (screen.queryAllByRole('group', { name: /^Lõpp/ }).length === 2) return;
    const counter = screen.getByText(/^\d+ \/ \d+$/).textContent!;
    const idx = Number(counter.split('/')[0].trim()) - 1;
    const item = externalCaseQuestions[idx];
    await fireEvent.click(screen.getByRole('radio', { name: `-${item.answers[0]}`, exact: true }));
    await fireEvent.click(findButton('Kontrolli'));
    await fireEvent.click(findButton('Edasi'));
  }
});

steps.define(/^видны (\d+) группы выбора окончаний и кнопка "([^"]+)" неактивна$/, (_ctx, count, button) => {
  expect(screen.getAllByRole('group', { name: /^Lõpp/ })).toHaveLength(Number(count));
  expect(findButton(button).disabled).toBe(true);
});

steps.define(/^в группе (\d+) выбрано окончание "([^"]+)", а кнопка "([^"]+)" ещё неактивна$/, async (_ctx, groupNum, ending, button) => {
  const groups = screen.getAllByRole('group', { name: /^Lõpp/ });
  await fireEvent.click(within(groups[Number(groupNum) - 1]).getByRole('radio', { name: ending, exact: true }));
  expect(findButton(button).disabled).toBe(true);
});

steps.define(/^в группе (\d+) выбрано окончание "([^"]+)"$/, async (_ctx, groupNum, ending) => {
  const groups = screen.getAllByRole('group', { name: /^Lõpp/ });
  await fireEvent.click(within(groups[Number(groupNum) - 1]).getByRole('radio', { name: ending, exact: true }));
});

steps.define(/^кнопка "([^"]+)" активна$/, (_ctx, button) => {
  expect(findButton(button).disabled).toBe(false);
});

steps.define(/^пользователь проходит все (\d+) фраз падежей с первой ошибкой "([^"]+)"$/, async (_ctx, total, wrongChoice) => {
  expect(externalCaseQuestions).toHaveLength(Number(total));
  for (const [index, item] of externalCaseQuestions.entries()) {
    const groups = screen.getAllByRole('group', { name: /^Lõpp/ });
    for (const [gap, answer] of item.answers.entries()) {
      const choice = index === 0 ? wrongChoice : `-${answer}`;
      await fireEvent.click(within(groups[gap]).getByRole('radio', { name: choice, exact: true }));
    }
    await fireEvent.click(findButton('Kontrolli'));
    await fireEvent.click(screen.getByRole('button', { name: /Edasi|Tulemus/ }));
  }
});

steps.define(/^заголовок результата содержит "([^"]+)"$/, (_ctx, text) => {
  expect(screen.getByRole('heading', { name: new RegExp(escapeRegExp(text)) })).toBeTruthy();
});

steps.define(/^пользователь вводит ответ местоимения "([^"]*)" и нажимает "([^"]+)"$/, async (_ctx, value, button) => {
  const input = screen.getByRole('textbox', { name: /Vastus/ });
  await fireEvent.input(input, { target: { value } });
  await fireEvent.click(findButton(button));
});

steps.define(/^поле ответа местоимения пустое$/, () => {
  const input = screen.getByRole('textbox', { name: /Vastus/ }) as HTMLInputElement;
  expect(input.value).toBe('');
});

// ---------- Сценарии #kodutoo ----------

steps.define(/^открыта страница домашнего задания$/, (ctx) => {
  ctx.view = render(HomeworkPage);
});

steps.define(/^видны все 6 новых слов узоров с 6 образцами узоров$/, (ctx) => {
  for (const item of patternWords) {
    expect(screen.getByText(item.word)).toBeTruthy();
  }
  expect(ctx.view!.container.querySelectorAll('.pattern-swatch')).toHaveLength(6);
});

steps.define(/^ссылка "([^"]+)" ведёт на "([^"]+)"$/, (_ctx, label, url) => {
  const link = screen.getByRole('link', { name: new RegExp(escapeRegExp(label)) }) as HTMLAnchorElement;
  expect(link.href).toBe(url);
});

steps.define(/^на странице домашнего задания (\d+) предложений и счётчик "([^"]+)"$/, (ctx, count, counter) => {
  expect(ctx.view!.container.querySelectorAll('.sentence-list > li')).toHaveLength(Number(count));
  expect(screen.getByText(new RegExp(escapeRegExp(counter)))).toBeTruthy();
});

steps.define(
  /^в предложении (\d+) домашнего задания введены ответы "([^"]+)" и "([^"]+)" и нажата проверка строки$/,
  async (ctx, rowNumber, first, second) => {
    const row = ctx.view!.container.querySelectorAll('.sentence-list > li')[Number(rowNumber) - 1]!;
    const inputs = row.querySelectorAll('input');
    expect(inputs).toHaveLength(2);
    await fireEvent.input(inputs[0], { target: { value: first } });
    await fireEvent.input(inputs[1], { target: { value: second } });
    await fireEvent.click(screen.getByRole('button', { name: `Kontrolli lauset ${rowNumber}` }));
  },
);

steps.define(/^оба поля предложения (\d+) отмечены как верные$/, (ctx, rowNumber) => {
  const row = ctx.view!.container.querySelectorAll('.sentence-list > li')[Number(rowNumber) - 1]!;
  const inputs = [...row.querySelectorAll('input')];
  expect(inputs).toHaveLength(2);
  expect(inputs.every((input) => input.classList.contains('right'))).toBe(true);
});

steps.define(
  /^в предложении (\d+) введён ответ "([^"]+)" для подсказки "([^"]+)" и нажата проверка строки (\d+)$/,
  async (_ctx, sentenceNum, value, hint, buttonNum) => {
    await fireEvent.input(screen.getByLabelText(`Lause ${sentenceNum}, ${hint}`), { target: { value } });
    await fireEvent.click(screen.getByRole('button', { name: `Kontrolli lauset ${buttonNum}` }));
  },
);

steps.define(/^в предложении (\d+) введён ответ "([^"]+)" для подсказки "([^"]+)"$/, async (_ctx, sentenceNum, value, hint) => {
  await fireEvent.input(screen.getByLabelText(`Lause ${sentenceNum}, ${hint}`), { target: { value } });
});

steps.define(/^поле "([^"]+)" предложения (\d+) отмечено как ошибочное$/, (_ctx, hint, sentenceNum) => {
  const input = screen.getByLabelText(`Lause ${sentenceNum}, ${hint}`);
  expect(input.classList.contains('wrong')).toBe(true);
});

steps.define(/^поле "([^"]+)" отображается, а "([^"]+)" скрыто$/, (_ctx, visibleLabel, hiddenLabel) => {
  expect(screen.getByLabelText(visibleLabel)).toBeTruthy();
  expect(screen.queryByLabelText(hiddenLabel)).toBeNull();
});

steps.define(
  /^пользователь фокусируется на поле "([^"]+)", вставляет букву "([^"]+)" и дописывает "([^"]+)"$/,
  async (ctx, label, letter, tail) => {
    const input = screen.getByLabelText(label) as HTMLInputElement;
    await fireEvent.focusIn(input);
    const bar = ctx.view!.container.querySelector('.sticky-bar') as HTMLElement;
    const letterBtn = within(bar).getByRole('button', { name: letter, exact: true });
    await fireEvent.click(letterBtn);
    await fireEvent.input(input, { target: { value: input.value + tail } });
  },
);

steps.define(/^значение поля "([^"]+)" равно "([^"]+)"$/, (_ctx, label, expected) => {
  expect((screen.getByLabelText(label) as HTMLInputElement).value).toBe(expected);
});

steps.define(/^при повторном открытии страницы значение поля "([^"]+)" остаётся "([^"]+)"$/, (ctx, label, expected) => {
  ctx.view!.unmount();
  ctx.view = render(HomeworkPage);
  expect((screen.getByLabelText(label) as HTMLInputElement).value).toBe(expected);
});

steps.define(/^значение поля "([^"]+)" пустое и сохранённое состояние очищено$/, (_ctx, label) => {
  expect((screen.getByLabelText(label) as HTMLInputElement).value).toBe('');
  expect(localStorage.getItem(HOMEWORK_STORAGE_KEY)).toBeNull();
});

steps.define(
  /^на сервер отправлен ответ по слову "([^"]+)" с результатом (true|false) и текстом "([^"]+)"$/,
  async (ctx, word, verdict, answer) => {
    await vi.waitFor(() => {
      const found = ctx.postedProgress.some(
        (entry) => entry.word === word && entry.correct === (verdict === 'true') && entry.answer === answer,
      );
      expect(found, `Не найден POST /api/progress для ${word}: ${JSON.stringify(ctx.postedProgress)}`).toBe(true);
    });
  },
);

// ---------- Сценарии 814 глаголов и /verb/ ----------

steps.define(/^открыт тренажёр lihtminevik$/, (ctx) => {
  ctx.view = render(LihtminevikTrainer);
});

steps.define(/^в списке выбора глаголов (\d+) вариантов$/, (_ctx, count) => {
  expect((screen.getByRole('combobox') as HTMLSelectElement).options).toHaveLength(Number(count));
});

steps.define(/^выбран глагол "([^"]+)" и введено "([^"]+)" в форму ma$/, async (_ctx, ma, value) => {
  const select = screen.getByRole('combobox') as HTMLSelectElement;
  const index = lihtminevikVerbs.findIndex((verb) => verb.ma === ma);
  expect(index).toBeGreaterThanOrEqual(0);
  await fireEvent.change(select, { target: { selectedIndex: index } });
  await fireEvent.input(screen.getByLabelText(`ma: ${ma}, lihtminevik`), { target: { value } });
});

steps.define(/^активный глагол сменился с "([^"]+)", виден бейдж "([^"]+)" и поле ma очищено$/, (_ctx, prevMa, level) => {
  const select = screen.getByRole('combobox') as HTMLSelectElement;
  expect(select.value).not.toBe(prevMa);
  expect(screen.getByText(level, { selector: '.level' })).toBeTruthy();
  expect((screen.getByLabelText(/^ma: .*lihtminevik$/) as HTMLInputElement).value).toBe('');
});

steps.define(/^пользователь нажимает фильтр уровня "([^"]+)" и ищет глагол по запросу "([^"]+)"$/, async (_ctx, level, query) => {
  await fireEvent.click(screen.getByRole('button', { name: level, exact: true }));
  await fireEvent.input(screen.getByRole('searchbox', { name: /Otsi verbi/ }), { target: { value: query } });
});

steps.define(/^пользователь ищет глагол по запросу "([^"]+)"$/, async (_ctx, query) => {
  await fireEvent.input(screen.getByRole('searchbox', { name: /Otsi verbi/ }), { target: { value: query } });
});

steps.define(/^выбран глагол "([^"]+)"$/, (_ctx, ma) => {
  expect((screen.getByRole('combobox') as HTMLSelectElement).value).toBe(ma);
});

steps.define(/^открыта таблица форм ajavormid$/, (ctx) => {
  ctx.view = render(VerbForms);
});

steps.define(/^видны кнопки уровней "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)"$/, (_ctx, b1, b2, b3, b4) => {
  for (const label of [b1, b2, b3, b4]) {
    expect(screen.getByRole('button', { name: label })).toBeTruthy();
  }
});

steps.define(/^отображается счётчик "([^"]+)" и на экране виден глагол "([^"]+)"$/, (_ctx, counter, verb) => {
  expect(screen.getByText(counter)).toBeTruthy();
  expect(screen.getAllByText(verb).length).toBeGreaterThan(0);
});

steps.define(/^пользователь нажимает кнопку "([^"]+)" и вводит в поиск глаголов "([^"]+)"$/, async (_ctx, button, query) => {
  await fireEvent.click(findButton(button));
  await fireEvent.input(screen.getByRole('searchbox', { name: /Otsi verbi/ }), { target: { value: query } });
});

steps.define(/^открыта таблица глаголов с каталогом API уровней A1, A2 и B1$/, async (ctx) => {
  ctx.verbs = [
    {
      id: 1,
      ma: 'minema',
      da: 'minna',
      n: 'lähen',
      en: 'to go',
      ru: 'идти',
      tr: 'gitmek',
      level: 'A1',
      highlight: '',
      picture: null,
      ma_color: null,
      da_color: null,
      n_color: null,
    },
    {
      id: 68,
      ma: 'abielluma',
      da: 'abielluda',
      n: 'abiellun',
      en: 'to get married',
      ru: 'вступать в брак',
      tr: 'evlenmek',
      level: 'A2',
      highlight: '',
      picture: null,
      ma_color: null,
      da_color: null,
      n_color: null,
    },
    {
      id: 69,
      ma: 'aru saama',
      da: 'aru saada',
      n: 'saan aru',
      en: 'to understand',
      ru: 'понимать',
      tr: 'anlamak',
      level: 'B1',
      highlight: '',
      picture: null,
      ma_color: null,
      da_color: null,
      n_color: null,
    },
  ];
  ctx.view = render(VerbTable);
  await screen.findByRole('button', { name: 'B1 (1)' });
});

steps.define(/^открыт тренажёр вспомнить форму MA\/DA с (\d+) глаголами$/, async (ctx, total) => {
  const count = Number(total);
  ctx.verbs = Array.from({ length: count }, (_, i) => ({
    id: i + 1,
    ma: `verb${i + 1}ma`,
    da: `verb${i + 1}da`,
    n: `verb${i + 1}n`,
    en: `meaning ${i + 1}`,
    ru: `значение ${i + 1}`,
    tr: `anlam ${i + 1}`,
    level: i % 2 === 0 ? 'A1' : 'B1',
    highlight: '',
    picture: null,
    ma_color: null,
    da_color: null,
    n_color: null,
  }));
  ctx.view = render(VerbFormRecall);
  await screen.findByRole('textbox', { name: 'verbivorm: meaning 1' });
});

steps.define(/^на первой странице (\d+) полей ответа$/, (_ctx, count) => {
  expect(screen.getAllByRole('textbox')).toHaveLength(Number(count));
});

steps.define(/^на странице (\d+) полей ответа и подпись "([^"]+)"$/, (_ctx, count, label) => {
  expect(screen.getAllByRole('textbox')).toHaveLength(Number(count));
  expect(screen.getByText(label)).toBeTruthy();
});

steps.define(/^на странице (\d+) полей ответа$/, (_ctx, count) => {
  expect(screen.getAllByRole('textbox')).toHaveLength(Number(count));
});

steps.define(/^загружена страница \/verb\/ со скриптом search\.js$/, () => {
  document.body.innerHTML = `
    <form class="search" role="search">
      <input id="verb-search" type="search">
      <div class="level-filters" role="group">
        <button type="button" data-level-filter="" aria-pressed="true">Kõik</button>
        <button type="button" data-level-filter="A1" aria-pressed="false">A1</button>
        <button type="button" data-level-filter="A2" aria-pressed="false">A2</button>
        <button type="button" data-level-filter="B1" aria-pressed="false">B1</button>
      </div>
      <output id="verb-count"></output>
    </form>
    <p id="verb-empty" hidden>Ühtegi sobivat verbi ei leitud.</p>
    <div id="verb-cards">
      <section class="card" data-lemma="uskuma" data-level="A1"><h2>uskuma</h2><p class="card-translation">to believe · верить · inanmak</p></section>
      <section class="card" data-lemma="minema" data-level="A1"><h2>minema</h2><p class="card-translation">to go · идти · gitmek</p></section>
      <section class="card" data-lemma="aru saama" data-level="B1"><h2>aru saama</h2><p class="card-translation">to understand · понимать · anlamak</p></section>
    </div>`;
  const script = readFileSync(resolve(here, '..', 'public', 'verb', 'search.js'), 'utf8');
  new Function('document', script)(document);
});

steps.define(/^в справочнике \/verb\/ нажата кнопка уровня "([^"]+)"$/, (_ctx, level) => {
  const attr = level === 'Kõik' ? '' : level;
  document.querySelector<HTMLButtonElement>(`[data-level-filter="${attr}"]`)!.click();
});

steps.define(/^в справочнике \/verb\/ нажата кнопка уровня "([^"]+)" и введён поиск "([^"]+)"$/, (_ctx, level, query) => {
  const attr = level === 'Kõik' ? '' : level;
  document.querySelector<HTMLButtonElement>(`[data-level-filter="${attr}"]`)!.click();
  const input = document.querySelector<HTMLInputElement>('#verb-search')!;
  input.value = query;
  input.dispatchEvent(new Event('input'));
});

steps.define(/^счётчик \/verb\/ показывает "([^"]+)" и виден только глагол "([^"]+)"$/, (_ctx, counter, lemma) => {
  expect(document.querySelector('#verb-count')!.textContent).toBe(counter);
  const visible = [...document.querySelectorAll<HTMLElement>('.card')]
    .filter((card) => !card.hidden)
    .map((card) => card.dataset.lemma);
  expect(visible).toEqual([lemma]);
});

steps.define(/^пользователь отправляет форму поиска \/verb\/$/, (ctx) => {
  const form = document.querySelector<HTMLFormElement>('form.search')!;
  const event = new Event('submit', { cancelable: true });
  form.dispatchEvent(event);
  ctx.submitPrevented = event.defaultPrevented;
});

steps.define(/^отправка формы \/verb\/ предотвращена$/, (ctx) => {
  expect(ctx.submitPrevented).toBe(true);
});

let seoDistDir = '';

// Тест выполняет настоящую `vite build` во временный каталог: так проверяются плагин seo-pages из
// vite.config.ts и сам генератор, а frontend/dist на шаге тестов может отсутствовать (как в CI).
const frontendDir = resolve(here, '..');
const viteBin = resolve(frontendDir, 'node_modules', 'vite', 'bin', 'vite.js');

afterAll(() => {
  if (seoDistDir) rmSync(seoDistDir, { recursive: true, force: true });
});

function readDistFile(relPath: string): string {
  return readFileSync(resolve(seoDistDir, relPath), 'utf8');
}

steps.define(/^прочитана директория сборки dist тренажёра ee\.hara\.center$/, () => {
  if (seoDistDir) return;
  seoDistDir = mkdtempSync(join(tmpdir(), 'ee-seo-dist-'));
  execFileSync(process.execPath, [viteBin, 'build', '--outDir', seoDistDir, '--emptyOutDir'], {
    cwd: frontendDir,
    env: { ...process.env, NODE_ENV: 'production' },
    stdio: 'pipe',
  });
});

steps.define(
  /^каждый SEO-гайд имеет canonical, OG\/Twitter, JSON-LD FAQPage и BreadcrumbList и ссылку в тренажёр:$/,
  () => {},
  (_ctx, table) => {
    const rows = table.slice(1);
    expect(rows.length).toBe(4);
    for (const [slug, anchor] of rows) {
      const html = readDistFile(resolve(seoDistDir, slug, 'index.html'));
      const expectedCanonical = `https://ee.hara.center/${slug}/`;
      expect(html).toContain(`<link rel="canonical" href="${expectedCanonical}" />`);
      expect(html).toContain(`<meta property="og:url" content="${expectedCanonical}" />`);
      expect(html).toContain('property="og:title"');
      expect(html).toContain('name="twitter:card" content="summary_large_image"');
      expect(html).toContain(`href="/${anchor}"`);

      const ldMatches = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)];
      const ldTypes = ldMatches.map((m) => (JSON.parse(m[1]) as { '@type'?: string })['@type']);
      expect(ldTypes).toContain('BreadcrumbList');
      expect(ldTypes).toContain('FAQPage');
    }
  },
);

steps.define(/^в файле "([^"]+)" из dist содержатся все 5 канонических URL гайдов и главной страницы$/, (_ctx, fileName) => {
  const xml = readDistFile(fileName);
  const locs = [...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => m[1]);
  expect(locs).toEqual([
    'https://ee.hara.center/',
    'https://ee.hara.center/14-kaanet/',
    'https://ee.hara.center/a2-b1-eksam/',
    'https://ee.hara.center/tegusona-vormid/',
    'https://ee.hara.center/igapaevased-fraasid/',
  ]);
});

steps.define(/^в файле "([^"]+)" из dist указан "([^"]+)"$/, (_ctx, fileName, expectedLine) => {
  const content = readDistFile(fileName);
  expect(content).toContain(expectedLine);
});

steps.define(/^в файле "([^"]+)" из dist перечислены все 4 гайда$/, (_ctx, fileName) => {
  const llms = readDistFile(fileName);
  for (const slug of ['14-kaanet', 'a2-b1-eksam', 'tegusona-vormid', 'igapaevased-fraasid']) {
    expect(llms).toContain(`https://ee.hara.center/${slug}/`);
  }
});

steps.define(/^файл ключа IndexNow "([^"]+)" из dist содержит 32-символьный ключ$/, (_ctx, keyFile) => {
  const expectedKey = keyFile.replace(/\.txt$/, '');
  const content = readDistFile(keyFile).trim();
  expect(content).toBe(expectedKey);
  expect(content).toHaveLength(32);
});

steps.define(/^исходный index\.html содержит ссылки на все 4 гайда внутри контейнера приложения$/, () => {
  const html = readFileSync(resolve(here, '..', 'index.html'), 'utf8');
  const appStart = html.indexOf('<div id="app">');
  const scriptStart = html.indexOf('<script type="module"');
  expect(appStart).toBeGreaterThan(-1);
  expect(scriptStart).toBeGreaterThan(appStart);
  const appSlice = html.slice(appStart, scriptStart);
  for (const slug of ['14-kaanet', 'a2-b1-eksam', 'tegusona-vormid', 'igapaevased-fraasid']) {
    expect(appSlice).toContain(`href="/${slug}/"`);
  }
});

runFeature(readFeature('external_cases.feature'), createContext, steps);
runFeature(readFeature('kodutoo.feature'), createContext, steps);
runFeature(readFeature('verbs_b1.feature'), createContext, steps);
runFeature(readFeature('seo_guides.feature'), createContext, steps);
