<script lang="ts">
  import { lihtminevikVerbs } from './lihtminevikForms';
  import { verbForms } from './verbForms';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';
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
  const LEVELS = ['', 'A1', 'A2', 'B1'] as const;
  const verbMeta = Object.fromEntries(verbForms.map((item) => [item.ma, item]));

  let levelFilter = '';
  let query = '';
  let selectedMa = lihtminevikVerbs[Math.floor(Math.random() * lihtminevikVerbs.length)].ma;
  let answers: Answers = emptyAnswers();
  let checked = false;

  $: trimmedQuery = query.trim().toLowerCase();
  $: filtered = lihtminevikVerbs.filter((item) => {
    const info = verbMeta[item.ma];
    if (levelFilter && info.level !== levelFilter) return false;
    if (!trimmedQuery) return true;
    const haystack = `${item.ma} ${info.en} ${info.ru} ${info.tr}`.toLowerCase();
    return trimmedQuery.split(/\s+/).every((part) => haystack.includes(part));
  });
  $: if (filtered.length > 0 && !filtered.some((item) => item.ma === selectedMa)) {
    selectedMa = filtered[0].ma;
    changeVerb();
  }
  $: verb = filtered.find((item) => item.ma === selectedMa) ?? lihtminevikVerbs[0];
  $: info = verbMeta[verb.ma];
  $: expected = expectedAnswers(verb);
  $: score = countCorrect(expected, answers);
  $: states = Object.fromEntries(
    answerKeys.map((key) => [key, !checked ? '' : isCorrect(expected[key], answers[key]) ? 'ok' : 'bad']),
  ) as Record<AnswerKey, string>;

  function selectVerb(event: Event) {
    selectedMa = filtered[(event.currentTarget as HTMLSelectElement).selectedIndex].ma;
    changeVerb();
  }

  function setLevel(next: string) {
    levelFilter = next;
  }

  function changeVerb() {
    answers = emptyAnswers();
    checked = false;
  }

  function nextVerb() {
    const currentIndex = filtered.findIndex((item) => item.ma === verb.ma);
    selectedMa = filtered[pickOtherIndex(filtered.length, currentIndex)].ma;
    changeVerb();
  }
</script>

<section class="lihtminevik">
  <h3>Lihtminevik · простое прошедшее время</h3>
  <p class="hint">Sisesta vormid ja kontrolli. · Введите формы и проверьте. «ei» уже написано.</p>

  <div class="filters">
    <input
      type="search"
      bind:value={query}
      placeholder="Otsi verbi või tõlget · Поиск глагола…"
      aria-label="Otsi verbi · Поиск глагола"
    />
    <div class="levels" role="group" aria-label="Tase · Уровень">
      {#each LEVELS as lvl (lvl)}
        <button type="button" aria-pressed={levelFilter === lvl} onclick={() => setLevel(lvl)}>
          {lvl === '' ? 'Kõik' : lvl}
        </button>
      {/each}
    </div>
  </div>

  {#if filtered.length === 0}
    <p class="empty">Ühtegi sobivat verbi ei leitud.</p>
  {:else}
    <div class="toolbar">
      <VocabularyPicture word={verb.ma} hint={translationText(info.en, info.ru, info.tr)} size={56} />
      <label>
        Verb · глагол ({filtered.length})
        <select onchange={selectVerb}>
          {#each filtered as item (item.ma)}
            <option value={item.ma} selected={item.ma === verb.ma}>{item.ma}</option>
          {/each}
        </select>
      </label>
      <button type="button" onclick={nextVerb}>Järgmine verb · следующий глагол</button>
    </div>

    <p class="meaning">
      <span class="level">{info.level}</span>
      <DictionaryTranslations en={info.en} ru={info.ru} tr={info.tr} />
    </p>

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
  {/if}
</section>

<style>
  .lihtminevik {
    margin-top: 30px;
    text-align: left;
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin: 0.8em 0;
  }

  .filters input[type='search'] {
    flex: 1 1 200px;
    min-width: 0;
    min-height: 44px;
    padding: 6px 10px;
    font: inherit;
    font-size: 16px;
    border: 1px solid #777;
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
  }

  .levels {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .levels button {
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

  .levels button[aria-pressed='true'] {
    background: #b5340b;
    border-color: #b5340b;
    color: #fff;
  }

  .meaning {
    margin: 0 0 0.8em;
    opacity: 0.9;
  }

  .level {
    display: inline-block;
    padding: 1px 6px;
    margin-right: 6px;
    border: 1px solid #777;
    border-radius: 4px;
    font-size: 0.85em;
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
