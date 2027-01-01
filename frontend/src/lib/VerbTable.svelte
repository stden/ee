<script lang="ts">
  import { onMount } from 'svelte';
  import VerbFormHighlight from './VerbFormHighlight.svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import Accuracy from './Accuracy.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import { type Verb, fetchJson, verbItems } from './sources';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';

  // Страница словаря как лист тетради: сколько глаголов на одном листе.
  const PAGE_SIZE = 20;
  const LEVELS = ['', 'A1', 'A2', 'B1'] as const;

  let verbs: Verb[] = [];
  let errorMessage = '';
  let page = 0;
  let levelFilter = '';
  let query = '';

  function matchesFilter(verb: Verb, level: string, search: string): boolean {
    if (level && verb.level !== level) return false;
    if (!search) return true;
    const haystack = `${verb.ma} ${verb.da} ${verb.n} ${verb.en} ${verb.ru} ${verb.tr ?? ''}`.toLowerCase();
    return search.split(/\s+/).every((part) => haystack.includes(part));
  }

  $: trimmedQuery = query.trim().toLowerCase();
  $: filtered = verbs.filter((verb) => matchesFilter(verb, levelFilter, trimmedQuery));
  $: items = verbItems(filtered);
  $: pageCount = Math.max(1, Math.ceil(filtered.length / PAGE_SIZE));
  $: pageVerbs = filtered.slice(page * PAGE_SIZE, (page + 1) * PAGE_SIZE);
  $: levelCounts = Object.fromEntries(
    LEVELS.map((lvl) => [lvl, lvl === '' ? verbs.length : verbs.filter((verb) => verb.level === lvl).length]),
  );

  function setLevel(next: string) {
    levelFilter = next;
    page = 0;
  }

  function onSearchInput() {
    page = 0;
  }

  onMount(async () => {
    try {
      // Caddy will proxy /api/verbs to the Rust backend
      verbs = await fetchJson<Verb[]>('/api/verbs');
    } catch (error: any) {
      errorMessage = `Failed to fetch verbs: ${error.message}`;
      console.error(errorMessage);
    }
  });
</script>

<div class="verb-table">
  {#if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if verbs.length === 0}
    <p>Laen verbe...</p>
  {:else}
    <div class="controls">
      <input
        type="search"
        bind:value={query}
        oninput={onSearchInput}
        placeholder="Otsi verbi või tõlget · Поиск глагола…"
        aria-label="Otsi verbi · Поиск глагола"
      />
      <div class="levels" role="group" aria-label="Tase · Уровень">
        {#each LEVELS as lvl (lvl)}
          <button type="button" aria-pressed={levelFilter === lvl} onclick={() => setLevel(lvl)}>
            {lvl === '' ? 'Kõik' : lvl} ({levelCounts[lvl]})
          </button>
        {/each}
      </div>
    </div>
    <p class="count" aria-live="polite">{filtered.length} / {verbs.length} verbi</p>

    <!-- svelte-ignore a11y_no_redundant_roles (Роль сохраняет семантику таблицы при мобильной CSS-сетке.) -->
    <table role="table">
      <thead>
        <tr>
          <th scope="col" aria-label="Pilt · Illustration"></th>
          <th scope="col">MA</th>
          <th scope="col">DA</th>
          <th scope="col">N</th>
          <th scope="col">tähendus · meaning · значение</th>
        </tr>
      </thead>
      <tbody>
        {#each pageVerbs as verb (verb.id)}
          <tr>
            <td class="picture"><VocabularyPicture word={verb.ma} hint={translationText(verb.en, verb.ru, verb.tr)} /></td>
            <td class="form-cell" data-label="MA"><span><VerbFormHighlight word={verb.ma} color={verb.ma_color} />{#if verb.level} <span class="level">{verb.level}</span>{/if} <Accuracy word={verb.ma} /></span></td>
            <td class="form-cell" data-label="DA"><span><VerbFormHighlight word={verb.da} color={verb.da_color} /> <Accuracy word={verb.da} /></span></td>
            <td class="form-cell" data-label="N"><span><VerbFormHighlight word={verb.n} color={verb.n_color} /> <Accuracy word={verb.n} /></span></td>
            <td class="meaning"><DictionaryTranslations en={verb.en} ru={verb.ru} tr={verb.tr} /></td>
          </tr>
        {/each}
      </tbody>
    </table>

    {#if filtered.length === 0}
      <p class="empty">Ühtegi sobivat verbi ei leitud.</p>
    {/if}

    <nav class="pager" aria-label="Leheküljed · страницы">
      <button type="button" onclick={() => (page -= 1)} disabled={page === 0}>‹ Eelmine · назад</button>
      <span>Lehekülg · страница {page + 1} / {pageCount}</span>
      <button type="button" onclick={() => (page += 1)} disabled={page >= pageCount - 1}>Järgmine · вперёд ›</button>
    </nav>

    <QuizTrainer title="Treening: MA, DA, N" {items} />
  {/if}
</div>

<style>
  .verb-table {
    margin-top: 30px;
    overflow-x: auto;
    contain: inline-size;
    color: var(--text-h);
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 1.05em;
    background: #fff;
    color: #000;
  }

  th,
  td {
    border: 1px solid #000;
    padding: 8px 12px;
    text-align: left;
    line-height: 1.4;
  }

  th {
    font-weight: 600;
  }

  .picture {
    text-align: center;
    width: 48px;
    padding: 8px;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin-bottom: 8px;
  }

  .controls input[type='search'] {
    flex: 1 1 220px;
    min-width: 0;
    min-height: 44px;
    padding: 8px 12px;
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

  .levels button {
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

  .count,
  .empty {
    margin: 0 0 10px;
    text-align: left;
    color: var(--text);
  }

  .level {
    display: inline-block;
    font-size: 0.78em;
    color: #555;
    margin-left: 4px;
  }

  .pager {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 0.8em 0;
    color: #000;
  }

  .pager button {
    font: inherit;
    padding: 6px 12px;
    border: 1px solid #000;
    border-radius: 6px;
    background: #fff;
    color: #000;
    cursor: pointer;
  }

  .pager button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  @media (max-width: 640px), (pointer: coarse) and (max-height: 500px) {
    .verb-table {
      overflow-x: visible;
    }

    table {
      display: block;
      background: transparent;
    }

    thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }

    tbody {
      display: grid;
      gap: 12px;
    }

    tbody tr {
      display: grid;
      grid-template-columns: 64px minmax(0, 1fr);
      border: 1px solid #666;
      border-radius: 10px;
      background: #fff;
      overflow: hidden;
    }

    td {
      min-width: 0;
      border: 0;
      overflow-wrap: anywhere;
    }

    .picture {
      grid-row: 1;
      width: auto;
    }

    .meaning {
      grid-column: 1 / -1;
      align-self: center;
    }

    .form-cell {
      display: grid;
      grid-column: 1 / -1;
      grid-template-columns: 40px minmax(0, 1fr);
      align-items: center;
      gap: 12px;
      border-top: 1px solid #ddd;
    }

    .form-cell::before {
      content: attr(data-label);
      font-size: 0.85em;
      font-weight: 600;
    }

    .form-cell:nth-child(2) {
      grid-column: 2;
      grid-row: 1;
    }

    .pager {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .pager span {
      grid-column: 1 / -1;
      grid-row: 1;
      text-align: center;
    }

    .pager button {
      min-height: 44px;
      padding: 8px;
    }
  }

</style>
