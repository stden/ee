<script lang="ts">
  import LetterButtons from './LetterButtons.svelte';
  import { pastSentences, templateParts } from './pastSentences';
  import { normalize, recordAnswer } from './quiz';

  let answers: string[][] = pastSentences.map((sentence) => sentence.blanks.map(() => ''));
  let checked = false;
  let saveError = '';
  let activeInput: HTMLInputElement | null = null;

  function rememberInput(event: FocusEvent) {
    if (event.target instanceof HTMLInputElement) activeInput = event.target;
  }

  const total = pastSentences.reduce((sum, sentence) => sum + sentence.blanks.length, 0);

  $: correctCount = checked
    ? pastSentences.reduce((sum, sentence, s) => sum + sentence.blanks.filter((_, b) => isCorrect(s, b)).length, 0)
    : 0;

  function isCorrect(s: number, b: number): boolean {
    return normalize(answers[s][b]) === normalize(pastSentences[s].blanks[b].answer);
  }

  async function check() {
    checked = true;
    for (const [s, sentence] of pastSentences.entries()) {
      for (const [b, blank] of sentence.blanks.entries()) {
        try {
          await recordAnswer(blank.answer, isCorrect(s, b), answers[s][b]);
        } catch (error: any) {
          saveError = `Progress not saved · прогресс не сохранён: ${error.message}`;
        }
      }
    }
  }

  function reset() {
    answers = pastSentences.map((sentence) => sentence.blanks.map(() => ''));
    checked = false;
  }
</script>

<div class="sentences">
  <h2>Laused: minevik · Sentences · Предложения</h2>
  <p class="hint">Type the Estonian form instead of the hint · Впиши эстонскую форму вместо подсказки.</p>

  {#if saveError}
    <p class="warn">{saveError}</p>
  {/if}

  <ol onfocusin={rememberInput}>
    {#each pastSentences as sentence, s}
      <li>
        {#each templateParts(sentence.template) as part}
          {#if part.blank === undefined}
            {part.text}
          {:else}
            <input
              bind:value={answers[s][part.blank]}
              disabled={checked}
              placeholder="{sentence.blanks[part.blank].en} · {sentence.blanks[part.blank].ru}"
              autocomplete="off"
              autocapitalize="none"
              autocorrect="off"
              spellcheck={false}
              lang="et"
              class:right={checked && isCorrect(s, part.blank)}
              class:wrong={checked && !isCorrect(s, part.blank)}
            />
          {/if}
        {/each}
        {#if checked}
          <div class="answer" lang="et">{sentence.estonian}</div>
        {/if}
      </li>
    {/each}
  </ol>

  {#if !checked}
    <LetterButtons target={activeInput} />
  {/if}

  <div class="actions">
    {#if checked}
      <p>Õigeid: {correctCount} / {total}</p>
      <button type="button" onclick={reset}>Uuesti</button>
    {:else}
      <button type="button" onclick={check}>Kontrolli</button>
    {/if}
  </div>
</div>

<style>
  .sentences {
    margin-top: 30px;
    text-align: left;
  }

  .hint,
  .warn {
    opacity: 0.85;
  }

  .warn {
    color: #b26a00;
  }

  ol {
    padding-left: 1.5em;
  }

  li {
    margin-bottom: 0.9em;
    font-size: 1.1em;
    line-height: 1.8;
  }

  input {
    box-sizing: border-box;
    max-width: 100%;
    font: inherit;
    padding: 4px 8px;
    width: 11em;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    vertical-align: middle;
  }

  input.right {
    background-color: rgba(46, 204, 113, 0.35);
  }

  input.wrong {
    background-color: rgba(255, 107, 107, 0.35);
  }

  .answer {
    font-weight: 600;
    color: #1a9c4a;
  }

  .actions {
    margin-top: 1em;
    display: flex;
    gap: 0.8em;
    align-items: center;
    flex-wrap: wrap;
  }

  button {
    font: inherit;
    padding: 8px 16px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }
</style>
