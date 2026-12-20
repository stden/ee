<script lang="ts">
  import { tick } from 'svelte';
  import { pronounCases, pronounRows } from './externalCasePronouns';

  const tasks = pronounRows.flatMap((row) => pronounCases.map((rule) => ({
    row,
    rule,
    forms: row.forms[rule.id],
  })));

  let position = $state(0);
  let typed = $state('');
  let results = $state<boolean[]>([]);
  let prompt: HTMLElement | undefined = $state();
  let nextButton: HTMLButtonElement | undefined = $state();

  const current = $derived(tasks[position]);
  const checked = $derived(position < results.length);
  const score = $derived(results.filter(Boolean).length);

  function normalize(value: string): string {
    return value.trim().replace(/\s+/g, ' ').normalize('NFC').toLocaleLowerCase('et');
  }

  function check(event: SubmitEvent) {
    event.preventDefault();
    const answer = normalize(typed);
    if (!current || checked || !answer) return;
    results.push(current.forms.some((form) => normalize(form) === answer));
    void tick().then(() => nextButton?.focus({ preventScroll: true }));
  }

  function clearAnswer() {
    typed = '';
    void tick().then(() => prompt?.focus({ preventScroll: true }));
  }

  function next() {
    position += 1;
    clearAnswer();
  }

  function restart() {
    position = 0;
    results = [];
    clearAnswer();
  }
</script>

