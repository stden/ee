<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { createEstonianRecognition } from './estonianSpeech';
  import { dialogueLines, normalizeSentence, segments } from './readingDialogue';

  let position = $state(0);
  let answer = $state('');
  let result = $state<'correct' | 'wrong' | null>(null);
  let score = $state(0);
  let listening = $state(false);
  let speechAvailable = $state(false);
  let speechMessage = $state('');
  let current = $derived(dialogueLines[position]);
  let finished = $derived(position >= dialogueLines.length);
  let recognition: ReturnType<typeof createEstonianRecognition> = null;
  let speechSession = 0;
  let alive = true;

  function stopListening() {
    speechSession += 1;
    const activeRecognition = recognition;
    recognition = null;
    listening = false;
    activeRecognition?.abort();
  }

  function check(value = answer) {
    if (!current || result !== null || !normalizeSentence(value)) return;
    stopListening();
    answer = value;
    result = normalizeSentence(value) === normalizeSentence(current.et) ? 'correct' : 'wrong';
    if (result === 'correct') score += 1;
  }

  function next() {
    stopListening();
    position += 1;
    answer = '';
    result = null;
    speechMessage = '';
  }

  function restart() {
    stopListening();
    position = 0;
    score = 0;
    answer = '';
    result = null;
    speechMessage = '';
  }

  function startListening() {
    if (listening || result !== null || !current) return;
    stopListening();
    speechMessage = '';
    const session = speechSession;
    const expected = normalizeSentence(current.et);
    try {
      recognition = createEstonianRecognition({
        onResult(alternatives) {
          if (!alive || session !== speechSession) return;
          const heard = alternatives.find((value) => normalizeSentence(value) === expected) ?? alternatives[0] ?? '';
          if (!normalizeSentence(heard)) {
            speechMessage = 'Речь не распознана. Попробуйте ещё раз или напишите ответ.';
            stopListening();
            return;
          }
          check(heard);
        },
        onError(message) {
          if (!alive || session !== speechSession) return;
          speechMessage = message;
          stopListening();
        },
        onEnd() {
          if (!alive || session !== speechSession) return;
          recognition = null;
          listening = false;
          speechSession += 1;
          speechMessage = 'Речь не распознана. Попробуйте ещё раз или напишите ответ.';
        },
      });
      if (!recognition) {
        speechAvailable = false;
        return;
      }
      listening = true;
      recognition.start();
    } catch {
      stopListening();
      speechMessage = 'Не удалось включить микрофон. Попробуйте ещё раз или напишите ответ.';
    }
  }

  onMount(() => {
    speechAvailable = 'SpeechRecognition' in window || 'webkitSpeechRecognition' in window;
  });

  onDestroy(() => {
    alive = false;
    stopListening();
  });
</script>

<section class="reading" lang="ru">
  <h2>Lugemine · Чтение вслух</h2>

  {#if finished}
    <p class="done">Готово! Верно: {score} из {dialogueLines.length}</p>
    <button type="button" onclick={restart}>Сначала · заново</button>
  {:else}
    <p class="meta">Реплика {position + 1} / {dialogueLines.length} · Верно: {score}</p>

    <p class="line" lang="et">
      {#each segments(current) as part}
        {#if part.color}
          <mark class="mark-{part.color}">{part.text}</mark>
        {:else}
          {part.text}
        {/if}
      {/each}
    </p>

    <form
      onsubmit={(event) => {
        event.preventDefault();
        check();
      }}
    >
      <label class="answer">
        Прочитай и напиши · Прочитай вслух или напиши
        <input bind:value={answer} lang="et" autocomplete="off" autocapitalize="none" autocorrect="off" spellcheck={false} disabled={result !== null} />
      </label>

      <div class="actions">
        {#if result === null}
          <button type="button" onclick={startListening} disabled={listening || !speechAvailable}>
            {listening ? 'Слушаю...' : 'Говорить · микрофон'}
          </button>
          <button type="submit">Kontrolli</button>
        {:else}
          <button type="button" onclick={next}>Edasi · дальше</button>
        {/if}
      </div>
    </form>

    {#if !speechAvailable}
      <p class="note">Распознавание речи в этом браузере недоступно — напишите реплику.</p>
    {/if}
    {#if speechMessage}
      <p class="warn">{speechMessage}</p>
    {/if}
    {#if result === 'correct'}
      <p class="ok">Õige! · Верно!</p>
    {:else if result === 'wrong'}
      <p class="bad">Vale. Õige: <strong lang="et">{current.et}</strong></p>
    {/if}
  {/if}
</section>

<style>
  .reading {
    margin-top: 30px;
    text-align: left;
  }

  .meta {
    opacity: 0.85;
  }

  .line {
    font-size: 1.3em;
    line-height: 1.8;
    margin: 0.5em 0 1em;
  }

  .mark-yellow {
    background-color: #ffff00;
    color: #000;
    font-style: italic;
  }

  .mark-magenta {
    background-color: #ff00ff;
    color: #000;
    font-style: italic;
  }

  .mark-blue {
    background-color: #a4c8f0;
    color: #000;
  }

  .answer {
    display: flex;
    flex-direction: column;
    gap: 0.3em;
  }

  input {
    font: inherit;
    font-size: 1.1em;
    padding: 8px 12px;
    max-width: 30em;
    min-width: 0;
    width: 100%;
    box-sizing: border-box;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin: 0.8em 0;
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

  button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .ok {
    font-weight: 600;
    color: #1a9c4a;
  }

  .bad {
    font-weight: 600;
    color: #d32f2f;
  }

  .warn {
    color: #b26a00;
  }

  .note,
  .done {
    opacity: 0.85;
  }

  @media (max-width: 640px) {
    .reading {
      margin-top: 16px;
    }

    .line {
      font-size: 20px;
      line-height: 1.6;
      overflow-wrap: anywhere;
    }

    .answer {
      font-size: 16px;
    }

    .actions button {
      flex: 1 1 140px;
      min-width: 0;
      min-height: 44px;
      padding: 10px 12px;
    }
  }
</style>
