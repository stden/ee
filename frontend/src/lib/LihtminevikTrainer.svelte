<script lang="ts">
  import { lihtminevikVerbs } from './lihtminevikForms';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import {
    answerKeys,
    countCorrect,
    emptyAnswers,
    expectedAnswers,
    isCorrect,
    pickOtherIndex,
    type AnswerKey,
    type Answers,
    type Person,
  } from './lihtminevik';

  // Порядок как на листе: слева ma, sa, ta; справа me, te, nad.
  const grid: Person[] = ['ma', 'me', 'sa', 'te', 'ta', 'nad'];

  let index = Math.floor(Math.random() * lihtminevikVerbs.length);
  let answers: Answers = emptyAnswers();
  let checked = false;

  $: verb = lihtminevikVerbs[index];
  $: expected = expectedAnswers(verb);
  $: score = countCorrect(expected, answers);
  $: states = Object.fromEntries(
    answerKeys.map((key) => [key, !checked ? '' : isCorrect(expected[key], answers[key]) ? 'ok' : 'bad']),
  ) as Record<AnswerKey, string>;

  function selectVerb(event: Event) {
    index = (event.currentTarget as HTMLSelectElement).selectedIndex;
    changeVerb();
  }

  function changeVerb() {
    answers = emptyAnswers();
    checked = false;
  }

  function nextVerb() {
    index = pickOtherIndex(lihtminevikVerbs.length, index);
    changeVerb();
  }
</script>

<section class="lihtminevik">
  <h3>Lihtminevik · простое прошедшее время</h3>
  <p class="hint">Sisesta vormid ja kontrolli. · Введите формы и проверьте. «ei» уже написано.</p>

  <div class="toolbar">
    <VocabularyPicture word={verb.ma} size={56} />
    <label>
      Verb · глагол
      <select onchange={selectVerb}>
        {#each lihtminevikVerbs as item, i (item.ma)}
          <option selected={i === index}>{item.ma}</option>
        {/each}
      </select>
    </label>
    <button type="button" onclick={nextVerb}>Järgmine verb · следующий глагол</button>
  </div>

  <div class="sheet">
    <div class="grid">
      {#each grid as person (person)}
        <div class="cell">
          <span class="person">{person}</span>
          <input
            bind:value={answers[person]}
            class={states[person]}
            lang="et"
            autocomplete="off"
            autocapitalize="none"
            autocorrect="off"
            spellcheck={false}
            aria-label="{person}: {verb.ma}, lihtminevik"
          />
          {#if checked && states[person] === 'bad'}
            <span class="answer" lang="et">{expected[person]}</span>
          {/if}
        </div>
      {/each}
    </div>

    <div class="cell negative">
      <span class="person">ei</span>
      <input
        bind:value={answers.negative}
        class={states.negative}
        lang="et"
        autocomplete="off"
        autocapitalize="none"
        autocorrect="off"
        spellcheck={false}
        aria-label="ei, eitus: {verb.ma}"
      />
      {#if checked && states.negative === 'bad'}
        <span class="answer" lang="et">{expected.negative}</span>
      {/if}
    </div>
  </div>

  <div class="actions">
    <button type="button" onclick={() => (checked = true)}>Kontrolli · проверить</button>
    {#if checked}
      <span class="score">Õiged · верно: {score} / {answerKeys.length}</span>
    {/if}
  </div>
</section>

<style>
  .lihtminevik {
    margin-top: 30px;
    text-align: left;
  }

  .toolbar,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8em;
    align-items: center;
    margin: 0.8em 0;
  }

  select {
    font: inherit;
    margin-left: 0.4em;
  }

  .sheet {
    display: grid;
    gap: 1em;
    max-width: 40em;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.6em 1em;
  }

  .cell {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.4em;
    padding: 0.4em 0.6em;
    border: 1px solid #777;
    border-radius: 6px;
  }

  .negative {
    justify-self: start;
  }

  .person {
    min-width: 2.5em;
    opacity: 0.8;
  }

  input {
    box-sizing: border-box;
    min-width: 0;
    max-width: 100%;
    font: inherit;
    width: 10em;
    padding: 2px 6px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  .ok {
    border-color: #1a9c4a;
    color: #1a9c4a;
    font-weight: 700;
  }

  .bad {
    border-color: #b26a00;
    color: #b26a00;
  }

  .answer {
    font-size: 0.9em;
    color: #1a9c4a;
  }

  .score {
    font-weight: 700;
  }

  .hint {
    opacity: 0.85;
  }

  button {
    font: inherit;
    padding: 0.3em 0.8em;
    border-radius: 6px;
  }

  @media (max-width: 480px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }

    .negative {
      justify-self: stretch;
    }

    .cell input {
      flex: 1;
      width: auto;
    }

    .answer {
      flex-basis: 100%;
      overflow-wrap: anywhere;
    }
  }
</style>
