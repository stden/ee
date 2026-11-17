<script lang="ts">
  import QuizTrainer from './QuizTrainer.svelte';
  import Accuracy from './Accuracy.svelte';
  import { numberToEstonian } from './numbers';
  import { numberItems } from './sources';

  const reference = [...Array.from({ length: 21 }, (_, i) => i), 30, 40, 50, 60, 70, 80, 90, 100, 1000];
  const items = numberItems();
</script>

<div class="numbers">
  <h2>Arvud · Numbers · Числа</h2>

  <details>
    <summary>Sõnad · Words · Слова</summary>
    <ul class="reference">
      {#each reference as n}
        <li><strong>{n}</strong> — <span lang="et">{numberToEstonian(n)}</span> <Accuracy word={numberToEstonian(n)} /></li>
      {/each}
    </ul>
    <p class="note">21 = kakskümmend üks, 101 = sada üks, 200 = kakssada.</p>
  </details>

  <QuizTrainer title="Treening: arvud" {items} />
</div>

<style>
  .numbers {
    margin-top: 30px;
    text-align: left;
  }

  .reference {
    list-style: none;
    padding: 0;
    margin: 0.5em 0 0;
    columns: 2;
  }

  .reference li {
    margin-bottom: 0.3em;
  }

  .note {
    opacity: 0.8;
  }

  @media (max-width: 640px) {
    .numbers {
      margin-top: 16px;
    }

    .reference {
      columns: 1;
    }

    .reference li, .note {
      overflow-wrap: anywhere;
    }
  }
</style>
