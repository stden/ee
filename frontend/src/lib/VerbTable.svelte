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

  let verbs: Verb[] = [];
  let errorMessage = '';
  let page = 0;

  $: items = verbItems(verbs);
  $: pageCount = Math.max(1, Math.ceil(verbs.length / PAGE_SIZE));
  $: pageVerbs = verbs.slice(page * PAGE_SIZE, (page + 1) * PAGE_SIZE);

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
            <td class="form-cell" data-label="MA"><span><VerbFormHighlight word={verb.ma} color={verb.ma_color} /> <Accuracy word={verb.ma} /></span></td>
            <td class="form-cell" data-label="DA"><span><VerbFormHighlight word={verb.da} color={verb.da_color} /> <Accuracy word={verb.da} /></span></td>
            <td class="form-cell" data-label="N"><span><VerbFormHighlight word={verb.n} color={verb.n_color} /> <Accuracy word={verb.n} /></span></td>
            <td class="meaning"><DictionaryTranslations en={verb.en} ru={verb.ru} tr={verb.tr} /></td>
          </tr>
        {/each}
      </tbody>
    </table>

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
