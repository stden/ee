<script lang="ts">
  import { onMount, onDestroy, tick } from 'svelte';
  import WordPicture from './WordPicture.svelte';
  import LetterButtons from './LetterButtons.svelte';
  import { normalizeEstonianAnswer, type WordCard } from './wordCards';
  import { createEstonianRecognition } from './estonianSpeech';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations';

  type PracticePrompt = { card: WordCard; expected: string; form: 'Ainsus' | 'Mitmus' | null };

  let { words, mode }: { words: WordCard[]; mode: 'write' | 'speak' } = $props();
  let queue = $state<PracticePrompt[]>([]);
  let position = $state(0);
  let answer = $state('');
  let result = $state<'correct' | 'wrong' | null>(null);
  let score = $state(0);
  let listening = $state(false);
  let speechAvailable = $state(false);
  let speechMessage = $state('');
  let transcript = $state('');
  let current = $derived(queue[position]);
  let answerInput = $state<HTMLInputElement>();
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

  function restart() {
    stopListening();
    const shuffled = words.flatMap<PracticePrompt>((card) => {
      const singular: PracticePrompt = { card, expected: card.word, form: card.plural ? 'Ainsus' : null };
      return card.plural ? [singular, { card, expected: card.plural, form: 'Mitmus' }] : [singular];
    });
    for (let index = shuffled.length - 1; index > 0; index -= 1) {
      const other = Math.floor(Math.random() * (index + 1));
      [shuffled[index], shuffled[other]] = [shuffled[other], shuffled[index]];
    }
    queue = shuffled;
    position = 0;
    score = 0;
    answer = '';
    result = null;
    transcript = '';
    speechMessage = '';
  }

  function checkAnswer(value = answer) {
    if (!current || result !== null || !normalizeEstonianAnswer(value)) return;
    stopListening();
    answer = value;
    result = normalizeEstonianAnswer(value) === current.expected ? 'correct' : 'wrong';
    if (result === 'correct') score += 1;
  }

  async function next() {
    stopListening();
    position += 1;
    answer = '';
    result = null;
    transcript = '';
    speechMessage = '';
    await tick();
    if (mode === 'write') answerInput?.focus();
  }

  function revealAnswer() {
    stopListening();
    result = 'wrong';
    speechMessage = '';
  }

  function startListening() {
    if (listening || result !== null || !current) return;
    stopListening();
    speechMessage = '';
    transcript = '';
    const session = speechSession;
    const expected = current.expected;
    try {
      recognition = createEstonianRecognition({
        onResult(alternatives) {
          if (!alive || session !== speechSession) return;
          const heard = alternatives.find((value) => normalizeEstonianAnswer(value) === expected)
            ?? alternatives.find((value) => normalizeEstonianAnswer(value));
          if (!heard) {
            speechMessage = 'Слово не распознано. Попробуйте ещё раз или напишите ответ.';
            stopListening();
            return;
          }
          transcript = heard;
          checkAnswer(heard);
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
          speechMessage = 'Слово не распознано. Попробуйте ещё раз или напишите ответ.';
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
    restart();
  });

  onDestroy(() => {
    alive = false;
    stopListening();
  });
</script>

<div class="practice" lang="ru">
  {#if current}
    <div class="session-progress">
      <span>Слово {position + 1} / {queue.length}</span>
      <span aria-live="polite">Верно: {score}</span>
    </div>
    <progress value={position} max={queue.length} aria-label="Прогресс тренировки"></progress>

    <div class="question-picture">
      <WordPicture card={current.card} label={translationText(current.card.en, current.card.translation, current.card.tr)} />
    </div>
    {#if current.form}<p class="question-form" lang="et">{current.form}</p>{/if}
    <h3 class="question"><DictionaryTranslations en={current.card.en} ru={current.card.translation} tr={current.card.tr} /></h3>

    {#if mode === 'speak' && result === null}
      <div class="speech-controls">
        {#if speechAvailable}
          <button
            class="microphone"
            class:listening
            type="button"
            aria-pressed={listening}
            onclick={listening ? stopListening : startListening}
          >{listening ? 'Stop microphone · Остановить микрофон' : 'Say it in Estonian · Сказать по-эстонски'}</button>
        {:else}
          <p class="speech-message">Voice answers are unavailable in this browser, type the answer below · В этом браузере голосовой ответ недоступен, напишите ответ ниже.</p>
        {/if}
        <p class="speech-message" role="status">
          {listening ? 'Listening… say the word in Estonian · Слушаю… Произнесите слово по-эстонски.' : speechMessage}
        </p>
      </div>
    {/if}

    <form onsubmit={(event) => { event.preventDefault(); checkAnswer(); }}>
      <label for="word-card-answer">{mode === 'speak' ? 'Or type it in Estonian · Или напишите по-эстонски' : 'Answer in Estonian · Ответ по-эстонски'}</label>
      <div class="answer-row">
        <input
          id="word-card-answer"
          bind:this={answerInput}
          bind:value={answer}
          lang="et"
          autocomplete="off"
          autocapitalize="none"
          autocorrect="off"
          spellcheck="false"
          disabled={result !== null || listening}
        />
        {#if result === null}
          <button class="primary" type="submit" disabled={!answer.trim() || listening}>Check · Проверить</button>
        {/if}
      </div>
      {#if result === null}
        <LetterButtons target={answerInput ?? null} />
      {/if}
    </form>

    {#if transcript}
      <p class="transcript">Recognised · Распознано: <span lang="et">{transcript}</span></p>
    {/if}

    <div class="feedback" class:correct={result === 'correct'} role="status">
      {#if result === 'correct'}
        Correct · Верно! <strong lang="et">{current.expected}</strong>
      {:else if result === 'wrong'}
        Correct answer · Правильный ответ: <strong lang="et">{current.expected}</strong>
      {/if}
    </div>

    <div class="session-actions">
      {#if result === null}
        <button type="button" disabled={listening} onclick={revealAnswer}>I don't know · Не знаю</button>
      {:else}
        <button class="primary" type="button" onclick={next}>
          {position + 1 === queue.length ? 'See the result · Посмотреть результат' : 'Next · Дальше'}
        </button>
      {/if}
      <button type="button" onclick={restart}>Restart · Начать заново</button>
    </div>
  {:else if queue.length > 0}
    <div class="summary" role="status">
      <h3>Practice finished · Тренировка завершена!</h3>
      <p>Correct · Верно: {score} / {queue.length}</p>
    </div>
    <button class="primary" type="button" onclick={restart}>Practise again · Повторить тренировку</button>
  {/if}
</div>

<style>
  .practice { max-width: 520px; margin: 28px auto; }
  .session-progress, .answer-row, .session-actions { display: flex; gap: 12px; }
  .session-progress { justify-content: space-between; font-size: 15px; }
  progress { display: block; width: 100%; height: 8px; margin: 12px 0 24px; accent-color: #b5340b; }
  .question-picture { max-width: 280px; margin: 0 auto; border-radius: 14px; overflow: hidden; }
  .question { margin: 16px 0 24px; text-align: center; color: var(--text-h); font-size: 26px; line-height: 1.3; }
  .question-form { margin-top: 16px; text-align: center; color: var(--text); font-weight: 600; }
  .question-form + .question { margin-top: 6px; }
  label { display: block; margin-bottom: 8px; color: var(--text-h); font-size: 15px; }
  input { min-width: 0; flex: 1; width: 100%; box-sizing: border-box; padding: 10px 12px; border: 2px solid #777; border-radius: 8px; background: var(--bg); color: var(--text-h); font: inherit; }
  button { min-height: 44px; padding: 9px 15px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg); color: var(--text-h); font: inherit; font-size: 15px; cursor: pointer; }
  .primary, .microphone { border-color: #b5340b; background: #b5340b; color: #fff; }
  .microphone { width: 100%; }
  .listening { border-color: #9d2222; background: #9d2222; }
  button:hover:not(:disabled) { border-color: #b5340b; }
  button:focus-visible, input:focus-visible { outline: 3px solid var(--accent); outline-offset: 3px; }
  button:active:not(:disabled) { transform: translateY(1px); }
  button:disabled, input:disabled { opacity: 0.6; cursor: default; }
  .speech-message { min-height: 24px; margin: 8px 0 16px; font-size: 14px; }
  .transcript { margin-top: 12px; font-size: 15px; overflow-wrap: anywhere; }
  .feedback { min-height: 28px; margin-top: 16px; color: var(--text-h); }
  .correct { color: #257444; }
  .session-actions { margin-top: 16px; flex-wrap: wrap; }
  .summary { margin-bottom: 24px; color: var(--text-h); }
  .summary h3 { line-height: 1.3; }
  @media (prefers-color-scheme: dark) { .correct { color: #80d49c; } }
  @media (max-width: 640px) {
    .practice { margin: 16px auto; }
    .session-progress, label, button, .speech-message, .transcript { font-size: 16px; }
    progress { margin: 8px 0 14px; }
    .question-picture { width: 60%; max-width: 190px; }
    .question { margin: 12px 0 16px; font-size: 22px; }
    .answer-row, .session-actions { flex-direction: column; gap: 8px; }
    .answer-row button, .session-actions button { width: 100%; }
    .speech-message:empty, .feedback:empty { display: none; }
    button { overflow-wrap: anywhere; }
  }
</style>