<section class="pronoun-trainer" aria-labelledby="pronoun-title">
  <h2 id="pronoun-title">Asesõnade käänded · Падежи местоимений</h2>
  <p class="instructions">
    <span lang="et">Kirjuta küsimusele vastav asesõna vorm.</span>
    <span lang="ru">Впишите форму местоимения, которая отвечает на вопрос.</span>
  </p>

  <details class="reference">
    <summary>Asesõnade vormid · Формы местоимений</summary>
    <ul class="reference-list" role="list">
      {#each pronounRows as row (row.pronoun)}
        <li>
          <h3><span lang="et">{row.pronoun}</span> <small lang="en">{row.en}</small> <small lang="ru">{row.ru}</small></h3>
          <dl>
            {#each pronounCases as rule (rule.id)}
              <div><dt lang="et">{rule.question}</dt><dd lang="et">{row.forms[rule.id].join(' / ')}</dd></div>
            {/each}
          </dl>
        </li>
      {/each}
    </ul>
  </details>

  {#if current}
    <div class="progress-row">
      <span>{position + 1} / {tasks.length}</span>
      <progress value={results.length} max={tasks.length} aria-label="Asesõnade harjutuse edenemine"></progress>
      <span>Õigeid · Верно {score}</span>
    </div>

    <form class="task" onsubmit={check}>
      <h3 class="prompt" tabindex="-1" lang="et" bind:this={prompt}>
        {current.rule.question} <span aria-hidden="true">→</span> {current.row.pronoun}
      </h3>
      <p class="hint"><span lang="en">{current.rule.en}</span> · <span lang="ru">{current.rule.ru}</span></p>

      <label class="answer">
        Vastus · Ответ
        <input
          type="text"
          bind:value={typed}
          readonly={checked}
          autocomplete="off"
          autocapitalize="none"
          autocorrect="off"
          spellcheck={false}
          enterkeyhint="done"
          lang="et"
        />
      </label>

      <div role="status" class="feedback">
        {#if checked}
          <p class:correct={results[position]} class:incorrect={!results[position]}>
            <strong>{results[position] ? 'Õige! · Верно!' : 'Õige vastus · Правильный ответ'}</strong>
          </p>
          <p lang="et">{current.forms.join(' / ')}</p>
        {/if}
      </div>

      <div class="actions">
        {#if checked}
          <button class="primary" type="button" onclick={next} bind:this={nextButton}>
            {position + 1 === tasks.length ? 'Tulemus · Результат' : 'Edasi · Дальше'}
          </button>
        {:else}
          <button class="primary" type="submit" disabled={!typed.trim()}>Kontrolli · Проверить</button>
        {/if}
        <button type="button" onclick={restart}>Alusta uuesti · Начать заново</button>
      </div>
    </form>
  {:else}
    <div class="task">
      <h3 class="prompt" tabindex="-1" bind:this={prompt}>Tulemus · Результат {score} / {tasks.length}</h3>
      <button class="primary" type="button" onclick={restart}>Alusta uuesti · Начать заново</button>
    </div>
  {/if}
</section>

<style>
  .pronoun-trainer {
    --ink: #252321;
    --muted-ink: #5f5852;
    --cream: #fffaf4;
    --outline: #ded4c9;
    --rust: #a63615;
    margin: 1.6rem auto 0;
    text-align: left;
  }

  h2 { font-weight: 700; }
  .instructions { display: grid; gap: 2px; font-size: 0.9rem; color: var(--muted-ink); }
  .reference { margin: 0.65rem 0; border-bottom: 1px solid var(--outline); }
  summary { min-height: 44px; padding: 0.45rem 0; box-sizing: border-box; color: var(--rust); font-weight: 600; cursor: pointer; }
  .reference-list { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr)); gap: 0.55rem; margin: 0 0 0.75rem; padding: 0; list-style: none; }
  .reference-list li { min-width: 0; padding: 0.65rem; border: 1px solid var(--outline); border-radius: 8px; }
  .reference-list h3 { margin: 0; font-size: 1rem; }
  .reference-list small { color: var(--muted-ink); font-weight: 400; }
  dl { display: grid; gap: 0.2rem; margin: 0.5rem 0 0; font-size: 0.85rem; }
  dl div { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr); gap: 0.3rem; }
  dt { color: var(--muted-ink); }
  dd { margin: 0; font-weight: 600; overflow-wrap: anywhere; }

  .progress-row { display: flex; align-items: center; gap: 0.65rem; margin: 0.85rem 0 0.5rem; font-size: 0.8rem; color: var(--muted-ink); }
  progress { flex: 1; min-width: 0; height: 0.45rem; accent-color: var(--rust); }
  .task { padding: clamp(0.8rem, 4vw, 1.15rem); border: 1px solid var(--outline); border-radius: 12px; background: var(--cream); color: var(--ink); }
  .prompt { margin: 0 0 0.3rem; line-height: 1.35; overflow-wrap: anywhere; }
  .prompt span { color: var(--rust); }
  .hint { color: var(--muted-ink); font-size: 0.88rem; }
  .answer { display: grid; gap: 0.3rem; width: min(100%, 23rem); margin: 0.65rem 0; font-size: 0.88rem; }
  input { box-sizing: border-box; width: 100%; min-height: 44px; padding: 0.45rem 0.65rem; border: 1px solid var(--outline); border-radius: 8px; background: #fff; color: var(--ink); font: inherit; font-size: max(1rem, 16px); }
  .feedback { margin-bottom: 0.65rem; }
  .feedback:empty { margin-bottom: 0; }
  .correct { color: #20643d; }
  .incorrect { color: #9e2b20; }
  .actions { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  button { min-height: 44px; padding: 0.45rem 0.8rem; border: 1px solid var(--outline); border-radius: 8px; background: #fff; color: var(--ink); font: inherit; font-size: 0.88rem; cursor: pointer; }
  button:hover { border-color: var(--rust); }
  .primary { border-color: var(--rust); background: var(--rust); color: #fff; font-weight: 650; }
  .primary:hover { background: #85260c; }
  .primary:disabled { border-color: var(--outline); background: #eee7de; color: var(--muted-ink); cursor: default; }
  summary:focus-visible, input:focus-visible, button:focus-visible { outline: 3px solid var(--rust); outline-offset: 2px; }

  @media (max-width: 420px) {
    .actions button { flex: 1 1 100%; }
  }
</style>
