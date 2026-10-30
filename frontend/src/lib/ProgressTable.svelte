<script lang="ts">
  import { onMount } from 'svelte';
  import SonaveebLink from './SonaveebLink.svelte';
  import { type Progress, type AnswerRow, LEARNED_STREAK, fetchProgress, fetchAnswers, formatDate, isLearned, accuracy } from './quiz';

  const HISTORY_LIMIT = 300;

  let rows: Progress[] = [];
  let history: AnswerRow[] = [];
  let loaded = false;
  let errorMessage = '';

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

    <table>
      <thead>
        <tr>
          <th>Word · Слово</th>
          <th>Correct · Правильно</th>
          <th>Wrong · Неверно</th>
          <th>Accuracy · Точность</th>
          <th>Streak · Подряд</th>
          <th>Last correct · Последний верный</th>
          <th>Status · Статус</th>
        </tr>
      </thead>
      <tbody>
        {#each rows as row (row.word)}
          <tr class:learned={isLearned(row)}>
            <td><SonaveebLink word={row.word} /></td>
            <td>{row.correct_count}</td>
            <td>{row.wrong_count}</td>
            <td>{accuracy(row) ?? '—'}%</td>
            <td>{row.streak}</td>
            <td>{formatDate(row.last_correct_at)}</td>
            <td>{isLearned(row) ? 'learned ✓ запомнил' : 'learning · учу'}</td>
          </tr>
        {/each}
      </tbody>
    </table>

    <h3>Viimased vastused · Latest answers · Последние ответы ({history.length})</h3>
    <table>
      <thead>
        <tr>
          <th>Aeg · Time · Время</th>
          <th>Word · Слово</th>
          <th>Typed · Написано</th>
          <th>Result · Результат</th>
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
  {/if}
</div>

<style>
  .progress {
    margin-top: 30px;
    overflow-x: auto;
    text-align: left;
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
</style>
