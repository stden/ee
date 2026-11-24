<script lang="ts">
  import Accuracy from './Accuracy.svelte';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import LetterButtons from './LetterButtons.svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import SonaveebLink from './SonaveebLink.svelte';
  import {
    HOMEWORK_KEELEKLIKK_URL,
    HOMEWORK_STORAGE_KEY,
    clothingReviewWords,
    homeworkSentences,
    isHomeworkBlankCorrect,
    patternQuizItems,
    patternWords,
  } from './homework';
  import { templateParts } from './pastSentences';
  import { normalize, recordAnswer } from './quiz';

  type FilterMode = 'all' | 'unfilled' | 'wrong';

  function emptyAnswersGrid(): string[][] {
    return homeworkSentences.map((sentence) => sentence.blanks.map(() => ''));
  }

  function loadAnswers(): string[][] {
    const empty = emptyAnswersGrid();
    try {
      const raw = window.localStorage.getItem(HOMEWORK_STORAGE_KEY);
      if (!raw) return empty;
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return empty;
      return homeworkSentences.map((sentence, s) => {
        const row = Array.isArray(parsed[s]) ? parsed[s] : [];
        return sentence.blanks.map((_, b) => (typeof row[b] === 'string' ? row[b] : ''));
      });
    } catch {
      return empty;
    }
  }

  function saveAnswers(grid: string[][]) {
    try {
      window.localStorage.setItem(HOMEWORK_STORAGE_KEY, JSON.stringify(grid));
    } catch {
      // Ignore storage errors in private browsing or restricted contexts.
    }
  }

  function clearSavedAnswers() {
    try {
      window.localStorage.removeItem(HOMEWORK_STORAGE_KEY);
    } catch {
      // Ignore storage errors in private browsing or restricted contexts.
    }
  }

  const patternItems = patternQuizItems();
  const totalBlanks = homeworkSentences.reduce((sum, sentence) => sum + sentence.blanks.length, 0);

  let answers = $state<string[][]>(loadAnswers());
  let checkedRows = $state<boolean[]>(homeworkSentences.map(() => false));
  let recorded = new Set<string>();
  let filterMode = $state<FilterMode>('all');
  let showVerbHints = $state(false);
  let saveError = $state('');
  let activeInput = $state<HTMLInputElement | null>(null);

  function rememberInput(event: FocusEvent) {
    if (event.target instanceof HTMLInputElement) activeInput = event.target;
  }

  function isSentenceCorrect(s: number): boolean {
    return homeworkSentences[s].blanks.every((blank, b) => isHomeworkBlankCorrect(answers[s][b], blank));
  }

  function isSentenceUnfilled(s: number): boolean {
    return homeworkSentences[s].blanks.some((_, b) => normalize(answers[s][b]) === '');
  }

  function isSentenceWrong(s: number): boolean {
    return checkedRows[s] && !isSentenceCorrect(s);
  }

  const filledCount = $derived(
    homeworkSentences.reduce(
      (sum, sentence, s) => sum + sentence.blanks.filter((_, b) => normalize(answers[s][b]) !== '').length,
      0,
    ),
  );
  const checkedBlanksCount = $derived(
    homeworkSentences.reduce(
      (sum, sentence, s) => sum + (checkedRows[s] ? sentence.blanks.length : 0),
      0,
    ),
  );
  const correctCount = $derived(
    homeworkSentences.reduce(
      (sum, sentence, s) =>
        sum + (checkedRows[s] ? sentence.blanks.filter((blank, b) => isHomeworkBlankCorrect(answers[s][b], blank)).length : 0),
      0,
    ),
  );
  const unfilledSentenceCount = $derived(
    homeworkSentences.filter((_, s) => isSentenceUnfilled(s)).length,
  );
  const wrongSentenceCount = $derived(
    homeworkSentences.filter((_, s) => isSentenceWrong(s)).length,
  );
  const visibleEntries = $derived(
    homeworkSentences
      .map((sentence, index) => ({ sentence, index }))
      .filter(({ index }) => {
        if (filterMode === 'unfilled') return isSentenceUnfilled(index);
        if (filterMode === 'wrong') return isSentenceWrong(index);
        return true;
      }),
  );

  function handleInput(s: number) {
    checkedRows[s] = false;
    saveAnswers(answers);
  }

  function checkSentence(s: number) {
    checkedRows[s] = true;
  }

  async function checkAll() {
    checkedRows = homeworkSentences.map(() => true);
    saveError = '';
    for (const [s, sentence] of homeworkSentences.entries()) {
      for (const [b, blank] of sentence.blanks.entries()) {
        const key = `${s}:${b}:${normalize(answers[s][b])}`;
        if (recorded.has(key)) continue;
        try {
          await recordAnswer(blank.answer, isHomeworkBlankCorrect(answers[s][b], blank), answers[s][b]);
          recorded.add(key);
        } catch (error: unknown) {
          const message = error instanceof Error ? error.message : String(error);
          saveError = `Progress not saved · прогресс не сохранён: ${message}`;
        }
      }
    }
  }

  function reset() {
    answers = emptyAnswersGrid();
    checkedRows = homeworkSentences.map(() => false);
    recorded = new Set();
    filterMode = 'all';
    saveError = '';
    clearSavedAnswers();
  }
