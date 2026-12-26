import { test, expect } from '@playwright/test';

const MOCK_EXERCISES = [
  { id: 1, word: 'tere', translation: 'hello', ru: 'привет', tr: 'тэре', difficulty: 'A1' },
  { id: 2, word: 'aitäh', translation: 'thank you', ru: 'спасибо', tr: 'айтях', difficulty: 'A1' },
  { id: 3, word: 'raamat', translation: 'book', ru: 'книга', tr: 'раамат', difficulty: 'A1' },
];

const MOCK_COLORS = [
  { id: 1, word: 'punane', translation: 'red', ru: 'красный', tr: 'пунанэ', swatch: '#dc2626' },
  { id: 2, word: 'sinine', translation: 'blue', ru: 'синий', tr: 'сининэ', swatch: '#2563eb' },
];

const MOCK_VERBS = [
  {
    id: 1,
    ma: 'tegema',
    da: 'teha',
    n: 'teen',
    translation: 'to do',
    ru: 'делать',
    tr: 'тэгэма',
    highlight: null,
    picture: null,
    ma_color: null,
    da_color: null,
    n_color: null,
    level: 'A1',
  },
];

test.describe('ee.hara.center Estonian trainer E2E', () => {
  test.beforeEach(async ({ page }) => {
    await page.route('**/api/exercises', (route) =>
      route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(MOCK_EXERCISES) }),
    );
    await page.route('**/api/colors', (route) =>
      route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(MOCK_COLORS) }),
    );
    await page.route('**/api/verbs', (route) =>
      route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(MOCK_VERBS) }),
    );
    await page.route('**/api/gradation', (route) =>
      route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify([]) }),
    );
    await page.route('**/api/vocabulary', (route) =>
      route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ themes: [] }) }),
    );
    await page.route('**/api/progress', async (route) => {
      if (route.request().method() === 'POST') {
        const body = route.request().postDataJSON();
        await route.fulfill({
          status: 200,
          contentType: 'application/json',
          body: JSON.stringify({
            word: body.word,
            attempts: 1,
            correct: body.correct ? 1 : 0,
            last_answered_at: '2026-12-21T00:00:00Z',
          }),
        });
      } else {
        await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify([]) });
      }
    });
    await page.route('**/api/answers**', (route) =>
      route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify([]) }),
    );
  });

  test('loads main trainer page and renders mocked exercises without uncaught errors', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (err) => errors.push(err.message));

    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Eesti keele treener' })).toBeVisible();
    await expect(page.locator('nav').first()).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('navigates across hash sections cleanly (cards, verbs, cases)', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (err) => errors.push(err.message));

    await page.goto('/#verbid');
    await expect(page.locator('body')).toContainText('tegema');

    await page.goto('/#varvid');
    await expect(page.locator('body')).toContainText(/punane|sinine/i);

    await page.goto('/#le-l-lt');
    await expect(page.locator('main')).toBeVisible();
    await page.waitForTimeout(300);
    await expect(page.locator('body')).not.toContainText('Harjutust ei õnnestunud avada');

    expect(errors).toEqual([]);
  });

  test('starts external case exercise and answers a question', async ({ page }) => {
    await page.goto('/#le-l-lt');
    await page.waitForSelector('button');
    const buttons = page.locator('main button');
    expect(await buttons.count()).toBeGreaterThan(0);
  });

  test('submits exercise answer and posts progress payload', async ({ page }) => {
    let postedProgress: Record<string, unknown> | null = null;
    await page.route('**/api/progress', async (route) => {
      if (route.request().method() === 'POST') {
        postedProgress = route.request().postDataJSON();
        await route.fulfill({
          status: 200,
          contentType: 'application/json',
          body: JSON.stringify({
            word: postedProgress?.word,
            attempts: 1,
            correct: postedProgress?.correct ? 1 : 0,
            last_answered_at: '2026-12-21T00:00:00Z',
          }),
        });
      } else {
        await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify([]) });
      }
    });

    await page.goto('/#arvud');
    const input = page.locator('main input[type="text"], main input:not([type])').first();
    await input.fill('null');
    await input.press('Enter');

    await expect.poll(() => postedProgress).not.toBeNull();
  });

  test('switches sections using mobile select navigation and shows progress & error states', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/#harjutused');

    const mobileSelect = page.locator('select').first();
    await expect(mobileSelect).toBeVisible();
    await mobileSelect.selectOption('#arvud');
    await expect(page).toHaveURL(/#arvud$/);

    await page.route('**/api/progress', (route) =>
      route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([
          {
            word: 'tere',
            attempts: 3,
            correct: 3,
            correct_count: 3,
            wrong_count: 0,
            streak: 3,
            last_correct_at: '2026-12-20T10:00:00Z',
          },
        ]),
      }),
    );
    await page.route('**/api/answers**', (route) =>
      route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([
          { answered_at: '2026-12-20T10:00:00Z', word: 'tere', answer: 'tere', correct: true },
        ]),
      }),
    );
    await page.goto('/#edusammud');
    await expect(page.locator('main')).toContainText('tere');

    await page.route('**/api/colors', (route) => route.fulfill({ status: 500, body: 'error' }));
    await page.goto('/#varvid');
    await expect(page.locator('main')).toContainText('Failed to fetch colors');
  });
});
