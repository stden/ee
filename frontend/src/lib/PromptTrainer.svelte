<script lang="ts">
  import { onMount } from 'svelte';
  import { dialogueLines } from './readingDialogue';
  import { type Verb, type Vocabulary, fetchJson } from './sources';
  import {
    buildPrompt,
    exercisesFor,
    MAX_COUNT,
    type ExerciseKind,
    type PromptData,
    type SourceKind,
  } from './chatgptPrompt';

  const SOURCE_LABELS: Record<SourceKind, string> = {
    verbs: 'Глаголы MA / DA / N',
    words: 'Словарь B1',
    dialogue: 'Диалог с листа',
  };
  const EXERCISE_LABELS: Record<ExerciseKind, string> = {
    gap: 'Пропуск слова',
    translate: 'Перевод на эстонский',
    'ma-da': 'MA или DA',
    dialogue: 'Ответ в диалоге',
  };

  let data = $state<PromptData>({
    verbs: [],
    words: [],
    dialogue: dialogueLines.map((line) => line.et),
  });
  let loadError = $state('');
  let source = $state<SourceKind>('verbs');
  let exercise = $state<ExerciseKind>('gap');
  let count = $state(5);
  let prompt = $state('');
  let message = $state('');
  let generateError = $state('');
  let available = $derived(exercisesFor(source));

  onMount(async () => {
    try {
      // Caddy will proxy /api/verbs and /api/vocabulary to the Rust backend
      const [verbs, vocabulary] = await Promise.all([
        fetchJson<Verb[]>('/api/verbs'),
        fetchJson<Vocabulary>('/api/vocabulary'),
      ]);
      data = {
        ...data,
        verbs: verbs.map((verb) => ({ ma: verb.ma, da: verb.da, n: verb.n, en: verb.en, ru: verb.ru, tr: verb.tr })),
        words: vocabulary.themes.flatMap((theme) => theme.words),
      };
    } catch (error: any) {
      loadError = `Не удалось загрузить материал: ${error.message}. Диалог доступен и без сервера.`;
      console.error(loadError);
    }
  });

  // Тип упражнения меняется вместе с материалом, если выбранный тип к нему не подходит.
  function chooseSource(next: SourceKind) {
    source = next;
    if (!exercisesFor(next).includes(exercise)) {
      exercise = exercisesFor(next)[0];
    }
  }

  function generate() {
    message = '';
    generateError = '';
    try {
      prompt = buildPrompt({ source, exercise, count }, data);
    } catch (error: any) {
      prompt = '';
      generateError = error.message;
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(prompt);
      message = 'Промпт скопирован. Вставьте его в чат ChatGPT.';
    } catch {
      message = 'Не удалось скопировать автоматически: выделите текст в поле и скопируйте вручную.';
    }
  }
</script>

<section class="prompts" lang="ru">
  <h2>Промпты для ChatGPT · Prompts for ChatGPT</h2>
  <p class="intro">
    Выберите материал и тип упражнения, получите текст и вставьте его в ChatGPT. Сам сайт в чат не пишет.
  </p>

  {#if loadError}
    <p class="warn">{loadError}</p>
  {/if}

  <div class="form">
    <label>
      Материал
      <select value={source} onchange={(event) => chooseSource(event.currentTarget.value as SourceKind)}>
        {#each Object.keys(SOURCE_LABELS) as key}
          <option value={key}>{SOURCE_LABELS[key as SourceKind]}</option>
        {/each}
      </select>
    </label>

    <label>
      Упражнение
      <select bind:value={exercise}>
        {#each available as kind}
          <option value={kind}>{EXERCISE_LABELS[kind]}</option>
        {/each}
      </select>
    </label>

    <label>
      Сколько строк материала взять (1–{MAX_COUNT})
      <input type="number" min="1" max={MAX_COUNT} bind:value={count} />
    </label>

    <button type="button" onclick={generate}>Сгенерировать промпт</button>
  </div>

  {#if generateError}
    <p class="warn">{generateError}</p>
  {/if}

  {#if prompt}
    <label class="result">
      Текст промпта
      <textarea readonly rows="14" value={prompt}></textarea>
    </label>
    <div class="actions">
      <button type="button" onclick={copy}>Копировать</button>
    </div>
    {#if message}
      <p class="note" role="status">{message}</p>
    {/if}
  {/if}
</section>

<style>
  .prompts {
    margin-top: 30px;
    text-align: left;
  }

  .intro {
    opacity: 0.85;
  }

  .form {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: flex-end;
    margin: 1em 0;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.95em;
  }

  select,
  input,
  textarea {
    font: inherit;
    padding: 6px 10px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  input {
    width: 6em;
  }

  textarea {
    width: 100%;
    max-width: 48em;
    box-sizing: border-box;
    font-size: 0.95em;
    line-height: 1.4;
  }

  .result {
    width: 100%;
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

  button:focus-visible,
  select:focus-visible,
  input:focus-visible,
  textarea:focus-visible {
    outline: 2px solid currentColor;
    outline-offset: 2px;
  }

  .actions {
    margin: 0.6em 0;
  }

  .warn {
    color: #b26a00;
  }

  .note {
    font-weight: 600;
  }

  @media (max-width: 640px) {
    .prompts {
      margin-top: 16px;
    }

    .intro {
      font-size: 16px;
      line-height: 1.5;
    }

    .form {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
    }

    label {
      min-width: 0;
      font-size: 16px;
    }

    select, input, textarea, button {
      width: 100%;
      min-width: 0;
      max-width: 100%;
      box-sizing: border-box;
      font-size: 16px;
    }

    textarea {
      resize: vertical;
    }
  }
</style>
