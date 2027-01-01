<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import SonaveebLink from './SonaveebLink.svelte';
  import LetterButtons from './LetterButtons.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import {
    type QuizItem,
    type ProgressMap,
    type AnswerRow,
    normalize,
    isLearned,
    itemLearned,
    accuracy,
    progressStore,
    loadProgress,
    rememberProgress,
    fetchAnswers,
    recordAnswer,
    formatDate,
    orderByPriority,
  } from './quiz';

  export let title = 'Treening';
  export let items: QuizItem[] = [];

  let progress: ProgressMap = new Map();
  const unsubscribe = progressStore.subscribe((map) => (progress = map));
  onDestroy(unsubscribe);
  let loaded = false;
  let queue: QuizItem[] = [];
  let position = 0;
  let answers: string[] = [];
  // Прошлые ошибочные написания каждого поля, показываются после проверки.
  let mistakes: AnswerRow[][] = [];
  let checked = false;
  let score = 0;
  let saveError = '';
  // Счётчик текущего задания, чтобы запоздалые ответы API не перезаписывали чужие ошибки.
  let requestId = 0;
  // Поле, в которое кнопки букв вставляют символ: последнее получившее фокус.
  let activeInput: HTMLInputElement | null = null;

  $: current = queue[position];
  $: learnedCount = items.filter((item) => itemLearned(item, progress)).length;
  $: if (loaded && items) restart();

  onMount(async () => {
    try {
      await loadProgress();
    } catch (error: any) {
      saveError = `Progress unavailable · прогресс недоступен: ${error.message}`;
    }
    loaded = true;
  });

  function restart() {
    queue = orderByPriority(items, progress);
    position = 0;
    score = 0;
    startItem();
  }

  function startItem() {
    requestId += 1;
    answers = (queue[position]?.blanks ?? []).map(() => '');
    mistakes = (queue[position]?.blanks ?? []).map(() => []);
    checked = false;
  }

  function isCorrect(index: number): boolean {
    return normalize(answers[index]) === normalize(current.blanks[index].answer);
  }

  async function check() {
    if (!current || checked) return;
    checked = true;
    saveError = '';
    const blanks = current.blanks;
    const typed = [...answers];
    const runId = requestId;
    const results = blanks.map((_, index) => isCorrect(index));
    if (results.every(Boolean)) score += 1;
    for (const [index, blank] of blanks.entries()) {
      try {
        rememberProgress(await recordAnswer(blank.answer, results[index], typed[index]));
        const history = await fetchAnswers(blank.answer, 20);
        if (runId === requestId) {
          mistakes[index] = history.filter((row) => !row.correct).slice(0, 5);
          mistakes = mistakes;
        }
      } catch (error: any) {
        saveError = `Progress not saved · прогресс не сохранён: ${error.message}`;
      }
    }
  }

  function next() {
    position += 1;
    startItem();
  }

  function focus(node: HTMLInputElement) {
    // На телефоне открываем клавиатуру только после нажатия ученика.
    if (!window.matchMedia?.('(pointer: coarse)').matches) node.focus({ preventScroll: true });
    activeInput = node;
  }

  function rememberInput(event: FocusEvent) {
    if (event.target instanceof HTMLInputElement) activeInput = event.target;
  }
</script>

