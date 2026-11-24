<script lang="ts">
  import { onMount } from 'svelte';
  import {
    getDocument,
    GlobalWorkerOptions,
    type PDFDocumentProxy,
    type RenderTask,
  } from 'pdfjs-dist/legacy/build/pdf.mjs';
  import workerUrl from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url';

  const pdfUrl = '/api/dictionary.pdf';
  GlobalWorkerOptions.workerSrc = workerUrl;

  let book = $state<PDFDocumentProxy>();
  let canvas = $state<HTMLCanvasElement>();
  let viewport: HTMLDivElement;
  let pageNumber = $state(1);
  let targetPage = $state<number | undefined>(1);
  let zoomed = $state(false);
  let pageText = $state('');
  let pageStatus = $state<'loading' | 'ready' | 'error'>('loading');

  onMount(() => {
    let mounted = true;
    const loading = getDocument({ url: pdfUrl, disableRange: true, useWasm: false });
    void loading.promise.then(
      (document) => { if (mounted) book = document; },
      () => { if (mounted) pageStatus = 'error'; },
    );
    return () => {
      mounted = false;
      void loading.destroy().catch(() => {});
    };
  });

  $effect(() => {
    const document = book;
    const surface = canvas;
    const number = pageNumber;
    if (!document || !surface) return;

    let active = true;
    let rendering: RenderTask | undefined;
    pageStatus = 'loading';
    void document.getPage(number).then(async (page) => {
      if (!active) return;
      const pageView = page.getViewport({ scale: 2.35 });
      surface.width = Math.ceil(pageView.width);
      surface.height = Math.ceil(pageView.height);
      rendering = page.render({ canvas: surface, viewport: pageView });
      const text = page.getTextContent().catch(() => undefined);
      await rendering.promise;
      const content = await text;
      if (active) {
        pageText = content?.items.map((item) => 'str' in item ? item.str : '').join(' ') ?? '';
        pageStatus = 'ready';
      }
    }).catch(() => { if (active) pageStatus = 'error'; });

    return () => {
      active = false;
      rendering?.cancel();
    };
  });

  function goToPage(number: number) {
    if (!book) return;
    const next = Math.max(1, Math.min(book.numPages, number));
    targetPage = next;
    if (next === pageNumber) return;
    pageNumber = next;
    viewport.scrollTo(0, 0);
  }

  function submitPage(event: SubmitEvent) {
    event.preventDefault();
    if (targetPage !== undefined) goToPage(targetPage);
  }
</script>

