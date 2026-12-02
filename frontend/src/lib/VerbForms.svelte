<script lang="ts">
  import { verbForms, tenseLabels, type VerbForm } from './verbForms';
  import SonaveebLink from './SonaveebLink.svelte';
  import Accuracy from './Accuracy.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';

  const PAGE_SIZE = 20;
  const LEVELS = ['', 'A1', 'A2', 'B1'] as const;

  let levelFilter = '';
  let query = '';
  let page = 0;

  function matchesFilter(form: VerbForm, level: string, search: string): boolean {
    if (level && form.level !== level) return false;
    if (!search) return true;
    const haystack = `${form.ma} ${form.da} ${form.present} ${form.pastMa} ${form.pastTa} ${form.en} ${form.ru} ${form.tr}`.toLowerCase();
    return search.split(/\s+/).every((part) => haystack.includes(part));
  }

  $: trimmedQuery = query.trim().toLowerCase();
  $: filtered = verbForms.filter((form) => matchesFilter(form, levelFilter, trimmedQuery));
  $: pageCount = Math.max(1, Math.ceil(filtered.length / PAGE_SIZE));
  $: pageForms = filtered.slice(page * PAGE_SIZE, (page + 1) * PAGE_SIZE);
  $: levelCounts = Object.fromEntries(
    LEVELS.map((lvl) => [lvl, lvl === '' ? verbForms.length : verbForms.filter((form) => form.level === lvl).length]),
  );

  function setLevel(next: string) {
    levelFilter = next;
    page = 0;
  }
</script>

<div class="verb-forms">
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
          {lvl === '' ? 'Kõik' : lvl} ({levelCounts[lvl]})
        </button>
      {/each}
    </div>
  </div>
  <p class="count" aria-live="polite">{filtered.length} / {verbForms.length} verbi</p>

  <!-- svelte-ignore a11y_no_redundant_roles (Роль сохраняет семантику таблицы при мобильной CSS-сетке.) -->
  <table role="table">
    <thead>
      <tr>
        <th scope="col" aria-label="Pilt · Illustration"></th>
        <th scope="col">MA</th>
        <th scope="col">DA</th>
        <th scope="col">{tenseLabels.present}</th>
        <th scope="col">{tenseLabels.pastMa}</th>
        <th scope="col">{tenseLabels.pastTa}</th>
        <th scope="col">Meaning · Значение</th>
      </tr>
    </thead>
    <tbody>
      {#each pageForms as form (form.ma)}
        <tr>
          <td class="picture"><VocabularyPicture word={form.ma} hint={translationText(form.en, form.ru, form.tr)} /></td>
          <td class="form-cell" data-label="MA"><span><SonaveebLink word={form.ma} />{#if form.level} <span class="level">{form.level}</span>{/if}</span></td>
          <td class="form-cell" data-label="DA"><span lang="et">{form.da}</span></td>
          <td class="form-cell" data-label="Olevik · ma"><span lang="et">{form.present} <Accuracy word={form.present} /></span></td>
          <td class="form-cell" data-label="Minevik · ma"><span lang="et">{form.pastMa} <Accuracy word={form.pastMa} /></span></td>
          <td class="form-cell" data-label="Minevik · ta"><span lang="et">{form.pastTa} <Accuracy word={form.pastTa} /></span></td>
          <td class="meaning"><DictionaryTranslations en={form.en} ru={form.ru} tr={form.tr} /></td>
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
</div>

<style>
  .verb-forms {
    margin-top: 30px;
    overflow-x: auto;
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
    opacity: 0.75;
    margin-left: 4px;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 1.05em;
  }

  th,
  td {
    border: 1px solid #666;
    padding: 10px 12px;
    text-align: left;
    line-height: 1.4;
  }

  th {
    font-weight: 600;
    background-color: rgba(128, 128, 128, 0.25);
  }

  .picture {
    width: 48px;
    padding: 8px;
    text-align: center;
  }

  tbody tr:nth-child(even) td {
    background-color: rgba(128, 128, 128, 0.1);
  }

  .pager {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 0.8em 0;
  }

  .pager button {
    font: inherit;
    padding: 6px 12px;
    min-height: 44px;
    border: 1px solid #777;
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    cursor: pointer;
  }

  .pager button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  @media (max-width: 640px), (pointer: coarse) and (max-height: 500px) {
    .verb-forms {
      overflow-x: visible;
    }

    table {
      display: block;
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
      overflow: hidden;
    }

    td {
      min-width: 0;
      border: 0;
      padding: 8px 12px;
      overflow-wrap: anywhere;
    }

    tbody tr:nth-child(even) td {
      background: transparent;
    }

    .picture {
      grid-row: 1;
      width: auto;
      padding: 8px;
    }

    .meaning {
      grid-column: 1 / -1;
      align-self: center;
    }

    .form-cell {
      display: grid;
      grid-column: 1 / -1;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      align-items: center;
      gap: 12px;
      border-top: 1px solid var(--border);
    }

    .form-cell::before {
      content: attr(data-label);
      font-size: 0.8em;
      line-height: 1.3;
    }

    .form-cell:nth-child(2) {
      grid-column: 2;
      grid-row: 1;
    }

    .form-cell :global(a) {
      display: inline-flex;
      align-items: center;
      min-width: 44px;
      min-height: 44px;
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
  }
</style>
