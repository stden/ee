<script lang="ts">
  import { onMount } from 'svelte';
  import LetterButtons from './LetterButtons.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import { type Verb, fetchJson } from './sources';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';

  type FormKey = 'ma' | 'da' | 'n';

  const PAGE_SIZE = 20;
  const LEVELS = ['', 'A1', 'A2', 'B1'] as const;
  const forms: { label: string; key: FormKey }[] = [
    { label: 'MA', key: 'ma' },
    { label: 'DA', key: 'da' },
    { label: 'N', key: 'n' },
  ];

  let verbs: Verb[] = [];
  let loaded = false;
  let typed: Record<number, string> = {};
  let errorMessage = '';
  let activeInput: HTMLInputElement | null = null;
  let levelFilter = '';
  let query = '';
  let page = 0;

  onMount(async () => {
    try {
      // Caddy will proxy /api/verbs to the Rust backend
      verbs = await fetchJson<Verb[]>('/api/verbs');
      typed = Object.fromEntries(verbs.map((verb) => [verb.id, '']));
      loaded = true;
    } catch (error: any) {
      errorMessage = `Failed to fetch verbs: ${error.message}`;
      console.error(errorMessage);
    }
  });

  // Ы принимается как o; регистр и лишние пробелы не важны.
  function matchKey(text: string): string {
    return text.trim().replace(/\s+/g, ' ').toLowerCase().replaceAll('ы', 'o');
  }

  // Какую форму ввели (MA, DA или N); null, пока ввод не совпал ни с одной.
  function matchedForm(verb: Verb, text: string): FormKey | null {
    const key = matchKey(text);
    if (!key) return null;
    return forms.find((form) => verb[form.key] === key)?.key ?? null;
  }

  function matchesFilter(verb: Verb, level: string, search: string): boolean {
    if (level && verb.level !== level) return false;
    if (!search) return true;
    const haystack = `${verb.ma} ${verb.da} ${verb.n} ${verb.en} ${verb.ru} ${verb.tr ?? ''}`.toLowerCase();
    return search.split(/\s+/).every((part) => haystack.includes(part));
  }

  function setLevel(next: string) {
    levelFilter = next;
    page = 0;
  }

  $: trimmedQuery = query.trim().toLowerCase();
  $: filtered = verbs.filter((verb) => matchesFilter(verb, levelFilter, trimmedQuery));
  $: pageCount = Math.max(1, Math.ceil(filtered.length / PAGE_SIZE));
  $: pageVerbs = filtered.slice(page * PAGE_SIZE, (page + 1) * PAGE_SIZE);
</script>

<div
  class="verb-recall"
  onfocusin={(event) => {
    if (event.target instanceof HTMLInputElement) activeInput = event.target;
  }}
>
  <h3>Sisesta mis tahes vorm · введи любую форму</h3>

  {#if errorMessage}
    <p class="warn">{errorMessage}</p>
  {:else if !loaded}
    <p>Laen verbe...</p>
  {:else}
    <div class="controls">
      <input
        type="search"
        bind:value={query}
        oninput={() => (page = 0)}
        placeholder="Otsi verbi või tõlget · Поиск глагола…"
        aria-label="Otsi verbi · Поиск глагола"
      />
      <div class="levels" role="group" aria-label="Tase · Уровень">
        {#each LEVELS as lvl (lvl)}
          <button type="button" aria-pressed={levelFilter === lvl} onclick={() => setLevel(lvl)}>
            {lvl === '' ? 'Kõik' : lvl}
          </button>
        {/each}
      </div>
    </div>

    {#if filtered.length === 0}
      <p class="empty">Ühtegi sobivat verbi ei leitud.</p>
    {:else}
      <ol start={page * PAGE_SIZE + 1}>
        {#each pageVerbs as verb (verb.id)}
          {@const matched = matchedForm(verb, typed[verb.id])}
          <li>
            <span class="verb-hint">
              <VocabularyPicture word={verb.ma} hint={translationText(verb.en, verb.ru, verb.tr)} size={36} />
              <span class="en"><DictionaryTranslations en={verb.en} ru={verb.ru} tr={verb.tr} /></span>
            </span>
            <input bind:value={typed[verb.id]} autocomplete="off" autocapitalize="none" autocorrect="off" spellcheck={false} lang="et" aria-label="verbivorm: {verb.en}" />
            {#if matched}
              <span class="forms">
                {#each forms as form}
                  <span class:matched={form.key === matched}>{form.label}: <strong lang="et">{verb[form.key]}</strong></span>
                {/each}
              </span>
            {/if}
          </li>
        {/each}
      </ol>

      {#if pageCount > 1}
        <nav class="pager" aria-label="Leheküljed · страницы">
          <button type="button" onclick={() => (page -= 1)} disabled={page === 0}>‹ Eelmine · назад</button>
          <span>{page + 1} / {pageCount} ({filtered.length})</span>
          <button type="button" onclick={() => (page += 1)} disabled={page >= pageCount - 1}>Järgmine · вперёд ›</button>
        </nav>
      {/if}
    {/if}
    <LetterButtons target={activeInput} />
  {/if}
</div>

<style>
  .verb-recall {
    margin-top: 30px;
    text-align: left;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin: 0.6em 0 1em;
  }

  .controls input[type='search'] {
    flex: 1 1 200px;
    min-width: 0;
    min-height: 44px;
    padding: 6px 10px;
    font: inherit;
    font-size: 16px;
    border: 1px solid #777;
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
  }

  .levels {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .levels button,
  .pager button {
    min-height: 44px;
    padding: 6px 12px;
    font: inherit;
    font-size: 16px;
    border: 1px solid #777;
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    cursor: pointer;
  }

  .levels button[aria-pressed='true'] {
    background: #b5340b;
    border-color: #b5340b;
    color: #fff;
  }

  .pager {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 0.8em 0;
  }

  .pager button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  ol {
    padding-left: 1.5em;
  }

  li {
    margin-bottom: 0.5em;
  }

  .verb-hint {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 11em;
    vertical-align: middle;
  }

  .en {
    opacity: 0.8;
  }

  input {
    font: inherit;
    width: 10em;
    padding: 2px 6px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  .forms {
    margin-left: 0.8em;
    word-spacing: 0.2em;
  }

  .forms span {
    margin-right: 1em;
  }

  .matched {
    font-weight: 700;
    color: #1a9c4a;
  }

  .warn {
    color: #b26a00;
  }
</style>