</script>

<section class="homework">
  <header class="intro">
    <h2>Kodutöö · Домашнее задание</h2>
    <p class="subtitle">Merike tund · Урок с преподавателем: узоры, одежда и прошедшее время (<em>lihtminevik</em>)</p>
  </header>

  <section class="card review-card" aria-labelledby="hw-review-heading">
    <div class="review-header">
      <div>
        <h3 id="hw-review-heading">Kordasime: RIIDED · Повторяли: одежда</h3>
        <p class="note">Материалы урока на Keeleklikk (уровень A, урок 9.3.17)</p>
      </div>
      <a class="keeleklikk-link" href={HOMEWORK_KEELEKLIKK_URL} target="_blank" rel="noopener noreferrer">
        Keeleklikk: Riided ↗
      </a>
    </div>

    <details class="clothing-details">
      <summary>Sõnad kordamiseks · Слова по теме «Одежда» ({clothingReviewWords.length})</summary>
      <ul class="clothing-grid">
        {#each clothingReviewWords as item (item.word)}
          <li>
            <strong><SonaveebLink word={item.word} /></strong> <Accuracy word={item.word} />
            <span class="meaning"><DictionaryTranslations en={item.en} ru={item.ru} tr={item.tr} /></span>
          </li>
        {/each}
      </ul>
    </details>
  </section>

  <section class="card patterns-card" aria-labelledby="hw-patterns-heading">
    <h3 id="hw-patterns-heading">Uued sõnad · Новые слова (Mustrid · Узоры)</h3>
    <ul class="pattern-grid">
      {#each patternWords as item (item.word)}
        <li class="pattern-item">
          <svg class="pattern-swatch" viewBox="0 0 44 44" width="44" height="44" aria-hidden="true">
            {#if item.pattern === 'striped'}
              <rect width="44" height="44" rx="8" fill="#f5efe6" />
              <path d="M5 0h7v44H5zm14 0h7v44h-7zm14 0h7v44h-7z" fill="#1f6f78" />
            {:else if item.pattern === 'dotted'}
              <rect width="44" height="44" rx="8" fill="#213555" />
              <circle cx="11" cy="11" r="4" fill="#f7eedd" />
              <circle cx="31" cy="11" r="4" fill="#f7eedd" />
              <circle cx="21" cy="22" r="4" fill="#f7eedd" />
              <circle cx="11" cy="33" r="4" fill="#f7eedd" />
              <circle cx="31" cy="33" r="4" fill="#f7eedd" />
            {:else if item.pattern === 'floral'}
              <rect width="44" height="44" rx="8" fill="#e9f2e4" />
              <circle cx="22" cy="14" r="5" fill="#e06d83" />
              <circle cx="30" cy="22" r="5" fill="#e06d83" />
              <circle cx="22" cy="30" r="5" fill="#e06d83" />
              <circle cx="14" cy="22" r="5" fill="#e06d83" />
              <circle cx="22" cy="22" r="4" fill="#f4c430" />
            {:else if item.pattern === 'checkered'}
              <rect width="44" height="44" rx="8" fill="#f7efe5" />
              <rect x="0" y="0" width="22" height="22" fill="#c8553d" opacity="0.75" />
              <rect x="22" y="22" width="22" height="22" fill="#c8553d" opacity="0.75" />
              <rect x="22" y="0" width="22" height="22" fill="#2d4a53" opacity="0.28" />
              <rect x="0" y="22" width="22" height="22" fill="#2d4a53" opacity="0.28" />
            {:else if item.pattern === 'solid'}
              <rect width="44" height="44" rx="8" fill="#3a6ea5" />
            {:else}
              <rect width="44" height="44" rx="8" fill="#fff6e0" />
              <path d="M0 0h22v22H0z" fill="#e65f5c" />
              <path d="M22 0h22v22H22z" fill="#3caea3" />
              <path d="M0 22h22v22H0z" fill="#f6d55c" />
              <path d="M22 22h22v22H22z" fill="#6b5b95" />
              <circle cx="22" cy="22" r="7" fill="#fff" />
            {/if}
          </svg>
          <div class="pattern-body">
            <div class="pattern-word">
              <strong><SonaveebLink word={item.word} /></strong> <Accuracy word={item.word} />
            </div>
            <div class="pattern-tr">
              <DictionaryTranslations en={item.en} ru={item.ru} tr={item.tr} />
            </div>
            <div class="pattern-example"><span lang="et">{item.exampleEt}</span> — {item.exampleRu}</div>
          </div>
        </li>
      {/each}
    </ul>

    <details class="pattern-quiz">
      <summary>Harjuta uusi sõnu · Потренировать новые слова</summary>
      <QuizTrainer title="Treening: uued sõnad (mustrid)" items={patternItems} />
    </details>
  </section>

  <section class="card exercise-card" aria-labelledby="hw-exercise-heading">
    <h3 id="hw-exercise-heading">Harjutus · Lihtminevik ({homeworkSentences.length} lauset)</h3>
    <p class="note">Впиши эстонский глагол в простом прошедшем времени (<em>lihtminevik</em>) вместо английской подсказки. Ответы сохраняются в браузере.</p>

    {#if saveError}
      <p class="warn">{saveError}</p>
    {/if}

    <div class="toolbar">
      <div class="counters">
        <span>Täidetud · Заполнено: <strong>{filledCount} / {totalBlanks}</strong></span>
        {#if checkedBlanksCount > 0}
          <span>Õiged · Верно: <strong>{correctCount} / {checkedBlanksCount}</strong></span>
        {/if}
      </div>

      <div class="toolbar-controls">
        <div class="filter-group" role="group" aria-label="Filter · Фильтр">
          <button type="button" aria-pressed={filterMode === 'all'} onclick={() => (filterMode = 'all')}>
            Kõik ({homeworkSentences.length})
          </button>
          <button type="button" aria-pressed={filterMode === 'unfilled'} onclick={() => (filterMode = 'unfilled')}>
            Täitmata ({unfilledSentenceCount})
          </button>
          <button type="button" aria-pressed={filterMode === 'wrong'} onclick={() => (filterMode = 'wrong')}>
            Vead ({wrongSentenceCount})
          </button>
        </div>

        <button type="button" class="toggle-hints" aria-pressed={showVerbHints} onclick={() => (showVerbHints = !showVerbHints)}>
          Verbi vihjed · Инфинитивы
        </button>
      </div>
    </div>

    {#if visibleEntries.length === 0}
      <p class="empty">
        {#if filterMode === 'unfilled'}
          Kõik laused on täidetud!
        {:else}
          Kontrollitud lausetes vigu ei ole.
        {/if}
      </p>
    {:else}
      <ol class="sentence-list" onfocusin={rememberInput}>
        {#each visibleEntries as entry (entry.sentence.id)}
          {@const s = entry.index}
          {@const sentence = entry.sentence}
          {@const rowAllRight = checkedRows[s] && isSentenceCorrect(s)}
          <li value={sentence.id} class:row-done={rowAllRight}>
            <div class="sentence-row">
              <div class="sentence-text">
                {#each templateParts(sentence.template) as part, p (p)}
                  {#if part.blank === undefined}
                    {part.text}
                  {:else}
                    {@const blank = sentence.blanks[part.blank]}
                    <span class="blank-wrap">
                      <input
                        bind:value={answers[s][part.blank]}
                        oninput={() => handleInput(s)}
                        onkeydown={(event) => {
                          if (event.key === 'Enter') {
                            event.preventDefault();
                            checkSentence(s);
                          }
                        }}
                        placeholder="{blank.en} · {blank.ru}"
                        aria-label="Lause {sentence.id}, {blank.en}"
                        autocomplete="off"
                        autocapitalize="none"
                        autocorrect="off"
                        spellcheck={false}
                        lang="et"
                        class:right={checkedRows[s] && isHomeworkBlankCorrect(answers[s][part.blank], blank)}
                        class:wrong={checkedRows[s] && !isHomeworkBlankCorrect(answers[s][part.blank], blank)}
                      />
                      {#if showVerbHints}
                        <span class="verb-hint" lang="et">({blank.verb})</span>
                      {/if}
                    </span>
                  {/if}
                {/each}
              </div>

              <button
                type="button"
                class="row-check"
                class:row-ok={rowAllRight}
                aria-label="Kontrolli lauset {sentence.id}"
                onclick={() => checkSentence(s)}
              >
                {rowAllRight ? '✓' : 'Kontrolli'}
              </button>
            </div>

            {#if checkedRows[s]}
              <div class="answer" lang="et">{sentence.estonian}</div>
            {/if}
          </li>
        {/each}
      </ol>
    {/if}

    <div class="sticky-bar" onfocusin={rememberInput}>
      <LetterButtons target={activeInput} />
      <div class="actions">
        <button type="button" class="primary-action" onclick={checkAll}>Kontrolli kõik · Проверить всё</button>
        <button type="button" onclick={reset}>Alusta uuesti · Сбросить</button>
        {#if checkedBlanksCount > 0}
          <span class="score-summary">Õigeid: {correctCount} / {totalBlanks}</span>
        {/if}
      </div>
    </div>
  </section>
</section>

<style>
  .homework {
    margin-top: 24px;
    text-align: left;
    display: grid;
    gap: 20px;
  }

  .intro h2 {
    margin: 0 0 6px;
  }

  .subtitle,
  .note {
    margin: 0;
    opacity: 0.85;
  }

  .warn {
    color: #b26a00;
    margin: 0.5em 0;
  }

  .card {
    padding: 16px;
    border: 1px solid var(--border, #d0d0d0);
    border-radius: 10px;
    background: var(--bg, transparent);
  }

  .card h3 {
    margin: 0 0 8px;
  }

  .review-header {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }

  .keeleklikk-link {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    padding: 8px 14px;
    border: 1px solid var(--border, #888);
    border-radius: 8px;
    font-weight: 600;
    text-decoration: none;
  }

  .clothing-details {
    margin-top: 12px;
  }

  .clothing-details summary,
  .pattern-quiz summary {
    cursor: pointer;
    font-weight: 600;
    padding: 4px 0;
  }

  .clothing-grid {
    list-style: none;
    padding: 0;
    margin: 10px 0 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 8px 14px;
  }

  .clothing-grid li {
    display: grid;
    gap: 2px;
    padding: 6px 8px;
    border-radius: 6px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.25));
  }

  .clothing-grid .meaning {
    font-size: 0.9em;
    opacity: 0.9;
  }

  .pattern-grid {
    list-style: none;
    padding: 0;
    margin: 12px 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 12px;
  }

  .pattern-item {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 10px 12px;
    border-radius: 8px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
  }

  .pattern-swatch {
    flex-shrink: 0;
    border-radius: 8px;
    border: 1px solid rgba(128, 128, 128, 0.35);
  }

  .pattern-body {
    min-width: 0;
    display: grid;
    gap: 3px;
  }

  .pattern-tr {
    font-size: 0.92em;
  }

  .pattern-example {
    font-size: 0.85em;
    opacity: 0.8;
  }

  .pattern-quiz {
    margin-top: 12px;
  }

  .toolbar {
    margin: 14px 0;
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 10px 14px;
  }

  .counters {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    font-size: 0.95em;
  }

  .toolbar-controls {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  .filter-group {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  button {
    font: inherit;
    min-height: 44px;
    padding: 6px 12px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  button[aria-pressed='true'] {
    background: #b5340b;
    border-color: #b5340b;
    color: #fff;
    font-weight: 600;
  }

  .empty {
    padding: 16px 0;
    font-weight: 500;
  }

  .sentence-list {
    padding-left: 2em;
    margin: 0;
    display: grid;
    gap: 10px;
  }

  .sentence-list li {
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.25));
  }

  .sentence-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .sentence-text {
    flex: 1 1 auto;
    min-width: 0;
    font-size: 1.05em;
    line-height: 1.9;
  }

  .blank-wrap {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 100%;
  }

  .sentence-text input {
    box-sizing: border-box;
    max-width: 100%;
    font: inherit;
    min-height: 40px;
    padding: 4px 8px;
    width: 12.5em;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    vertical-align: middle;
  }

  .sentence-text input.right {
    background-color: rgba(46, 204, 113, 0.35);
    border-color: #1a9c4a;
  }

  .sentence-text input.wrong {
    background-color: rgba(255, 107, 107, 0.35);
    border-color: #c93b3b;
  }

  .verb-hint {
    font-size: 0.85em;
    opacity: 0.78;
    white-space: nowrap;
  }

  .row-check {
    flex-shrink: 0;
    min-height: 38px;
    padding: 4px 10px;
    font-size: 0.9em;
  }

  .row-check.row-ok {
    border-color: #1a9c4a;
    color: #1a9c4a;
    font-weight: 700;
  }

  .answer {
    margin-top: 6px;
    font-weight: 600;
    color: #1a9c4a;
  }

  .sticky-bar {
    position: sticky;
    bottom: 0;
    margin-top: 16px;
    padding: 10px 12px;
    border-top: 1px solid var(--border, #bbb);
    background: var(--bg, #fff);
    z-index: 5;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  .primary-action {
    background: #b5340b;
    border-color: #b5340b;
    color: #fff;
    font-weight: 600;
  }

  .score-summary {
    font-weight: 600;
  }

  @media (prefers-color-scheme: dark) {
    .sticky-bar {
      background: var(--bg, #242424);
    }
  }

  @media (max-width: 640px), (pointer: coarse) {
    .card {
      padding: 12px;
    }

    .sentence-list {
      padding-left: 1.5em;
    }

    .sentence-row {
      flex-direction: column;
      align-items: stretch;
    }

    .sentence-text input {
      width: min(100%, 14em);
      font-size: 16px;
      min-height: 44px;
    }

    .row-check {
      align-self: flex-end;
      min-height: 44px;
    }
  }
</style>
