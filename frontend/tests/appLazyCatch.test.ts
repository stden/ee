import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';

vi.mock('../src/lib/ExternalCaseTrainer.svelte', () => {
  throw new Error('chunk error');
});

vi.mock('../src/lib/DictionaryReader.svelte', () => {
  throw new Error('chunk error');
});

import App from '../src/App.svelte';

describe('App lazy import catch fallbacks and main entrypoint', () => {
  beforeEach(() => {
    window.scrollTo = vi.fn();
    vi.stubGlobal('fetch', vi.fn(async () => Response.json([])));
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('shows catch fallback when lazy imports reject and mounts main.ts cleanly', async () => {
    window.location.hash = '#le-l-lt';
    const view = render(App);
    expect(await screen.findByText('Harjutust ei õnnestunud avada.')).toBeTruthy();

    window.location.hash = '#sonastik';
    await fireEvent(window, new Event('hashchange'));
    expect(await screen.findByText('Sõnastikku ei õnnestunud avada.')).toBeTruthy();
    view.unmount();

    // Проверка точки входа src/main.ts.
    document.body.innerHTML = '<div id="app">old</div>';
    window.location.hash = '#kaardid';
    const mod = await import('../src/main');
    expect(mod.default).toBeDefined();
    expect(document.getElementById('app')!.textContent).toContain('Eesti keele treener');
    expect(document.getElementById('app')!.textContent).not.toContain('old');
  });
});
