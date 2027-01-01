<script lang="ts">
  import { onMount } from 'svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import type { QuizItem } from './quiz';
  import { verbQuizItems, allTenses } from './verbForms';
  import {
    type Word,
    type Verb,
    type Pair,
    type Vocabulary,
    fetchJson,
    wordItems,
    verbItems,
    gradationItems,
    numberItems,
    sentenceItems,
    cardItems,
    vocabularyItems,
    dedupe,
  } from './sources';

  type Source = {
    key: string;
    label: string;
    items: QuizItem[];
    enabled: boolean;
  };

  type Kind = 'all' | 'words' | 'phrases';

  // Режим по умолчанию: всё, только слова или только фразы (ответ из нескольких слов).
  export let kind: Kind = 'all';

  const kinds: { value: Kind; label: string }[] = [
    { value: 'all', label: 'Kõik · All · Всё' },
    { value: 'words', label: 'Sõnad · Words · Слова' },
    { value: 'phrases', label: 'Fraasid · Phrases · Фразы' },
  ];

  const titles: Record<Kind, string> = {
    all: 'Treening: kõik sõnad',
    words: 'Treening: sõnad',
    phrases: 'Treening: fraasid',
  };

  let sources: Source[] = [];
  let loaded = false;
  let errorMessage = '';

  function isPhrase(item: QuizItem): boolean {
    return item.blanks.some((blank) => blank.answer.trim().includes(' '));
  }

  $: selected = dedupe(sources.filter((source) => source.enabled).flatMap((source) => source.items));
  $: items = selected.filter((item) => kind === 'all' || (kind === 'phrases') === isPhrase(item));
  $: phraseCount = selected.filter(isPhrase).length;

  onMount(async () => {
    try {
      const [exercises, colors, verbs, pairs, vocabulary] = await Promise.all([
        fetchJson<Word[]>('/api/exercises'),
        fetchJson<Word[]>('/api/colors'),
        fetchJson<Verb[]>('/api/verbs'),
        fetchJson<Pair[]>('/api/gradation'),
        fetchJson<Vocabulary>('/api/vocabulary'),
      ]);
      sources = [
        { key: 'exercises', label: 'Harjutused · Words from the text · Слова из текста', items: wordItems(exercises), enabled: true },
        { key: 'cards', label: 'Sõnakaardid · Cards · Карточки', items: cardItems(), enabled: true },
        { key: 'colors', label: 'Värvid · Colors · Цвета', items: wordItems(colors), enabled: true },
        { key: 'numbers', label: 'Arvud · Numbers · Числа', items: numberItems(), enabled: true },
        { key: 'verbs', label: 'Verbid · Verbs MA, DA, N · Глаголы MA, DA, N', items: verbItems(verbs), enabled: true },
        { key: 'tenses', label: 'Ajavormid · Tenses · Формы времён', items: verbQuizItems(allTenses), enabled: true },
        { key: 'gradation', label: 'Astmevaheldus · Gradation · Чередование', items: gradationItems(pairs), enabled: true },
        { key: 'sentences', label: 'Laused · Sentences · Предложения', items: sentenceItems(), enabled: true },
        { key: 'b1', label: 'B1 sõnavara · B1 vocabulary · Словарь B1', items: vocabularyItems(vocabulary.themes), enabled: true },
      ];
    } catch (error: any) {
      errorMessage = `Failed to load words: ${error.message}`;
      console.error(errorMessage);
    }
    loaded = true;
  });
</script>

<div class="all-words">
  <h2>Sõnad ja fraasid · Words and phrases · Слова и фразы</h2>

  {#if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if !loaded}
    <p>Laen sõnu...</p>
  {:else}
    <fieldset class="kind-picker">
      <legend>Liik · Type · Тип ({items.length})</legend>
      {#each kinds as option (option.value)}
        <label>
          <input
            type="radio"
            name="kind"
            value={option.value}
            aria-label={option.label}
            checked={kind === option.value}
            onchange={() => (kind = option.value)}
          />
          <span>
            <span class="desktop-label">{option.label}</span>
            <span class="mobile-label" lang="et">{option.label.split(' · ')[0]}</span>
            <span class="kind-count">{#if option.value === 'phrases'}({phraseCount}){:else if option.value === 'words'}({selected.length - phraseCount}){/if}</span>
          </span>
        </label>
      {/each}
    </fieldset>

    <details class="source-picker">
      <summary>Allikad · Sources · Источники ({selected.length})</summary>
      <fieldset aria-label="Allikad · Sources · Источники">
        {#each sources as source (source.key)}
          <label>
            <input type="checkbox" bind:checked={source.enabled} />
            <span>{source.label} ({source.items.length})</span>
          </label>
        {/each}
      </fieldset>
    </details>

    {#key items}
      <QuizTrainer title={titles[kind]} {items} />
    {/key}
  {/if}
</div>

<style>
  .all-words {
    margin-top: 30px;
    text-align: left;
  }

  fieldset {
    border: 1px solid #999;
    border-radius: 8px;
    padding: 10px 14px;
    margin-bottom: 10px;
    display: flex;
    flex-wrap: wrap;
    gap: 6px 18px;
  }

  legend {
    padding: 0 6px;
    font-weight: 600;
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .mobile-label {
    display: none;
  }

  .source-picker {
    margin-bottom: 10px;
  }

  .source-picker summary {
    padding: 10px 0;
    cursor: pointer;
  }

  .source-picker summary:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  @media (max-width: 640px) {
    .all-words {
      margin-top: 16px;
    }

    fieldset {
      min-width: 0;
      padding: 8px 10px;
    }

    .kind-picker {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 6px;
    }

    .desktop-label {
      display: none;
    }

    .mobile-label, .kind-count {
      display: block;
    }

    label {
      min-width: 0;
      min-height: 44px;
      font-size: 16px;
      line-height: 1.4;
    }

    input {
      flex-shrink: 0;
    }

    .source-picker label {
      width: 100%;
    }
  }
</style>
