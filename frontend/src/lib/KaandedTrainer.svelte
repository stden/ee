<script lang="ts">
  import { acceptedAnswers, blankParts, caseHints, completeSentence, kaandedItems, memoryRules } from './kaanded';
  import { isCorrect, pickOtherIndex } from './lihtminevik';

  // «all» — все пункты по порядку, каждый один раз; «random» — случайный пункт.
  let mode: 'all' | 'random' = 'all';
  let position = 0;
  let index = 0;
  let typed = '';
  let checked = false;
  let answered = 0;
  let correct = 0;
  let mistakes: number[] = [];
  let finished = false;
  let showAll = false;

  $: item = kaandedItems[index];
  $: [before, after] = blankParts(item);
  $: ok = checked && acceptedAnswers(item).some((answer) => isCorrect(answer, typed));
  $: isLast = mode === 'all' && position === kaandedItems.length - 1;

  function isRight(): boolean {
    return acceptedAnswers(item).some((answer) => isCorrect(answer, typed));
  }

  function check() {
    checked = true;
    answered += 1;
    if (isRight()) correct += 1;
    else mistakes = [...mistakes, index];
  }

  function nextItem() {
    typed = '';
    checked = false;
    if (mode === 'random') {
      index = pickOtherIndex(kaandedItems.length, index);
      return;
    }
    if (isLast) {
      finished = true;
      return;
    }
    position += 1;
    index = position;
  }

  function restart() {
    position = 0;
    index = 0;
    typed = '';
    checked = false;
    answered = 0;
    correct = 0;
    mistakes = [];
    finished = false;
  }

  function setMode(next: 'all' | 'random') {
    mode = next;
    restart();
  }
</script>

<section class="kaanded">
  <h3>Käänded: omadussõna + nimisõna · падежи прилагательного и существительного</h3>
  <p class="hint">Kirjuta sulgudes oleva sõnapaari vorm lausesse. · Впишите форму пары слов из скобок.</p>

  <details class="memory">
    <summary>Как запомнить · kuidas meelde jätta</summary>
    <ul>
      {#each memoryRules as rule}
        <li>
          <strong lang="et">{rule.ending}</strong> — {rule.question}, {rule.meaning}:
          <span lang="et">{rule.example}</span>
        </li>
      {/each}
    </ul>
    <p>Сначала определи вопрос, потом окончание: окончание однозначно выбирается по вопросу из списка выше.</p>
  </details>

  <div class="modes">
    <button type="button" class:active={mode === 'all'} aria-pressed={mode === 'all'} onclick={() => setMode('all')}>
      По порядку · все слова
    </button>
    <button type="button" class:active={mode === 'random'} aria-pressed={mode === 'random'} onclick={() => setMode('random')}>
      Случайно · случайный пункт
    </button>
  </div>

  {#if finished}
    <div class="task">
      <p class="result">Готово · итог: {correct} / {answered}</p>
      {#if mistakes.length}
        <p class="ru">Ошибки · ошибки, разберите их:</p>
        <ol class="all">
          {#each mistakes as i}
            <li><span lang="et">{completeSentence(kaandedItems[i])}</span> <span class="ru">{kaandedItems[i].ru}</span></li>
          {/each}
        </ol>
      {:else}
        <p class="result ok-text">Все верно! · все правильно</p>
      {/if}
      <button type="button" onclick={restart}>Начать заново · начать сначала</button>
    </div>
  {:else}
    {#if mode === 'all'}
      <p class="progress">Пункт {position + 1} из {kaandedItems.length}</p>
    {/if}

    <div class="task">
      <p class="base" lang="et">{item.base} <span class="case">({caseHints[item.case]})</span></p>
      <p class="sentence" lang="et">
        {before}<input
          bind:value={typed}
          lang="et"
          autocomplete="off"
          autocapitalize="none"
          autocorrect="off"
          spellcheck={false}
          aria-label="vastus: {item.base}"
          class:ok
          class:bad={checked && !ok}
        />{after}
      </p>

      <div class="actions">
        <button type="button" onclick={check} disabled={checked}>Kontrolli · проверить</button>
        <button type="button" onclick={nextItem}>
          {isLast ? 'Lõpeta · итог' : 'Järgmine · следующий'}
        </button>
      </div>

      {#if checked}
        {#if ok}
          <p class="result ok-text">Õige! · верно</p>
        {:else}
          <p class="result bad-text">Vastus: <strong lang="et">{item.answer}</strong> · ответ</p>
        {/if}
        <p class="ru">{item.ru}</p>
      {/if}
    </div>
  {/if}

  <p class="score">Õiged · верно: {correct} / {answered}</p>

  <button type="button" onclick={() => (showAll = !showAll)} aria-expanded={showAll}>
    {showAll ? 'Peida lauseid · скрыть' : 'Kõik lauseid · все предложения'}
  </button>

  {#if showAll}
    <ol class="all">
      {#each kaandedItems as entry}
        <li>
          <span lang="et">{completeSentence(entry)}</span>
          <span class="case">({caseHints[entry.case]})</span>
          <span class="ru">{entry.ru}</span>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .kaanded {
    margin-top: 30px;
    text-align: left;
  }

  .task {
    margin: 0.8em 0;
    padding: 12px 14px;
    border: 1px solid #777;
    border-radius: 6px;
    max-width: 44em;
  }

  .base {
    font-weight: 700;
    margin: 0 0 0.5em;
  }

  .case {
    font-weight: 400;
    opacity: 0.8;
  }

  .sentence {
    font-size: 1.15em;
    line-height: 1.8;
    overflow-wrap: anywhere;
  }

  input {
    box-sizing: border-box;
    max-width: calc(100% - 0.4em);
    font: inherit;
    width: 12em;
    padding: 2px 6px;
    margin: 0 0.2em;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    vertical-align: middle;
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

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6em;
    margin: 0.6em 0;
  }

  .modes {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5em;
    margin: 0.6em 0;
  }

  .modes button.active {
    font-weight: 700;
    border-color: #1a9c4a;
  }

  .progress {
    font-weight: 700;
    margin: 0.4em 0;
  }

  button {
    font: inherit;
    padding: 0.3em 0.8em;
    border-radius: 6px;
  }

  .result {
    margin: 0.4em 0 0.2em;
    font-weight: 700;
  }

  .ok-text {
    color: #1a9c4a;
  }

  .bad-text {
    color: #b26a00;
  }

  .ru {
    margin: 0;
    opacity: 0.85;
  }

  .memory {
    margin: 0.6em 0 1em;
    padding: 10px 14px;
    border-left: 4px solid #1a9c4a;
    max-width: 44em;
  }

  .memory summary {
    min-height: 44px;
    align-content: center;
    font-weight: 700;
    cursor: pointer;
  }

  .memory summary:focus-visible {
    outline: 2px solid #1a9c4a;
    outline-offset: 4px;
    border-radius: 3px;
  }

  .memory[open] summary {
    margin-bottom: 0.6em;
  }

  .memory ul {
    margin: 0 0 0.4em;
    padding-left: 1.2em;
  }

  .score {
    font-weight: 700;
  }

  .all {
    padding-left: 1.5em;
    line-height: 1.8;
  }
</style>
