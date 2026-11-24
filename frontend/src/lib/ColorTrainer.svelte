<script lang="ts">
  import { onMount } from 'svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import SonaveebLink from './SonaveebLink.svelte';
  import Accuracy from './Accuracy.svelte';
  import { type Word, fetchJson, wordItems } from './sources';
  import DictionaryTranslations from './DictionaryTranslations.svelte';

  let colors: Word[] = [];
  let errorMessage = '';

  $: items = wordItems(colors);

  onMount(async () => {
    try {
      colors = await fetchJson<Word[]>('/api/colors');
    } catch (error: any) {
      errorMessage = `Failed to fetch colors: ${error.message}`;
      console.error(errorMessage);
    }
  });
</script>

<div class="colors">
  <header>
    <h2>Värvid · Colors · Цвета</h2>
    <a class="download" href="/downloads/varvid-ja-mustrid.pdf" download="varvid-ja-mustrid.pdf">Värvid ja mustrid · PDF</a>
  </header>

  {#if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if colors.length === 0}
    <p>Laen värve...</p>
  {:else}
    <details>
      <summary>Sõnad · Words · Слова</summary>
      <ul class="palette">
        {#each colors as color (color.id)}
          <li>
            <span class="swatch" style="background: {color.picture}"></span>
            <span><strong><SonaveebLink word={color.word} /></strong> — <DictionaryTranslations en={color.translation} ru={color.ru} tr={color.tr} /> <Accuracy word={color.word} /></span>
          </li>
        {/each}
      </ul>
    </details>

    <QuizTrainer title="Treening: värvid" {items} />
  {/if}
</div>

<style>
  .colors {
    margin-top: 30px;
    text-align: left;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem 1rem;
    margin-bottom: 0.5rem;
  }

  h2 { margin: 0; }

  .download {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    padding-inline: 0.7rem;
    border: 1px solid currentColor;
    border-radius: 8px;
    color: #9c310e;
    font-size: 0.925rem;
    font-weight: 650;
    text-underline-offset: 3px;
  }

  .download:hover { text-decoration-thickness: 2px; }

  @media (prefers-color-scheme: dark) {
    .download { color: #ffc4a6; background: #302b27; }
  }

  .palette {
    list-style: none;
    padding: 0;
    margin: 0.5em 0 0;
  }

  .palette li {
    display: flex;
    align-items: center;
    gap: 0.6em;
    margin-bottom: 0.4em;
  }

  .swatch {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    border: 1px solid #777;
    flex-shrink: 0;
  }
</style>
