<script lang="ts">
  import { onMount } from 'svelte';
  import VerbFormHighlight from './VerbFormHighlight.svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import Accuracy from './Accuracy.svelte';
  import { type Verb, fetchJson, verbItems } from './sources';

  let verbs: Verb[] = [];
  let errorMessage = '';

  $: items = verbItems(verbs);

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
        {#each verbs as verb (verb.id)}
          <tr>
            <td class="picture">{verb.picture ?? ''}</td>
            <td><VerbFormHighlight word={verb.ma} /> <Accuracy word={verb.ma} /></td>
            <td><VerbFormHighlight word={verb.da} /> <Accuracy word={verb.da} /></td>
            <td><VerbFormHighlight word={verb.n} /> <Accuracy word={verb.n} /></td>
            <td>{verb.en} · {verb.ru}</td>
          </tr>
        {/each}
      </tbody>
    </table>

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

</style>
