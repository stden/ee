<script lang="ts">
  import { onMount } from 'svelte';
  import VerbFormHighlight from './VerbFormHighlight.svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import Accuracy from './Accuracy.svelte';
  import { type Verb, fetchJson, verbItems } from './sources';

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
    <table>
      <thead>
        <tr>
          <th></th>
          <th>MA</th>
          <th>DA</th>
          <th>N</th>
          <th>tähendus · meaning · значение</th>
        </tr>
      </thead>
      <tbody>
        {#each pageVerbs as verb (verb.id)}
          <tr>
            <td class="picture">{verb.picture ?? ''}</td>
            <td><VerbFormHighlight word={verb.ma} color={verb.ma_color} /> <Accuracy word={verb.ma} /></td>
            <td><VerbFormHighlight word={verb.da} color={verb.da_color} /> <Accuracy word={verb.da} /></td>
            <td><VerbFormHighlight word={verb.n} color={verb.n_color} /> <Accuracy word={verb.n} /></td>
            <td>{verb.en} · {verb.ru}</td>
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
    font-size: 1.3em;
    text-align: center;
    width: 2em;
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

</style>
