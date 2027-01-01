<script lang="ts">
  import ainsusMitmus from '../../../content/vocabulary/ainsus-mitmus.csv?raw';
  import anatoomia from '../../../content/vocabulary/anatoomia.csv?raw';
  import transport from '../../../content/vocabulary/transport.csv?raw';
  import loodus from '../../../content/vocabulary/loodus.csv?raw';
  import { categories, categoryLabels, collectWordCards } from './wordCards';
  import WordPicture from './WordPicture.svelte';
  import WordCardPractice from './WordCardPractice.svelte';
  import Accuracy from './Accuracy.svelte';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations';

  const words = collectWordCards({ 'ainsus-mitmus': ainsusMitmus, anatoomia, transport, loodus });
  let category = $state('Все слова');
  let mode = $state<'cards' | 'write' | 'speak'>('cards');
  const modes = [
    { id: 'cards', label: 'Cards · Карточки', mobileLabel: 'Карточки' },
    { id: 'write', label: 'Write · Написать', mobileLabel: 'Писать' },
    { id: 'speak', label: 'Speak · Сказать', mobileLabel: 'Говорить' },
  ] as const;
  let revealed = $state<string[]>([]);
  let visibleWords = $derived(
    words.filter((entry) => category === 'Все слова' || entry.categories.includes(category)),
  );
  let allVisibleRevealed = $derived(
    visibleWords.every((entry) => revealed.includes(entry.word)),
  );

  function toggleWord(word: string) {
    revealed = revealed.includes(word)
      ? revealed.filter((entry) => entry !== word)
      : [...revealed, word];
  }

  function toggleTranslations() {
    const visible = visibleWords.map((entry) => entry.word);
    revealed = allVisibleRevealed
      ? revealed.filter((word) => !visible.includes(word))
      : [...new Set([...revealed, ...visible])];
  }
</script>

