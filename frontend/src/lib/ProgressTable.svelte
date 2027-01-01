<script lang="ts">
  import { onMount } from 'svelte';
  import SonaveebLink from './SonaveebLink.svelte';
  import { type Progress, type AnswerRow, LEARNED_STREAK, fetchProgress, fetchAnswers, formatDate, isLearned, accuracy } from './quiz';

  const HISTORY_LIMIT = 300;

  let rows: Progress[] = [];
  let history: AnswerRow[] = [];
  let loaded = false;
  let errorMessage = '';

  function formatAccuracy(row: Progress): string {
    const value = accuracy(row);
    return value === null ? '—' : String(value);
  }

  $: learned = rows.filter(isLearned).length;

  onMount(async () => {
    try {
      [rows, history] = await Promise.all([fetchProgress().then((map) => [...map.values()]), fetchAnswers(undefined, HISTORY_LIMIT)]);
    } catch (error: any) {
      errorMessage = `Failed to fetch progress: ${error.message}`;
      console.error(errorMessage);
    }
    loaded = true;
  });
</script>

<div class="progress">
  <h2>Edusammud · Progress · Прогресс</h2>

  {#if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if !loaded}
    <p>Laen...</p>
  {:else if rows.length === 0}
    <p>No answers yet · Пока нет ответов.</p>
  {:else}
    <p class="summary">
      Learned · Выучено: {learned} / {rows.length} (learned after {LEARNED_STREAK} correct answers in a row ·
      слово считается выученным после {LEARNED_STREAK} верных ответов подряд)
    </p>

    <div class="progress-scroll">
    <!-- svelte-ignore a11y_no_redundant_roles (Роль сохраняет семантику таблицы при мобильной CSS-сетке.) -->
    <table class="word-progress" role="table">
      <thead>
        <tr>
          <th scope="col">Word · Слово</th>
          <th scope="col">Correct · Правильно</th>
          <th scope="col">Wrong · Неверно</th>
          <th scope="col">Accuracy · Точность</th>
          <th scope="col">Streak · Подряд</th>
          <th scope="col">Last correct · Последний верный</th>
          <th scope="col">Status · Статус</th>
        </tr>
      </thead>
      <tbody>
        {#each rows as row (row.word)}
          <tr class:learned={isLearned(row)}>
            <td class="word"><SonaveebLink word={row.word} /></td>
            <td data-label="Õige · Верно">{row.correct_count}</td>
            <td data-label="Vale · Ошибки">{row.wrong_count}</td>
            <td data-label="Täpsus · Точность">{formatAccuracy(row)}%</td>
            <td data-label="Järjest · Подряд">{row.streak}</td>
            <td class="last-correct" data-label="Viimane õige · Последний верный">{formatDate(row.last_correct_at)}</td>
            <td class="status">{isLearned(row) ? 'learned ✓ запомнил' : 'learning · учу'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    </div>

    <h3>Viimased vastused · Latest answers · Последние ответы ({history.length})</h3>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Горизонтальную прокрутку истории можно фокусировать с клавиатуры.) -->
    <div class="history-scroll" role="region" aria-label="Viimased vastused · Latest answers · Последние ответы" tabindex="0">
    <table>
      <thead>
        <tr>
          <th scope="col">Aeg · Time · Время</th>
          <th scope="col">Word · Слово</th>
          <th scope="col">Typed · Написано</th>
          <th scope="col">Result · Результат</th>
        </tr>
      </thead>
      <tbody>
        {#each history as row, i (`${row.answered_at}-${row.word}-${i}`)}
          <tr class:wrong={!row.correct}>
            <td>{formatDate(row.answered_at)}</td>
            <td><SonaveebLink word={row.word} /></td>
            <td lang="et">{row.answer || '∅'}</td>
            <td>{row.correct ? '✓ õige' : '✗ vale'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    </div>
  {/if}
</div>

<style>
  .progress {
    margin-top: 30px;
    text-align: left;
  }

  .progress-scroll,
  .history-scroll {
    max-width: 100%;
    overflow-x: auto;
  }

  .history-scroll:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }

  .summary {
    opacity: 0.85;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 1em;
  }

  th,
  td {
    border: 1px solid #666;
    padding: 8px 10px;
    text-align: left;
    line-height: 1.4;
  }

  th {
    font-weight: 600;
    background-color: rgba(128, 128, 128, 0.25);
  }

  tr.learned td {
    background-color: rgba(46, 204, 113, 0.18);
  }

  tr.wrong td {
    background-color: rgba(255, 107, 107, 0.18);
  }

  h3 {
    margin: 1.5em 0 0.5em;
  }

  @media (max-width: 640px), (pointer: coarse) and (max-height: 500px) {
    .progress-scroll {
      overflow-x: visible;
    }

    .word-progress {
      display: block;
    }

    .word-progress thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }

    .word-progress tbody {
      display: grid;
      gap: 12px;
    }

    .word-progress tr {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      border: 1px solid #666;
      border-radius: 10px;
      overflow: hidden;
    }

    .word-progress td {
      display: flex;
      flex-direction: column;
      justify-content: center;
      gap: 4px;
      min-width: 0;
      padding: 8px;
      border: 0;
      border-top: 1px solid var(--border);
      overflow-wrap: anywhere;
    }

    .word-progress td[data-label]::before {
      content: attr(data-label);
      font-size: 0.75em;
      line-height: 1.3;
      opacity: 0.8;
    }

    .word-progress .word {
      grid-column: 1 / 3;
      grid-row: 1;
      border-top: 0;
      font-weight: 600;
    }

    .word-progress .status {
      grid-column: 3;
      grid-row: 1;
      border-top: 0;
      font-size: 0.8em;
      line-height: 1.3;
    }

    .word-progress .last-correct {
      grid-column: 2 / -1;
    }

    .word :global(a),
    .history-scroll :global(a) {
      display: inline-flex;
      align-items: center;
      min-width: 44px;
      min-height: 44px;
    }
  }
</style>
