import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const pdfControls = vi.hoisted(() => ({
  getDocument: vi.fn(),
}));

vi.mock('pdfjs-dist/legacy/build/pdf.mjs', () => ({
  GlobalWorkerOptions: { workerSrc: '' },
  getDocument: pdfControls.getDocument,
}));

vi.mock('pdfjs-dist/legacy/build/pdf.worker.min.mjs?url', () => ({
  default: '/mock-worker.mjs',
}));

import DictionaryReader from '../src/lib/DictionaryReader.svelte';
import App from '../src/App.svelte';

describe('DictionaryReader component', () => {
  beforeEach(() => {
    pdfControls.getDocument.mockReset();
    HTMLElement.prototype.scrollTo = vi.fn();
  });

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it('loads PDF, renders pages, clamps target page, toggles zoom, and handles text errors', async () => {
    const page1Text = deferred<{ items: Array<{ str?: string }> }>();
    const page1Render = deferred<void>();
    const page2Render = deferred<void>();
    const getPageMock = vi.fn((num: number) => {
      if (num === 1) {
        return Promise.resolve({
          getViewport: () => ({ width: 100.2, height: 200.4 }),
          render: () => ({ promise: page1Render.promise, cancel: vi.fn() }),
          getTextContent: () => page1Text.promise,
        });
      }
      if (num === 3) {
        return Promise.resolve({
          getViewport: () => ({ width: 100, height: 200 }),
          render: () => ({ promise: page2Render.promise, cancel: vi.fn() }),
          getTextContent: () => Promise.reject(new Error('no text layer')),
        });
      }
      return Promise.resolve({
        getViewport: () => ({ width: 100, height: 200 }),
        render: () => ({ promise: Promise.resolve(), cancel: vi.fn() }),
        getTextContent: () => Promise.resolve({ items: [{ str: 'Teine' }] }),
      });
    });

    const loadDeferred = deferred<{ numPages: number; getPage: typeof getPageMock }>();
    const destroyMock = vi.fn().mockRejectedValue(new Error('destroy ignored'));
    pdfControls.getDocument.mockReturnValue({ promise: loadDeferred.promise, destroy: destroyMock });

    const view = render(DictionaryReader);
    expect(screen.getByText('Koostan sõnastikku…')).toBeTruthy();

    loadDeferred.resolve({ numPages: 3, getPage: getPageMock });
    expect(await screen.findByLabelText('Lehekülg')).toBeTruthy();

    page1Render.resolve();
    page1Text.resolve({ items: [{ str: 'Tere' }, {}] });
    expect(await screen.findByText('Lehekülg 1 / 3')).toBeTruthy();
    expect(screen.getByText('Tere')).toBeTruthy();

    // Повторный submit текущей страницы не перерисовывает; Zoom переключается.
    const pageInput = screen.getByLabelText('Lehekülg') as HTMLInputElement;
    const pageForm = pageInput.closest('form')!;
    await fireEvent.submit(pageForm);
    expect(getPageMock).toHaveBeenCalledTimes(1);

    const zoomBtn = screen.getByRole('button', { name: 'Suurenda' });
    await fireEvent.click(zoomBtn);
    expect(zoomBtn.getAttribute('aria-pressed')).toBe('true');

    // Сброс targetPage в undefined игнорируется при submit.
    await fireEvent.input(pageInput, { target: { value: '' } });
    await fireEvent.submit(pageForm);

    // Переход на следующую и предыдущую страницу.
    await fireEvent.click(screen.getByRole('button', { name: 'Järgmine' }));
    expect(await screen.findByText('Lehekülg 2 / 3')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Eelmine' }));
    expect(await screen.findByText('Lehekülg 1 / 3')).toBeTruthy();

    // Значение > numPages ограничивается до 3; ошибка getTextContent не мешает показу.
    await fireEvent.input(pageInput, { target: { value: '99' } });
    await fireEvent.submit(pageForm);
    page2Render.resolve();
    expect(await screen.findByText('Lehekülg 3 / 3')).toBeTruthy();

    view.unmount();
    expect(destroyMock).toHaveBeenCalledTimes(1);
  });

  it('handles cancellation mid-getPage, cancellation mid-render, getPage failure, and load failure/unmount', async () => {
    const firstPage = deferred<{
      getViewport: () => { width: number; height: number };
      render: () => { promise: Promise<void>; cancel: () => void };
      getTextContent: () => Promise<{ items: Array<{ str: string }> }>;
    }>();
    const secondRender = deferred<void>();
    const cancelRender = vi.fn();

    let call = 0;
    const getPageMock = vi.fn((num: number) => {
      call += 1;
      if (num === 1 && call === 1) return firstPage.promise;
      if (num === 2) {
        return Promise.resolve({
          getViewport: () => ({ width: 50, height: 50 }),
          render: () => ({ promise: secondRender.promise, cancel: cancelRender }),
          getTextContent: () => Promise.resolve({ items: [{ str: 'P2' }] }),
        });
      }
      return Promise.reject(new Error('page failed'));
    });

    pdfControls.getDocument.mockReturnValue({
      promise: Promise.resolve({ numPages: 3, getPage: getPageMock }),
      destroy: vi.fn().mockResolvedValue(undefined),
    });

    const view = render(DictionaryReader);
    await screen.findByLabelText('Lehekülg');

    // Уходим на страницу 2 пока getPage(1) ещё не завершился, потом резолвим getPage(1) (!active).
    await fireEvent.click(screen.getByRole('button', { name: 'Järgmine' }));
    firstPage.resolve({
      getViewport: () => ({ width: 10, height: 10 }),
      render: () => ({ promise: Promise.resolve(), cancel: vi.fn() }),
      getTextContent: () => Promise.resolve({ items: [] }),
    });

    // Ждём пока page 2 начнёт render(), переходим на page 3 -> render() отменяется (!active после await), page 3 падает -> error.
    await waitFor(() => expect(getPageMock).toHaveBeenCalledWith(2));
    await fireEvent.click(screen.getByRole('button', { name: 'Järgmine' }));
    secondRender.resolve();
    expect(cancelRender).toHaveBeenCalled();
    expect(await screen.findByRole('alert')).toBeTruthy();

    // Unmount во время отложенного getPage() с последующим reject (!active в catch).
    const delayedReject = deferred<never>();
    pdfControls.getDocument.mockReturnValue({
      promise: Promise.resolve({ numPages: 2, getPage: () => delayedReject.promise }),
      destroy: vi.fn().mockResolvedValue(undefined),
    });
    view.unmount();
    const viewCancelReject = render(DictionaryReader);
    await screen.findByLabelText('Lehekülg');
    viewCancelReject.unmount();
    delayedReject.reject(new Error('late reject'));
    await Promise.resolve();

    // Ошибка загрузки самого документа (mounted = true).
    pdfControls.getDocument.mockReturnValue({
      promise: Promise.reject(new Error('pdf missing')),
      destroy: vi.fn().mockResolvedValue(undefined),
    });
    const errView = render(DictionaryReader);
    expect(await screen.findByRole('alert')).toBeTruthy();
    errView.unmount();

    // Успех и ошибка загрузки документа после unmount (mounted = false).
    const lateDocOk = deferred<{ numPages: number; getPage: typeof getPageMock }>();
    pdfControls.getDocument.mockReturnValue({ promise: lateDocOk.promise, destroy: vi.fn().mockResolvedValue(undefined) });
    const unmOk = render(DictionaryReader);
    unmOk.unmount();
    lateDocOk.resolve({ numPages: 1, getPage: getPageMock });
    await Promise.resolve();

    const lateDocErr = deferred<never>();
    pdfControls.getDocument.mockReturnValue({ promise: lateDocErr.promise, destroy: vi.fn().mockResolvedValue(undefined) });
    const unmErr = render(DictionaryReader);
    unmErr.unmount();
    lateDocErr.reject(new Error('late load err'));
    await Promise.resolve();
  });
});

describe('App shell router and main entrypoint', () => {
  const fetchMock = vi.fn();

  beforeEach(() => {
    fetchMock.mockReset();
    window.scrollTo = vi.fn();
    vi.stubGlobal('fetch', fetchMock);
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('loads exercises on default route, caches across hashchange, and displays HTTP error', async () => {
    fetchMock.mockImplementation(async (url: string) => {
      if (url === '/api/exercises') {
        return Response.json([
          { id: 1, word: 'tere', translation: 'hello', ru: 'привет', tr: 'merhaba', difficulty: 'Beginner' },
        ]);
      }
      return Response.json([]);
    });

    window.location.hash = '';
    const okView = render(App);
    expect(await screen.findByText('Tase: Beginner')).toBeTruthy();

    // Уходим на #kaardid и возвращаемся на #harjutused: exercises.length > 0 защищает от повторной загрузки.
    const callsBefore = fetchMock.mock.calls.filter(([u]) => u === '/api/exercises').length;
    window.location.hash = '#kaardid';
    await fireEvent(window, new Event('hashchange'));
    window.location.hash = '#harjutused';
    await fireEvent(window, new Event('hashchange'));
    expect(fetchMock.mock.calls.filter(([u]) => u === '/api/exercises').length).toBe(callsBefore);
    okView.unmount();

    // HTTP error на /api/exercises.
    fetchMock.mockResolvedValueOnce(new Response('oops', { status: 500 }));
    render(App);
    expect(await screen.findByText(/Failed to fetch exercises: HTTP error! status: 500/)).toBeTruthy();
  });

  it('renders every section hash including lazy ExternalCaseTrainer and DictionaryReader chunks', async () => {
    fetchMock.mockImplementation(async (url: string) => {
      if (url === '/api/vocabulary') return Response.json({ themes: [] });
      return Response.json([]);
    });
    pdfControls.getDocument.mockImplementation(() => ({
      promise: Promise.reject(new Error('offline')),
      destroy: vi.fn().mockResolvedValue(undefined),
    }));

    window.location.hash = '#kaardid';
    render(App);
    expect(screen.getByRole('heading', { name: 'Sõnakaardid' })).toBeTruthy();

    const hashes = [
      '#verbid',
      '#meeldib',
      '#ajavormid',
      '#minevik',
      '#lihtminevik',
      '#kodutoo',
      '#kaanded',
      '#le-l-lt',
      '#astmevaheldus',
      '#ma-da',
      '#kirjutamine',
      '#varvid',
      '#arvud',
      '#edusammud',
      '#koik',
      '#fraasid',
      '#b1',
      '#sonastik',
      '#lugemine',
      '#promptid',
      '#harjutused',
    ];

    for (const hash of hashes) {
      window.location.hash = hash;
      await fireEvent(window, new Event('hashchange'));
      if (hash === '#le-l-lt') {
        expect(await screen.findByRole('heading', { name: /Kas -le, -l või -lt\?/ })).toBeTruthy();
      }
      if (hash === '#sonastik') {
        expect(await screen.findByRole('heading', { name: 'Eesti sõnastik' })).toBeTruthy();
      }
    }
    expect(await screen.findByText('Laen harjutusi...')).toBeTruthy();
  });
});
