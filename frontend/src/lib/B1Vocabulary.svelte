<script lang="ts">
  import { onMount } from 'svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import SonaveebLink from './SonaveebLink.svelte';
  import Accuracy from './Accuracy.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import { type Vocabulary, type VocabularyTheme, fetchJson, vocabularyItems } from './sources';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';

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
      <select onchange={(event) => (selected = event.currentTarget.value)}>
        <option value={ALL} selected={selected === ALL}>Kõik teemad · All themes · Все темы ({total})</option>
        {#each themes as theme (theme.theme)}
          <option value={theme.theme} selected={selected === theme.theme}>{theme.theme} · {translationText(theme.en, theme.ru, theme.tr)} ({theme.words.length})</option>
        {/each}
      </select>
    </label>

    <details>
      <summary>Sõnad · Words · Слова ({items.length})</summary>
      {#each chosen as theme (theme.theme)}
        <h3><span lang="et">{theme.theme}</span> · <DictionaryTranslations en={theme.en} ru={theme.ru} tr={theme.tr} /></h3>
        <ul class="words">
          {#each theme.words as entry (entry.word)}
            <li>
              <VocabularyPicture word={entry.word} hint={translationText(entry.en, entry.ru, entry.tr)} size={44} />
              <span><strong><SonaveebLink word={entry.word} /></strong> — <DictionaryTranslations en={entry.en} ru={entry.ru} tr={entry.tr} /> <Accuracy word={entry.word} /></span>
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