<section class="word-cards" aria-labelledby="word-cards-title" lang="ru">
  <header>
    <div>
      <h2 id="word-cards-title" lang="et">Sõnakaardid</h2>
      <p>Estonian in pictures · Эстонский в картинках</p>
    </div>
    <span class="word-count" aria-live="polite">{visibleWords.length} / {words.length} слов</span>
  </header>

  <div class="categories modes" role="group" aria-label="Режим тренировки">
    {#each modes as item}
      <button
        type="button"
        class:chosen={mode === item.id}
        aria-label={item.label}
        aria-pressed={mode === item.id}
        onclick={() => (mode = item.id)}
      >
        <span class="desktop-label">{item.label}</span>
        <span class="mobile-label">{item.mobileLabel}</span>
      </button>
    {/each}
  </div>

  <div class="toolbar">
    <label class="mobile-category">
      <span>Teema · Тема</span>
      <select onchange={(event) => (category = event.currentTarget.value)}>
        {#each categories as item (item)}
          <option value={item} selected={category === item}>{categoryLabels[item]}</option>
        {/each}
      </select>
    </label>
    <div class="categories category-buttons" role="group" aria-label="Темы карточек">
      {#each categories as item}
        <button
          type="button"
          class:chosen={category === item}
          aria-pressed={category === item}
          onclick={() => (category = item)}
        >{categoryLabels[item]}</button>
      {/each}
    </div>
    {#if mode === 'cards'}
      <button
        class="translations-toggle"
        type="button"
        aria-label={allVisibleRevealed ? 'Hide translations · Скрыть переводы' : 'Show translations · Показать переводы'}
        onclick={toggleTranslations}
      >
        <span class="desktop-label">{allVisibleRevealed ? 'Hide translations · Скрыть переводы' : 'Show translations · Показать переводы'}</span>
        <span class="mobile-label">{allVisibleRevealed ? 'Скрыть переводы' : 'Показать переводы'}</span>
      </button>
    {/if}
  </div>

  {#if mode !== 'cards'}
    {#key `${mode}:${category}`}
      <WordCardPractice words={visibleWords} {mode} />
    {/key}
  {:else}
  <ul class="card-grid" aria-label="Карточки слов">
    {#each visibleWords as entry (entry.word)}
      {@const isRevealed = revealed.includes(entry.word)}
      {@const wordLabel = entry.plural ? entry.word + ', ' + entry.plural : entry.word}
      <li>
        <button
          class="word-card"
          class:revealed={isRevealed}
          type="button"
          aria-pressed={isRevealed}
          aria-label={`${isRevealed ? 'Скрыть' : 'Показать'} перевод слова ${wordLabel}${isRevealed ? `: ${translationText(entry.en, entry.translation, entry.tr)}` : ''}`}
          onclick={() => toggleWord(entry.word)}
        >
          <WordPicture card={entry} label={entry.word} lang="et" />
          <span class="card-text">
            <span class="estonian" class:paired={Boolean(entry.plural)} lang="et">
              {#if entry.plural}<span class="form-label">Ainsus</span>{/if}
              {entry.word} <Accuracy word={entry.word} />
              {#if entry.plural}<span class="form-label">Mitmus</span>{entry.plural}{/if}
            </span>
            <span class="translation" class:hint={!isRevealed} aria-live="polite">
              {#if isRevealed}
                <DictionaryTranslations en={entry.en} ru={entry.translation} tr={entry.tr} />
              {:else}
                <span class="desktop-label">Show translation · Показать перевод</span>
                <span class="mobile-label">Перевод</span>
              {/if}
            </span>
          </span>
        </button>
      </li>
    {/each}
  </ul>
  {/if}
</section>

<style>
  .word-cards {
    max-width: 1060px;
    margin: 36px auto;
    text-align: left;
    letter-spacing: 0;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 24px;
  }

  h2 {
    margin-bottom: 6px;
    font-size: 30px;
    line-height: 1.2;
  }

  p, .word-count {
    color: var(--text);
    font-size: 15px;
  }

  .word-count {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .toolbar, .categories {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .toolbar {
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 20px;
  }

  .modes {
    margin-bottom: 16px;
  }

  .mobile-category, .mobile-label {
    display: none;
  }

  button {
    font: inherit;
    cursor: pointer;
    -webkit-tap-highlight-color: transparent;
  }

  .categories button, .translations-toggle {
    min-height: 44px;
    padding: 8px 13px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--bg);
    color: var(--text-h);
    font-size: 14px;
  }

  .categories .chosen {
    border-color: #b5340b;
    background: #b5340b;
    color: #fff;
  }

  .translations-toggle {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  button:hover {
    border-color: #b5340b;
  }

  button:focus-visible {
    outline: 3px solid var(--accent);
    outline-offset: 4px;
  }

  button:active {
    transform: translateY(1px);
  }

  .card-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 18px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .word-card {
    display: block;
    width: 100%;
    height: 100%;
    overflow: hidden;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--bg);
    text-align: left;
  }

  .word-card.revealed {
    border-color: #b5340b;
  }

  .card-text {
    display: grid;
    gap: 4px;
    padding: 15px 17px 17px;
  }

  .estonian {
    color: var(--text-h);
    font-size: 23px;
    line-height: 1.3;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .paired { font-size: 20px; }

  .form-label {
    display: block;
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
  }

  .form-label:not(:first-child) { margin-top: 5px; }

  .translation {
    min-height: 24px;
    color: var(--text-h);
    font-size: 15px;
    line-height: 24px;
  }

  .hint {
    color: var(--text);
    font-size: 13px;
  }

  @media (max-width: 760px) {
    .card-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 12px;
    }

    .word-cards {
      margin-top: 28px;
    }

    .card-text {
      padding: 12px;
    }

    .estonian {
      font-size: 21px;
    }
  }

  @media (max-width: 640px) {
    .word-cards {
      margin: 16px auto;
    }

    header {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      gap: 6px 8px;
      margin-bottom: 14px;
    }

    header > div {
      display: contents;
    }

    h2 {
      margin: 0;
      font-size: 26px;
    }

    header p {
      grid-column: 1 / -1;
      grid-row: 2;
      margin: 0;
      line-height: 1.4;
    }

    .word-count {
      grid-column: 2;
      grid-row: 1;
      align-self: center;
    }

    p, .word-count, .translation, .hint {
      font-size: 16px;
    }

    .desktop-label, .category-buttons {
      display: none;
    }

    .mobile-label {
      display: inline;
    }

    .modes {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 6px;
      margin-bottom: 10px;
    }

    .categories button {
      min-width: 0;
      padding: 8px 6px;
      font-size: 16px;
    }

    .toolbar {
      display: grid;
      gap: 8px;
      margin-bottom: 12px;
    }

    .mobile-category {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      align-items: center;
      gap: 8px;
      font-size: 16px;
    }

    select {
      width: 100%;
      min-width: 0;
      min-height: 44px;
      padding: 8px;
      border: 1px solid var(--border);
      border-radius: 8px;
      background: var(--bg);
      color: var(--text-h);
      font: inherit;
    }

    select:focus-visible {
      outline: 3px solid var(--accent);
      outline-offset: 3px;
    }

    .translations-toggle {
      width: 100%;
      font-size: 16px;
    }

    .card-grid {
      gap: 10px;
    }

    .card-text {
      padding: 10px;
    }

    .paired { font-size: 17px; }
  }
</style>
