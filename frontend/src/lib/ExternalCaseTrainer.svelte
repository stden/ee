<script lang="ts">
  import { tick } from 'svelte';
  import PronounSentenceTrainer from './PronounSentenceTrainer.svelte';
  import ExternalCasePronounTrainer from './ExternalCasePronounTrainer.svelte';
  import { externalCaseQuestions, type ExternalCaseEnding, type ExternalCaseQuestion } from './externalCaseQuestions';
  import { wordPicturesPath } from './wordPicturesPath';

  const endings: ExternalCaseEnding[] = ['le', 'l', 'lt'];

  let mode = $state<'sentences' | 'pronouns' | 'pronoun-sentences'>('sentences');
  let queue = $state<ExternalCaseQuestion[]>(externalCaseQuestions);
  let position = $state(0);
  let chosen = $state<ExternalCaseEnding[]>([]);
  let results = $state<boolean[]>([]);
  let showTranslation = $state(false);
  let stepHeading: HTMLElement | undefined = $state();
  let nextButton: HTMLButtonElement | undefined = $state();

  const current = $derived(queue[position]);
  const checked = $derived(position < results.length);
  const ready = $derived(current.answers.every((_, gap) => Boolean(chosen[gap])));
  const score = $derived(results.filter(Boolean).length);
  const missed = $derived(queue.filter((_, index) => results[index] === false));

  function complete(item: ExternalCaseQuestion): string {
    return item.parts.map((part, gap) => part + (item.answers[gap] ?? '')).join('');
  }

  function gapText(gap: number): string {
    return chosen[gap] ?? '…';
  }

  function check(event: SubmitEvent) {
    event.preventDefault();
    if (!ready || checked) return;
    results.push(current.answers.every((answer, gap) => answer === chosen[gap]));
    void tick().then(() => nextButton?.focus({ preventScroll: true }));
  }

  function resetStep() {
    chosen = [];
    showTranslation = false;
    void tick().then(() => stepHeading?.focus({ preventScroll: true }));
  }

  function next() {
    position += 1;
    resetStep();
  }

  function restart(questions: ExternalCaseQuestion[]) {
    queue = questions;
    position = 0;
    results = [];
    resetStep();
  }
</script>