<div class="trainer">
  <h2>{title}</h2>

  {#if saveError}
    <p class="warn">{saveError}</p>
  {/if}

  {#if !loaded}
    <p>Laen...</p>
  {:else if current}
    <p class="meta">
      {position + 1} / {queue.length} · Skoor: {score} · Learned · Выучено: {learnedCount} / {items.length}
    </p>

    <VocabularyPicture word={current.blanks[0].answer} hint={current.prompt} picture={current.picture} size={96} />

    <p class="question">{current.prompt}</p>

    <form
      onsubmit={(event) => {
        event.preventDefault();
        check();
      }}
      onfocusin={rememberInput}
    >
      {#each current.blanks as blank, index (`${position}-${blank.label}-${blank.answer}`)}
        <div class="blank">
          <label>
            <span class="label">{blank.label}</span>
            {#if index === 0}
              <input
                bind:value={answers[index]}
                disabled={checked}
                autocomplete="off"
                autocapitalize="none"
                autocorrect="off"
                spellcheck={false}
                enterkeyhint="done"
                lang="et"
                use:focus
                class:right={checked && isCorrect(index)}
                class:wrong={checked && !isCorrect(index)}
              />
            {:else}
              <input
                bind:value={answers[index]}
                disabled={checked}
                autocomplete="off"
                autocapitalize="none"
                autocorrect="off"
                spellcheck={false}
                enterkeyhint="done"
                lang="et"
                class:right={checked && isCorrect(index)}
                class:wrong={checked && !isCorrect(index)}
              />
            {/if}
          </label>
          {#if checked}
            {@const row = progress.get(normalize(blank.answer))}
            {#if isCorrect(index)}
              <span class="ok">Õige! <SonaveebLink word={blank.answer} /></span>
            {:else}
              <span class="bad">Vale. Õige: <strong><SonaveebLink word={blank.answer} /></strong></span>
            {/if}
            {#if row}
              <span class="stats">
                Correct · правильно: {row.correct_count} of · из {row.correct_count + row.wrong_count} ({accuracy(row)}%), streak · подряд: {row.streak}, last · последний раз:
                {formatDate(row.last_correct_at)} — {isLearned(row) ? 'learned ✓ запомнил' : 'learning · учу'}
              </span>
            {/if}
            {#if mistakes[index]?.length}
              <span class="stats">
                Earlier mistakes · ошибки раньше:
                {#each mistakes[index] as mistake, i}{i ? ', ' : ''}<s lang="et">{mistake.answer || '∅'}</s> ({formatDate(mistake.answered_at)}){/each}
              </span>
            {/if}
          {/if}
        </div>
      {/each}

      {#if !checked}
        <LetterButtons target={activeInput} />
        <button type="submit">Kontrolli</button>
      {:else}
        <button type="button" onclick={next}>Edasi</button>
      {/if}
    </form>
  {:else}
    <p class="done">Valmis! Skoor: {score} / {queue.length} · Learned · Выучено: {learnedCount} / {items.length}</p>
    <button type="button" onclick={restart}>Uuesti</button>
  {/if}
</div>

<style>
  .trainer {
    margin-top: 30px;
    text-align: left;
  }

  .meta {
    opacity: 0.85;
  }

  .warn {
    color: #b26a00;
  }

  .question {
    font-size: 1.4em;
    margin: 0.5em 0 0.8em;
  }

  .blank {
    margin-bottom: 0.8em;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 0.3em;
  }

  .label {
    font-size: 0.95em;
    opacity: 0.85;
  }

  input {
    font: inherit;
    font-size: 1.1em;
    padding: 8px 12px;
    max-width: 20em;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  input.right {
    background-color: rgba(46, 204, 113, 0.35);
  }

  input.wrong {
    background-color: rgba(255, 107, 107, 0.35);
  }

  button {
    font: inherit;
    padding: 8px 16px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  .ok,
  .bad {
    display: block;
    font-weight: 600;
    margin-top: 0.3em;
  }

  .ok {
    color: #1a9c4a;
  }

  .bad {
    color: #d32f2f;
  }

  .stats {
    display: block;
    font-size: 0.9em;
    opacity: 0.85;
    margin-top: 0.2em;
  }

  .done {
    font-size: 1.2em;
    font-weight: 600;
  }

  @media (max-width: 640px), (pointer: coarse) {
    .trainer { margin-top: 24px; }
    .meta { margin: 10px 0 14px; font-size: 14px; line-height: 1.5; }
    .question { font-size: 20px; line-height: 1.4; overflow-wrap: anywhere; }
    input { box-sizing: border-box; width: 100%; max-width: none; min-width: 0; min-height: 48px; }
    form > button { min-height: 48px; width: 100%; border-color: #b5340b; background: #b5340b; color: #fff; }
  }
</style>