<section class="reader" aria-labelledby="dictionary-title">
  <header>
    <h2 id="dictionary-title">Eesti sõnastik</h2>
    <a class="download" href="{pdfUrl}?download=1" download="eesti-sonastik.pdf">Laadi PDF alla</a>
  </header>
  <nav class="handouts" aria-label="Prinditavad töölehed">
    <a href="/downloads/minu-sonad.pdf" download="minu-sonad.pdf">Minu sõnad · PDF</a>
    <a href="/downloads/kusitlus.pdf" download="kusitlus.pdf">Küsitlus · PDF</a>
  </nav>

  {#if book}
    <div class="controls">
      <div class="step-controls" role="group" aria-label="Lehitsemine">
        <button type="button" onclick={() => goToPage(pageNumber - 1)} disabled={pageNumber <= 1}>Eelmine</button>
        <button type="button" onclick={() => goToPage(pageNumber + 1)} disabled={pageNumber >= book.numPages}>Järgmine</button>
      </div>
      <form onsubmit={submitPage}>
        <label for="dictionary-page" class="visually-hidden">Lehekülg</label>
        <input id="dictionary-page" type="number" min="1" max={book.numPages} required bind:value={targetPage} />
        <span aria-hidden="true">/ {book.numPages}</span>
        <button type="submit">Mine</button>
      </form>
      <button type="button" aria-pressed={zoomed} onclick={() => (zoomed = !zoomed)}>Suurenda</button>
    </div>
  {/if}

  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Область прокрутки должна быть доступна с клавиатуры.) -->
  <div class="page-view" class:zoomed bind:this={viewport} role="region" aria-label="Lehekülje vaade" tabindex="0">
    {#if pageStatus === 'loading'}
      <p class="message" role="status">{book ? 'Laen lehekülge…' : 'Koostan sõnastikku…'}</p>
    {:else if pageStatus === 'error'}
      <p class="message" role="alert">Sõnastikku ei õnnestunud kuvada. Proovi PDF alla laadida.</p>
    {/if}
    {#key pageNumber}
      <canvas bind:this={canvas} hidden={pageStatus !== 'ready'} aria-hidden="true"></canvas>
    {/key}
    {#if pageStatus === 'ready'}
      <span class="visually-hidden" role="status">Lehekülg {pageNumber} / {book?.numPages}</span>
      <div class="visually-hidden">{pageText}</div>
    {/if}
  </div>
</section>

<style>
  .reader {
    --reader-background: #f3f0eb;
    --reader-surface: #fff;
    --reader-text: #26221e;
    --reader-border: #c8bfb6;
    --reader-accent: #9c310e;
    max-width: 54rem;
    margin: 1.5rem auto 0;
    overflow: hidden;
    border: 1px solid var(--reader-border);
    border-radius: 14px;
    background: var(--reader-surface);
    color: var(--reader-text);
    text-align: left;
  }

  header, .handouts, .controls, .step-controls, form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  header, .controls { padding: 0.85rem 1rem; }
  header { justify-content: space-between; }
  .handouts { padding: 0 1rem 0.85rem; }
  h2 { margin: 0; color: var(--reader-text); }
  .controls { border-block: 1px solid var(--reader-border); }
  form { margin-inline-end: auto; }

  button, input, .download, .handouts a {
    box-sizing: border-box;
    min-height: 44px;
    padding: 0.35rem 0.7rem;
    border: 1px solid var(--reader-border);
    border-radius: 7px;
    background: var(--reader-surface);
    color: var(--reader-text);
    font: inherit;
    font-size: 1rem;
  }

  button:disabled { opacity: 0.55; cursor: default; }
  button:enabled:hover, button[aria-pressed='true'] { border-color: var(--reader-accent); }
  input { width: 4.25rem; }

  .download {
    display: inline-flex;
    align-items: center;
    border-color: #9c310e;
    background: #9c310e;
    color: #fff;
    font-weight: 650;
    text-decoration: none;
  }

  .download:hover { background: #782509; }

  .handouts a {
    display: inline-flex;
    align-items: center;
    color: var(--reader-accent);
    font-weight: 600;
    text-underline-offset: 3px;
  }

  .handouts a:hover { border-color: var(--reader-accent); }

  .page-view {
    max-height: 69vh;
    max-height: 69dvh;
    padding: 0.75rem;
    overflow: auto;
    background: var(--reader-background);
  }

  .page-view:focus-visible { outline: 3px solid var(--accent); outline-offset: -4px; }
  canvas:not([hidden]) {
    display: block;
    width: min(100%, 38rem);
    height: auto;
    margin-inline: auto;
    background: #fff;
    box-shadow: 0 2px 12px #24160624;
  }

  .zoomed canvas:not([hidden]) { width: 49rem; margin-inline: 0; }
  .message { padding: 1rem; }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  @media (max-width: 640px), (pointer: coarse) {
    header, .controls { padding: 0.65rem; }
    .handouts { padding: 0 0.65rem 0.65rem; }
    .page-view { padding: 0.35rem; }
    .zoomed canvas:not([hidden]) { width: 35rem; }
  }

  @media (prefers-color-scheme: dark) {
    .reader {
      --reader-background: #23201d;
      --reader-surface: #302b27;
      --reader-text: #faf1e8;
      --reader-border: #75665b;
      --reader-accent: #ffc4a6;
    }
  }
</style>
