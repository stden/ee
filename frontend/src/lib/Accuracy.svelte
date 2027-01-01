<script lang="ts">
  import { onMount } from 'svelte';
  import { progressStore, loadProgress, accuracy, normalize } from './quiz';

  // Процент верных ответов по слову; ничего не показывает, если слово ещё не спрашивали.
  export let word: string;

  $: percent = accuracy($progressStore.get(normalize(word)));

  onMount(() => {
    loadProgress().catch(() => undefined);
  });
</script>

{#if percent !== null}
  <span
    class="accuracy"
    class:good={percent >= 80}
    class:mid={percent >= 50 && percent < 80}
    class:bad={percent < 50}
    title="Correct answers · Верных ответов"
  >{percent}%</span>
{/if}

<style>
  .accuracy {
    display: inline-block;
    font-size: 0.8em;
    font-weight: 600;
    padding: 1px 7px;
    border-radius: 999px;
    margin-left: 4px;
    background: #eee;
    color: #222;
    vertical-align: middle;
  }

  .good {
    background: #c8f7c5;
  }

  .mid {
    background: #ffe9a8;
  }

  .bad {
    background: #ffd0d0;
  }
</style>
