<script lang="ts">
  import QuizTrainer from './QuizTrainer.svelte';
  import { allTenses, verbForms, verbQuizItems, type Tense } from './verbForms';

  const LEVELS = ['', 'A1', 'A2', 'B1'] as const;

  export let tenses: Tense[] = allTenses;
  export let title = 'Treening';

  let levelFilter = '';

  $: filtered = levelFilter ? verbForms.filter((verb) => verb.level === levelFilter) : verbForms;
  $: items = verbQuizItems(tenses, filtered);
  $: levelCounts = Object.fromEntries(
    LEVELS.map((lvl) => [lvl, lvl === '' ? verbForms.length : verbForms.filter((verb) => verb.level === lvl).length]),
  );
</script>

<div class="verb-trainer-levels" role="group" aria-label="Tase · Уровень">
  {#each LEVELS as lvl (lvl)}
    <button type="button" aria-pressed={levelFilter === lvl} onclick={() => (levelFilter = lvl)}>
      {lvl === '' ? 'Kõik' : lvl} ({levelCounts[lvl]})
    </button>
  {/each}
</div>

<QuizTrainer {title} {items} />

<style>
  .verb-trainer-levels {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 6px;
    margin-top: 16px;
  }

  .verb-trainer-levels button {
    min-height: 44px;
    padding: 6px 12px;
    font: inherit;
    font-size: 16px;
    border: 1px solid #777;
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    cursor: pointer;
  }

  .verb-trainer-levels button[aria-pressed='true'] {
    background: #b5340b;
    border-color: #b5340b;
    color: #fff;
  }
</style>
