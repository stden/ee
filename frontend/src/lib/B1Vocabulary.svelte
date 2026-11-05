<script lang="ts">
  import { onMount } from 'svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import SonaveebLink from './SonaveebLink.svelte';
  import Accuracy from './Accuracy.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import { type Vocabulary, type VocabularyTheme, fetchJson, vocabularyItems } from './sources';

  const ALL = '';

  let themes: VocabularyTheme[] = [];
  let selected = ALL;
  let loaded = false;
  let errorMessage = '';

  $: chosen = selected === ALL ? themes : themes.filter((theme) => theme.theme === selected);
  $: items = vocabularyItems(chosen);
  $: total = themes.reduce((sum, theme) => sum + theme.words.length, 0);

  onMount(async () => {
    try {
      themes = (await fetchJson<Vocabulary>('/api/vocabulary')).themes;
    } catch (error: any) {
      errorMessage = `Failed to fetch vocabulary: ${error.message}`;
      console.error(errorMessage);
    }
    loaded = true;
  });
</script>

<div class="vocabulary">
  <h2>B1 sõnavara · B1 vocabulary · Словарь B1</h2>

  {#if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if !loaded}
    <p>Laen sõnu...</p>
  {:else if themes.length === 0}
    <p>Sõnastik on veel tühi · The vocabulary is still empty · Словарь ещё пуст.</p>
  {:else}
    <label class="picker">
      Teema · Theme · Тема
      <select bind:value={selected}>
        <option value={ALL}>Kõik teemad · All themes · Все темы ({total})</option>
        {#each themes as theme (theme.theme)}
          <option value={theme.theme}>{theme.theme} · {theme.en} · {theme.ru} ({theme.words.length})</option>
        {/each}
      </select>
    </label>

    <details>
      <summary>Sõnad · Words · Слова ({items.length})</summary>
      {#each chosen as theme (theme.theme)}
        <h3>{theme.theme} · {theme.en} · {theme.ru}</h3>
        <ul class="words">
          {#each theme.words as entry (entry.word)}
            <li>
              <VocabularyPicture word={entry.word} hint={entry.en + ' · ' + entry.ru} size={44} />
              <span><strong><SonaveebLink word={entry.word} /></strong> — {entry.en} · {entry.ru} <Accuracy word={entry.word} /></span>
            </li>
          {/each}
        </ul>
      {/each}
    </details>

    {#key selected}
      <QuizTrainer title="Treening: B1 sõnavara" {items} />
    {/key}
  {/if}
</div>

<style>
  .vocabulary {
    margin-top: 30px;
    text-align: left;
  }

  .picker {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 1em;
  }

  select {
    font: inherit;
    padding: 6px 10px;
    max-width: 100%;
  }

  h3 {
    margin: 1em 0 0.3em;
    font-size: 1.05em;
  }

  .words {
    list-style: none;
    padding: 0;
    margin: 0;
    columns: 2;
  }

  .words li {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 0.5em;
    break-inside: avoid;
  }

  .words li > span {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  @media (max-width: 640px) {
    .words {
      columns: 1;
    }
  }
</style>