<section class="case-trainer" aria-labelledby="external-case-title">
  <h2 id="external-case-title" lang="et">Kas -le, -l või -lt?</h2>
  <div class="modes" role="group" aria-label="Harjutus · Упражнение">
    <button type="button" aria-pressed={mode === 'sentences'} onclick={() => (mode = 'sentences')}>Laused · Предложения</button>
    <button type="button" aria-pressed={mode === 'pronouns'} onclick={() => (mode = 'pronouns')}>Asesõnad · Местоимения</button>
    <button type="button" aria-pressed={mode === 'pronoun-sentences'} onclick={() => (mode = 'pronoun-sentences')}>SINA / SEE · Laused</button>
  </div>
  {#if mode === 'pronoun-sentences'}
    <PronounSentenceTrainer />
  {:else if mode === 'pronouns'}
    <ExternalCasePronounTrainer />
  {:else}
    <p class="instructions">
      <span lang="et">Vali igale lüngale õige lõpp.</span>
      <span lang="ru">Выберите окончание для каждого пропуска.</span>
    </p>

    <details class="memory">
      <summary>Meelespea · Подсказка</summary>
      <dl>
        <div><dt>-le</dt><dd><strong lang="et">Kellele?</strong> <span lang="ru">Кому?</span></dd></div>
        <div><dt>-l</dt><dd><strong lang="et">Kellel?</strong> <span lang="ru">У кого?</span></dd></div>
        <div><dt>-lt</dt><dd><strong lang="et">Kellelt?</strong> <span lang="ru">От кого?</span></dd></div>
      </dl>
    </details>

    {#if current}
      <div class="progress-row">
        <span>{position + 1} / {queue.length}</span>
        <progress value={results.length} max={queue.length} aria-label="Harjutuse edenemine"></progress>
        <span>Õigeid · Верно {score}</span>
      </div>

      <form class="task" onsubmit={check}>
        <div class="prompt">
          <h3 class="sentence" lang="et" tabindex="-1" bind:this={stepHeading}>
            {#each current.parts as part, gap}{part}{#if gap < current.answers.length}<span
              class="ending"
              class:chosen={chosen[gap]}
              class:correct={checked && chosen[gap] === current.answers[gap]}
              class:incorrect={checked && chosen[gap] !== current.answers[gap]}
            >{gapText(gap)}</span>{/if}{/each}
          </h3>
          <img src={wordPicturesPath + current.picture + '.webp'} alt="" width="72" height="72" decoding="async" />
        </div>

        {#if showTranslation || checked || current.ambiguous}
          <div class="translation">
            <p lang="en">{current.en}</p>
            <p lang="ru">{current.ru}</p>
          </div>
        {:else}
          <button class="translation-button" type="button" onclick={() => (showTranslation = true)}>
            Tõlge · Перевод
          </button>
        {/if}

        <div class="gaps">
          {#each current.answers as answer, gap}
            <fieldset disabled={checked}>
              <legend><span lang="et">Lõpp</span> <strong>{current.parts[gap].trim().split(/\s+/).at(-1)}…</strong></legend>
              <div class="choices">
                {#each endings as ending (ending)}
                  <label
                    class:correct={checked && answer === ending}
                    class:incorrect={checked && chosen[gap] === ending && answer !== ending}
                  >
                    <input
                      type="radio"
                      name={`ending-${current.id}-${gap}`}
                      value={ending}
                      checked={chosen[gap] === ending}
                      onchange={() => (chosen[gap] = ending)}
                    />
                    <span>-{ending}</span>
                  </label>
                {/each}
              </div>
            </fieldset>
          {/each}
        </div>

        <div role="status" class="feedback">
          {#if checked}
            {#if results[position]}
              <p class="correct"><strong>Õige! · Верно!</strong></p>
            {:else}
              <p><strong class="incorrect">Õige vastus · Правильный ответ</strong></p>
              <p lang="et">{complete(current)}</p>
            {/if}
          {/if}
        </div>

        {#if checked}
          <button class="primary" type="button" onclick={next} bind:this={nextButton}>
            {position + 1 === queue.length ? 'Tulemus · Результат' : 'Edasi · Дальше'}
          </button>
        {:else}
          <button class="primary" type="submit" disabled={!ready}>Kontrolli · Проверить</button>
        {/if}
      </form>
    {:else}
      <div class="task results">
        <h3 tabindex="-1" bind:this={stepHeading}>Tulemus · Результат {score} / {queue.length}</h3>
        {#if missed.length}
          <p>Korda neid lauseid · Повторите эти предложения</p>
          <ol lang="et">
            {#each missed as item (item.id)}
              <li>{complete(item)}</li>
            {/each}
          </ol>
          <button class="primary" type="button" onclick={() => restart(missed)}>Korda vigu · Повторить ошибки</button>
        {/if}
        <button type="button" onclick={() => restart(externalCaseQuestions)}>Alusta uuesti · Начать заново</button>
      </div>
    {/if}
  {/if}
</section>

<style>
  .case-trainer {
    --ink: #252321;
    --muted-ink: #5f5852;
    --cream: #fffaf4;
    --outline: #ded4c9;
    --rust: #a63615;
    --green: #20643d;
    --red: #9e2b20;
    max-width: 40rem;
    margin: 1.6rem auto 0;
    text-align: left;
  }

  h2 { font-weight: 700; }
  .modes { display: flex; flex-wrap: wrap; gap: 0.4rem; margin: 0.65rem 0 0.9rem; }
  .modes button[aria-pressed='true'] { border-color: var(--rust); background: #fcebdd; color: var(--rust); font-weight: 650; }
  .instructions { display: grid; gap: 2px; font-size: 0.9rem; color: var(--muted-ink); }
  .memory { margin: 0.65rem 0; border-bottom: 1px solid var(--outline); }
  summary { cursor: pointer; padding: 0.45rem 0; color: var(--rust); font-weight: 600; }
  dl { margin: 0.25rem 0 0.75rem; font-size: 0.9rem; }
  dl div { display: flex; align-items: baseline; gap: 0.6rem; margin-top: 0.25rem; }
  dt { width: 2rem; font-weight: 700; }
  dd { margin: 0; }
  dd span { color: var(--muted-ink); margin-left: 0.25rem; }

  .progress-row {
    display: flex;
    align-items: center;
    gap: 0.65rem;
    margin: 0.85rem 0 0.5rem;
    font-size: 0.8rem;
    font-variant-numeric: tabular-nums;
    color: var(--muted-ink);
  }

  progress { flex: 1; min-width: 0; height: 0.45rem; accent-color: var(--rust); }
  .task { padding: clamp(0.8rem, 4vw, 1.15rem); border: 1px solid var(--outline); border-radius: 12px; background: var(--cream); color: var(--ink); }
  .prompt { display: flex; align-items: center; justify-content: space-between; gap: 0.65rem; }
  .sentence { margin: 0; font-size: 1.3rem; line-height: 1.45; overflow-wrap: anywhere; }
  .prompt img { flex: 0 0 auto; width: 4rem; height: 4rem; object-fit: contain; }
  .ending { color: var(--rust); border-bottom: 2px dotted currentColor; }
  .ending.chosen { border-bottom-style: solid; }
  .correct { color: var(--green); }
  .incorrect { color: var(--red); }
  .translation { margin: 0.5rem 0; font-size: 0.88rem; color: var(--muted-ink); }
  .translation p + p { margin-top: 0.15rem; }
  .gaps { display: grid; gap: 0.65rem; margin: 0.6rem 0 0.85rem; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; }
  legend { margin-bottom: 0.3rem; padding: 0; font-size: 0.83rem; color: var(--muted-ink); }
  legend strong { color: var(--ink); }
  .choices { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 0.4rem; }
  .choices label { position: relative; font-weight: 700; cursor: pointer; }
  .choices label input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; cursor: inherit; }
  .choices label span {
    display: grid;
    place-items: center;
    min-height: 44px;
    border: 1px solid var(--outline);
    border-radius: 8px;
    background: #fff;
  }

  .choices label:hover:has(input:not(:disabled)) span,
  .choices input:checked + span { border-color: var(--rust); background: #fcebdd; color: var(--rust); }
  .choices input:focus-visible + span { outline: 3px solid var(--rust); outline-offset: 2px; }
  .choices label.correct span { border-color: var(--green); background: #e4f4e9; color: var(--green); }
  .choices label.incorrect span { border-color: var(--red); background: #fce5e1; color: var(--red); }
  fieldset:disabled label { cursor: default; }

  button {
    min-height: 44px;
    padding: 0.45rem 0.8rem;
    border: 1px solid var(--outline);
    border-radius: 8px;
    background: #fff;
    color: var(--ink);
    font: inherit;
    font-size: 0.88rem;
    cursor: pointer;
  }

  button:hover { border-color: var(--rust); }
  .translation-button { padding-inline: 0; background: transparent; border-color: transparent; color: var(--rust); text-decoration: underline; text-underline-offset: 3px; }
  .primary { border-color: var(--rust); background: var(--rust); color: #fff; font-weight: 650; }
  .primary:hover { background: #85260c; }
  .primary:disabled { border-color: var(--outline); background: #eee7de; color: var(--muted-ink); cursor: default; }
  .feedback { margin-bottom: 0.7rem; font-size: 0.9rem; }
  .feedback:empty { margin-bottom: 0; }
  .results h3 { margin: 0 0 0.5rem; }
  .results li + li { margin-top: 0.4rem; }
  .results button { margin: 0.25rem 0.35rem 0 0; }

  @media (max-width: 420px) {
    .modes { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .modes button { padding-inline: 0.4rem; }
    .prompt img { width: 3.2rem; height: 3.2rem; }
    .sentence { font-size: 1.14rem; }
    .task > .primary { width: 100%; }
  }
</style>
